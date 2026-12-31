// SPDX-License-Identifier: MIT
//! Synthetic M3-06 interruption fixtures for the existing V1 journal.
//! Only the test binary runs. A separate append-only file counts fake effects.
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};
use storytelling_journal::{
    DispatchResponse, ExecutionLease, Journal, JournalError, JournalEventKind,
    MAX_READBACKS_PER_ATTEMPT, OperationIntentV1, OperationState, ReadbackResult,
};

const OP: &str = "edit-105";
const STOPPED: i32 = 73;
const SCENARIO: &str = "STORYTELLING_TEST_INTERRUPTION";

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(case: &str) -> Self {
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        Self::at(case, time.as_nanos())
    }

    fn at(case: &str, tick: u128) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        // Parallel parents can run the same case within one clock tick.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("story-{}-{tick}-{serial}-{case}", process::id());
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).unwrap();
        fs::File::create_new(dir.join("effects")).unwrap();
        Self(dir)
    }

    fn open(&self) -> Journal {
        Journal::open(self.0.join("operations.sqlite")).unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn same_case_and_clock_tick_keep_separate_effects_and_cleanup() {
    let first = Sandbox::at("fixed-tick", 42);
    fs::write(first.0.join("effects"), b"first").unwrap();
    let second = Sandbox::at("fixed-tick", 42);
    assert_ne!(first.0, second.0);
    assert!(fs::read(second.0.join("effects")).unwrap().is_empty());
    fs::write(second.0.join("effects"), b"second").unwrap();
    let other = second.0.clone();
    drop(second);
    assert!(!other.try_exists().unwrap());
    assert_eq!(fs::read(first.0.join("effects")).unwrap(), b"first");
}

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn intent() -> OperationIntentV1 {
    OperationIntentV1::new(OP, "request", "project", digest(b"review"), digest(b"cut")).unwrap()
}

fn effect(dir: &Path, bytes: &[u8]) {
    let mut file = OpenOptions::new()
        .append(true)
        .open(dir.join("effects"))
        .unwrap();
    file.write_all(bytes).unwrap();
    file.sync_all().unwrap();
}

// A second call is observable even if it would have produced the same cut.
fn try_cut(
    journal: &mut Journal,
    lease: &ExecutionLease,
    at: i64,
    dir: &Path,
) -> Result<u32, JournalError> {
    let attempt = journal.begin_attempt(lease, at)?;
    effect(dir, b"cut");
    Ok(attempt)
}

// Model a separate manual decision in these fixtures only. V1 cannot see
// an observation that did not commit. The test directory has one operation.
fn reviewed_cut(
    journal: &mut Journal,
    lease: &ExecutionLease,
    at: i64,
    db: &Sandbox,
    stopped: bool,
) -> Result<u32, JournalError> {
    let snapshot = journal.get(OP)?.ok_or(JournalError::NotFound)?;
    let history = journal.history(OP)?;
    let mut receipts = history.iter().rev().filter(|event| {
        event.kind == JournalEventKind::ReadbackRecorded
            && event.attempt_id == Some(snapshot.attempt_count)
    });
    let count = receipts.clone().count();
    let latest = receipts
        .next()
        .and_then(|event| event.evidence_sha256.as_ref());
    let (current, evidence) = observe(&db.0, stopped);
    let dispute = db.0.join("dispute");
    let disputed = dispute.try_exists().map_err(|_| JournalError::Storage)?;
    if disputed
        || snapshot.state != OperationState::NotAppliedObserved
        || count >= MAX_READBACKS_PER_ATTEMPT as usize
        || current != ReadbackResult::NotApplied
        || latest != Some(&evidence)
    {
        return Err(JournalError::OutcomeRequiresReadback);
    }
    try_cut(journal, lease, at, &db.0)
}

fn observe(dir: &Path, stopped: bool) -> (ReadbackResult, String) {
    let bytes = fs::read(dir.join("effects")).unwrap();
    let evidence = digest(&[&[u8::from(stopped)][..], bytes.as_slice()].concat());
    // "stopped" is supplied by the fixture, never inferred from a lease or exit.
    let result = match (stopped, bytes.as_slice()) {
        (true, b"") => ReadbackResult::NotApplied,
        (true, b"cut") => ReadbackResult::Applied,
        (true, b"cu") => ReadbackResult::Partial,
        _ => ReadbackResult::Ambiguous,
    };
    (result, evidence)
}

// Re-enter just this ignored helper in the private directory created by the parent.
// Exit without dropping the SQLite connection. A panic must have a different exit.
#[test]
#[ignore = "child of the interruption fixtures"]
fn interrupted_worker() {
    let Ok(case) = std::env::var(SCENARIO) else {
        return;
    };
    let dir = Path::new(".");
    let here = std::env::current_dir().unwrap();
    let name = here.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("story-") && name.ends_with(&case));
    assert!(fs::read("effects").unwrap().is_empty());
    assert!(!Path::new("operations.sqlite").exists());
    let mut j = Journal::open("operations.sqlite").unwrap();
    j.prepare(&intent(), 100).unwrap();
    let lease = j.claim(OP, "original", 101, 20).unwrap();
    let attempt = j.begin_attempt(&lease, 102).unwrap();
    assert_eq!(attempt, 1);
    let response = match case.as_str() {
        "after-marker" => process::exit(STOPPED),
        "before-call" | "queued" => DispatchResponse::Unknown,
        "partial" => {
            effect(dir, b"cu");
            DispatchResponse::Partial
        }
        "lost-success" | "after-call" | "before-commit" | "after-commit" => {
            effect(dir, b"cut");
            match case.as_str() {
                "lost-success" => process::exit(STOPPED),
                "after-call" => DispatchResponse::Unknown,
                _ => DispatchResponse::Applied,
            }
        }
        _ => panic!("unknown fixture"),
    };
    j.record_response(&lease, attempt, response, 103, &digest(b"reply"))
        .unwrap();
    if matches!(case.as_str(), "before-commit" | "after-commit") {
        let (result, hash) = observe(dir, true);
        if case == "after-commit" {
            j.record_readback(&lease, attempt, result, 104, &hash)
                .unwrap();
        }
    }
    process::exit(STOPPED);
}

fn interrupt(case: &str, expected: OperationState, effects: &[u8]) -> Sandbox {
    let db = Sandbox::new(case);
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "interrupted_worker", "--ignored", "--nocapture"])
        .env(SCENARIO, case)
        .current_dir(&db.0)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(STOPPED),
        "{case}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(db.0.join("effects")).unwrap(), effects, "{case}");
    let mut j = db.open();
    let snapshot = j.get(OP).unwrap().unwrap();
    assert_eq!(snapshot.intent, intent());
    assert_eq!(snapshot.state, expected, "{case}");
    assert_eq!(snapshot.attempt_count, 1);
    let history = j.history(OP).unwrap();
    assert_eq!(history[0].kind, JournalEventKind::Prepared);
    assert_eq!(history[1].kind, JournalEventKind::AttemptStarted);
    if expected == OperationState::Dispatching {
        assert_eq!(history.len(), 2);
    } else {
        assert_eq!(history[2].kind, JournalEventKind::ResponseRecorded);
        assert_eq!(history[2].evidence_sha256, Some(digest(b"reply")));
        assert_eq!(history.len(), if case == "after-commit" { 4 } else { 3 });
    }
    assert_eq!(j.prepare(&intent(), 105).unwrap(), snapshot);
    assert_eq!(j.history(OP).unwrap(), history);
    db
}

fn check_final(db: &Sandbox, state: OperationState, effects: &[u8], count: u32) {
    let mut j = db.open();
    let snapshot = j.get(OP).unwrap().unwrap();
    assert_eq!(snapshot.state, state);
    assert_eq!(snapshot.attempt_count, count);
    let history = j.history(OP).unwrap();
    let last = history.last().unwrap();
    assert_eq!(last.kind, JournalEventKind::ReadbackRecorded);
    assert_eq!(last.attempt_id, Some(count));
    assert_eq!(last.evidence_sha256, Some(observe(&db.0, true).1));
    let starts = history
        .iter()
        .filter(|event| event.kind == JournalEventKind::AttemptStarted)
        .count();
    assert_eq!(starts, count as usize);
    assert_eq!(j.prepare(&intent(), 500).unwrap(), snapshot);
    assert_eq!(
        j.claim(OP, "late", 501, 10),
        Err(JournalError::TerminalState)
    );
    assert_eq!(j.history(OP).unwrap(), history);
    assert_eq!(fs::read(db.0.join("effects")).unwrap(), effects);
}

#[test]
fn only_a_stopped_unmodified_target_can_enter_a_second_attempt() {
    use OperationState::*;
    let cases = [
        ("before-call", OutcomeUnknown),
        ("after-marker", Dispatching),
    ];
    for (case, state) in cases {
        let db = interrupt(case, state, b"");
        let mut j = db.open();
        let lease = j.claim(OP, "reader", 200, 50).unwrap();
        assert_eq!(j.get(OP).unwrap().unwrap().state, OutcomeUnknown);
        if state == Dispatching {
            let log = j.history(OP).unwrap();
            assert_eq!(log[2].kind, JournalEventKind::RecoveredUnknown);
        }
        let (ambiguous, evidence) = observe(&db.0, false);
        assert_eq!(ambiguous, ReadbackResult::Ambiguous);
        j.record_readback(&lease, 1, ambiguous, 201, &evidence)
            .unwrap();
        drop(j);

        let mut j = db.open();
        assert_eq!(j.get(OP).unwrap().unwrap().state, OutcomeUnknown);
        assert_eq!(
            try_cut(&mut j, &lease, 202, &db.0),
            Err(JournalError::OutcomeRequiresReadback)
        );
        let (negative, hash) = observe(&db.0, true);
        assert_eq!(negative, ReadbackResult::NotApplied, "{case}");
        let snapshot = j.record_readback(&lease, 1, negative, 203, &hash).unwrap();
        assert_eq!(snapshot.state, NotAppliedObserved);
        assert_eq!(fs::read(db.0.join("effects")).unwrap(), b"");

        // A separate, deliberate V1 attempt, never an automatic production retry.
        assert_eq!(
            reviewed_cut(&mut j, &lease, 204, &db, false),
            Err(JournalError::OutcomeRequiresReadback)
        );
        assert_eq!(reviewed_cut(&mut j, &lease, 204, &db, true), Ok(2));
        let history = j.history(OP).unwrap();
        let old = DispatchResponse::Applied;
        assert_eq!(
            j.record_response(&lease, 1, old, 205, &digest(b"reply")),
            Err(JournalError::StaleAttempt)
        );
        assert_eq!(j.history(OP).unwrap(), history);
        j.record_response(&lease, 2, old, 206, &digest(b"second"))
            .unwrap();
        let (complete, evidence) = observe(&db.0, true);
        assert_eq!(complete, ReadbackResult::Applied);
        j.record_readback(&lease, 2, complete, 207, &evidence)
            .unwrap();
        drop(j);
        check_final(&db, AppliedObserved, b"cut", 2);
    }
}

#[test]
fn late_effect_or_reply_never_justifies_another_cut() {
    use OperationState::*;
    for (case, state, effects) in [
        ("queued", OutcomeUnknown, b"".as_slice()),
        ("after-call", OutcomeUnknown, b"cut"),
        ("lost-success", Dispatching, b"cut"),
        ("before-commit", AppliedReported, b"cut"),
        ("partial", PartialReported, b"cu"),
    ] {
        let db = interrupt(case, state, effects);
        let mut j = db.open();
        let old = j.claim(OP, "reader", 200, 10).unwrap();
        assert_eq!(
            try_cut(&mut j, &old, 201, &db.0),
            Err(JournalError::OutcomeRequiresReadback)
        );
        let (result, digest_a) = observe(&db.0, false);
        assert_eq!(result, ReadbackResult::Ambiguous, "{case}");
        j.record_readback(&old, 1, result, 202, &digest_a).unwrap();
        drop(j);

        let mut j = db.open();
        let current = j.claim(OP, "replacement", 300, 50).unwrap();
        let snapshot = j.get(OP).unwrap().unwrap();
        let history = j.history(OP).unwrap();
        assert_eq!(snapshot.state, OutcomeUnknown);
        assert_eq!(snapshot.fence_epoch, old.fence_epoch() + 1);
        assert_eq!(history.last().unwrap().evidence_sha256, Some(digest_a));
        let late = DispatchResponse::Applied;
        assert_eq!(
            j.record_response(&old, 1, late, 301, &digest(b"late")),
            Err(JournalError::StaleFence)
        );
        assert_eq!(
            try_cut(&mut j, &current, 302, &db.0),
            Err(JournalError::OutcomeRequiresReadback)
        );
        assert_eq!(j.get(OP).unwrap().unwrap(), snapshot);
        assert_eq!(j.history(OP).unwrap(), history);
        if case == "queued" {
            // The original fake call completes only after two attempted resends.
            effect(&db.0, b"cut");
        }
        let (observation, hash) = observe(&db.0, true);
        let (expected, final_bytes) = if case == "partial" {
            (PartialObserved, b"cu".as_slice())
        } else {
            (AppliedObserved, b"cut".as_slice())
        };
        let done = j
            .record_readback(&current, 1, observation, 303, &hash)
            .unwrap();
        assert_eq!(done.state, expected, "{case}");
        assert_eq!(
            try_cut(&mut j, &current, 304, &db.0),
            Err(JournalError::TerminalState)
        );
        drop(j);
        check_final(&db, expected, final_bytes, 1);
    }
}

#[test]
fn a_committed_readback_survives_worker_exit() {
    let db = interrupt("after-commit", OperationState::AppliedObserved, b"cut");
    check_final(&db, OperationState::AppliedObserved, b"cut", 1);
}

#[test]
fn duplicate_or_foreign_effects_cannot_look_complete() {
    let db = Sandbox::new("negative");
    for bytes in [b"cutcut".as_slice(), b"different", b"prefix-cut"] {
        fs::write(db.0.join("effects"), bytes).unwrap();
        assert_eq!(observe(&db.0, true).0, ReadbackResult::Ambiguous);
    }
}

#[test]
fn failed_event_insert_rolls_back_state_but_never_the_external_effect() {
    let db = Sandbox::new("storage");
    let mut j = db.open();
    j.prepare(&intent(), 100).unwrap();
    let lease = j.claim(OP, "original", 101, 50).unwrap();
    let ready = j.get(OP).unwrap().unwrap();
    let history = j.history(OP).unwrap();

    // Fail the final insert after the attempt and operation rows were updated.
    let fault = rusqlite::Connection::open(db.0.join("operations.sqlite")).unwrap();
    fault
        .execute_batch(
            "CREATE TRIGGER fail_start BEFORE INSERT ON journal_events
             WHEN NEW.kind = 'attempt_started' BEGIN
                 SELECT RAISE(ABORT, 'synthetic marker failure');
             END;
             CREATE TRIGGER fail_finish BEFORE INSERT ON journal_events
             WHEN NEW.kind = 'readback_recorded' BEGIN
                 SELECT RAISE(ABORT, 'synthetic readback failure');
             END;",
        )
        .unwrap();
    assert_eq!(
        try_cut(&mut j, &lease, 102, &db.0),
        Err(JournalError::Storage)
    );
    assert_eq!(j.get(OP).unwrap().unwrap(), ready);
    assert_eq!(j.history(OP).unwrap(), history);
    assert_eq!(fs::read(db.0.join("effects")).unwrap(), b"");
    fault.execute_batch("DROP TRIGGER fail_start").unwrap();
    assert_eq!(try_cut(&mut j, &lease, 103, &db.0), Ok(1));
    let response = DispatchResponse::Unknown;
    let snapshot = j
        .record_response(&lease, 1, response, 104, &digest(b"lost"))
        .unwrap();
    let history = j.history(OP).unwrap();
    let (result, hash) = observe(&db.0, true);
    assert_eq!(result, ReadbackResult::Applied);
    assert_eq!(
        j.record_readback(&lease, 1, result, 105, &hash),
        Err(JournalError::Storage)
    );
    drop(j);
    fault.execute_batch("DROP TRIGGER fail_finish").unwrap();
    drop(fault);

    let mut j = db.open();
    assert_eq!(j.get(OP).unwrap().unwrap(), snapshot);
    assert_eq!(snapshot.state, OperationState::OutcomeUnknown);
    assert_eq!(j.history(OP).unwrap(), history);
    let current = j.claim(OP, "reader", 200, 50).unwrap();
    assert_eq!(
        try_cut(&mut j, &current, 201, &db.0),
        Err(JournalError::OutcomeRequiresReadback)
    );
    let (observed, evidence) = observe(&db.0, true);
    j.record_readback(&current, 1, observed, 202, &evidence)
        .unwrap();
    drop(j);
    check_final(&db, OperationState::AppliedObserved, b"cut", 1);
}

// The original worker exited with an uncertain reply. The caller supplies a
// negative receipt that may later turn out to have been premature.
fn negative_snapshot(readbacks: u8) -> Sandbox {
    let db = interrupt("queued", OperationState::OutcomeUnknown, b"");
    let mut j = db.open();
    let lease = j.claim(OP, "reader", 200, 50).unwrap();
    for index in 1..readbacks {
        let at = 200 + i64::from(index);
        let uncertain = ReadbackResult::Ambiguous;
        j.record_readback(&lease, 1, uncertain, at, &digest(&[0, index]))
            .unwrap();
    }
    let (result, evidence) = observe(&db.0, true);
    assert_eq!(result, ReadbackResult::NotApplied);
    let last = j
        .record_readback(&lease, 1, result, 204, &evidence)
        .unwrap();
    assert_eq!(last.state, OperationState::NotAppliedObserved);
    assert_eq!(j.history(OP).unwrap().len(), 3 + usize::from(readbacks));
    db
}

fn assert_stopped_after_handoff(db: &Sandbox, effects: &[u8]) {
    let mut j = db.open();
    let history = j.history(OP).unwrap();
    let lease = j.claim(OP, "successor", 400, 50).unwrap();
    let snapshot = j.get(OP).unwrap().unwrap();
    assert_eq!(snapshot.state, OperationState::NotAppliedObserved);
    assert_eq!(snapshot.attempt_count, 1);
    assert_eq!(
        reviewed_cut(&mut j, &lease, 401, db, true),
        Err(JournalError::OutcomeRequiresReadback)
    );
    drop(j);
    let j = db.open();
    assert_eq!(j.get(OP).unwrap().unwrap(), snapshot);
    assert_eq!(j.history(OP).unwrap(), history);
    assert_eq!(fs::read(db.0.join("effects")).unwrap(), effects);
}

#[test]
fn fourth_negative_receipt_is_a_stop_even_before_a_conflict() {
    let db = negative_snapshot(4);
    assert_stopped_after_handoff(&db, b"");
}

fn uncommitted_conflict(readbacks: u8, error: JournalError) {
    let db = negative_snapshot(readbacks);
    let mut j = db.open();
    let lease = j.claim(OP, "observer", 300, 50).unwrap();
    let snapshot = j.get(OP).unwrap().unwrap();
    let history = j.history(OP).unwrap();
    if error == JournalError::Storage {
        let fault = rusqlite::Connection::open(db.0.join("operations.sqlite")).unwrap();
        fault
            .execute_batch(
                "CREATE TRIGGER lose_readback BEFORE INSERT ON journal_events
                 WHEN NEW.kind = 'readback_recorded' BEGIN
                     SELECT RAISE(ABORT, 'synthetic readback failure');
                 END;",
            )
            .unwrap();
    }
    // A late effect from the first dispatch contradicts the earlier receipt.
    effect(&db.0, b"cut");
    let (result, hash) = observe(&db.0, true);
    assert_eq!(result, ReadbackResult::Applied);
    let dispute = db.0.join("dispute");
    fs::write(&dispute, &hash).unwrap();
    assert_eq!(j.record_readback(&lease, 1, result, 301, &hash), Err(error));
    drop(j);
    let j = db.open();
    assert_eq!(j.get(OP).unwrap().unwrap(), snapshot);
    assert_eq!(j.history(OP).unwrap(), history);
    assert_ne!(
        history.last().unwrap().evidence_sha256.as_ref(),
        Some(&hash)
    );
    drop(j);
    assert_stopped_after_handoff(&db, b"cut");
    assert_eq!(fs::read_to_string(dispute).unwrap(), hash);
}

#[test]
fn fifth_conflicting_receipt_is_preserved_outside_the_full_journal() {
    uncommitted_conflict(4, JournalError::LimitExceeded);
}

#[test]
fn failed_conflicting_receipt_is_preserved_across_owner_change() {
    uncommitted_conflict(1, JournalError::Storage);
}

// The late observation is still disputed even if a later snapshot happens
// to match the empty baseline again.
#[test]
fn an_open_dispute_outlives_a_return_to_the_old_baseline() {
    let db = negative_snapshot(1);
    let dispute = db.0.join("dispute");
    effect(&db.0, b"cut");
    let (result, hash) = observe(&db.0, true);
    assert_eq!(result, ReadbackResult::Applied);
    fs::write(&dispute, &hash).unwrap();
    // Simulate a later empty view without erasing the append-only effect log.
    fs::rename(db.0.join("effects"), db.0.join("earlier-effects")).unwrap();
    fs::File::create_new(db.0.join("effects")).unwrap();
    assert_stopped_after_handoff(&db, b"");
    assert_eq!(fs::read(db.0.join("earlier-effects")).unwrap(), b"cut");
    assert_eq!(fs::read_to_string(dispute).unwrap(), hash);
}

#[test]
fn a_changed_target_blocks_a_second_cut_before_any_new_receipt() {
    let db = negative_snapshot(1);
    effect(&db.0, b"cut");
    assert_stopped_after_handoff(&db, b"cut");
}
