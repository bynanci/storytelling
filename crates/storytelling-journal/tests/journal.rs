use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use storytelling_journal::{
    DispatchResponse, Journal, JournalError, JournalEventKind, OperationIntentV1, OperationState,
    ReadbackResult,
};

static NEXT: AtomicU64 = AtomicU64::new(1);

struct TestDb(PathBuf);

impl TestDb {
    fn new() -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        Self(std::env::temp_dir().join(format!(
            "storytelling-journal-{}-{id}.sqlite",
            std::process::id()
        )))
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let mut wal = self.0.as_os_str().to_owned();
        wal.push("-wal");
        let _ = std::fs::remove_file(PathBuf::from(wal));
        let mut shm = self.0.as_os_str().to_owned();
        shm.push("-shm");
        let _ = std::fs::remove_file(PathBuf::from(shm));
    }
}

fn intent() -> OperationIntentV1 {
    OperationIntentV1::new(
        "op-01",
        "req-01",
        "project-01",
        "a".repeat(64),
        "b".repeat(64),
    )
    .unwrap()
}

#[test]
fn short_renewal_cannot_force_early_recovery_of_an_in_flight_attempt() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    assert_eq!(journal.begin_attempt(&lease, 102).unwrap(), 1);
    let history = journal.history("op-01").unwrap();
    journal.renew(&lease, 200, 1_000).unwrap();
    journal.renew(&lease, 300, 10).unwrap();
    drop(journal);

    let mut reopened = Journal::open(db.path()).unwrap();
    assert_eq!(
        reopened.claim("op-01", "executor-b", 1_199, 100),
        Err(JournalError::AlreadyClaimed)
    );
    let pending = reopened.get("op-01").unwrap().unwrap();
    assert_eq!(pending.state, OperationState::Dispatching);
    assert_eq!(pending.lease_until_ms, Some(1_200));
    assert_eq!(reopened.history("op-01").unwrap(), history);
    assert_eq!(
        reopened.renew(&lease, 1_200, 1_000),
        Err(JournalError::LeaseExpired)
    );
    let next = reopened.claim("op-01", "executor-b", 1_200, 100).unwrap();
    let recovered = reopened.get("op-01").unwrap().unwrap();
    assert_eq!(recovered.state, OperationState::OutcomeUnknown);
    assert_eq!(recovered.fence_epoch, 2);
    assert_eq!(recovered.attempt_count, 1);
    assert_eq!(
        reopened.renew(&lease, 1_201, 1),
        Err(JournalError::StaleFence)
    );
    assert_eq!(
        reopened.begin_attempt(&next, 1_202),
        Err(JournalError::OutcomeRequiresReadback)
    );
}

#[test]
fn delayed_renewal_preserves_the_longer_deadline_across_connections() {
    let db = TestDb::new();
    let mut first = Journal::open(db.path()).unwrap();
    first.prepare(&intent(), 100).unwrap();
    let lease = first.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let mut second = Journal::open(db.path()).unwrap();
    second.renew(&lease, 200, 1_000).unwrap();
    let extended = first.get("op-01").unwrap().unwrap();
    assert_eq!(extended.lease_until_ms, Some(1_200));
    first.renew(&lease, 150, 1_000).unwrap();
    assert_eq!(second.get("op-01").unwrap().unwrap(), extended);
    first.renew(&lease, 300, 900).unwrap();
    assert_eq!(second.get("op-01").unwrap().unwrap(), extended);
    second.renew(&lease, 1_199, 100).unwrap();
    let later = first.get("op-01").unwrap().unwrap();
    assert_eq!(later.lease_until_ms, Some(1_299));
    assert_eq!(later.fence_epoch, extended.fence_epoch);
}

#[test]
fn renewal_checks_input_and_terminal_state_even_for_shorter_deadlines() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    assert_eq!(
        journal.renew(&lease, 102, 0),
        Err(JournalError::InvalidInput)
    );
    assert_eq!(
        journal.renew(&lease, i64::MAX, 1),
        Err(JournalError::InvalidInput)
    );
    let attempt = journal.begin_attempt(&lease, 103).unwrap();
    let response = "c".repeat(64);
    let proof = "d".repeat(64);
    journal
        .record_response(&lease, attempt, DispatchResponse::Unknown, 104, &response)
        .unwrap();
    journal
        .record_readback(&lease, attempt, ReadbackResult::Applied, 105, &proof)
        .unwrap();
    let observed = journal.get("op-01").unwrap().unwrap();
    assert_eq!(observed.state, OperationState::AppliedObserved);
    assert_eq!(
        journal.renew(&lease, 106, 1),
        Err(JournalError::TerminalState)
    );
    assert_eq!(journal.get("op-01").unwrap().unwrap(), observed);
}

#[test]
fn historical_response_replay_returns_the_latest_snapshot_after_reopen() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    let c = "c".repeat(64);
    let d = "d".repeat(64);
    journal
        .record_response(&lease, attempt, DispatchResponse::Unknown, 103, &c)
        .unwrap();
    let latest = journal
        .record_readback(&lease, attempt, ReadbackResult::Ambiguous, 104, &d)
        .unwrap();
    let history = journal.history("op-01").unwrap();
    assert_eq!(history[2].kind, JournalEventKind::ResponseRecorded);
    assert_eq!(history[3].kind, JournalEventKind::ReadbackRecorded);
    drop(journal);

    let mut journal = Journal::open(db.path()).unwrap();
    let replay = journal.record_response(&lease, attempt, DispatchResponse::Unknown, 105, &c);
    assert_eq!(journal.history("op-01").unwrap(), history);
    assert_eq!(journal.get("op-01").unwrap().unwrap(), latest);
    assert_eq!(
        journal.begin_attempt(&lease, 106),
        Err(JournalError::OutcomeRequiresReadback)
    );
    assert_eq!(replay, Ok(latest));
}

#[test]
fn a_reused_response_digest_cannot_reclassify_an_ambiguous_readback() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    let digest = "a".repeat(64);
    journal
        .record_response(&lease, attempt, DispatchResponse::Unknown, 103, &digest)
        .unwrap();
    let current = journal
        .record_readback(&lease, attempt, ReadbackResult::Ambiguous, 104, &digest)
        .unwrap();
    let history = journal.history("op-01").unwrap();
    // V1 retains the original response digest but no longer has its subtype.
    // A different argument with that digest can only read the current snapshot.
    assert_eq!(
        journal.record_response(&lease, attempt, DispatchResponse::Applied, 105, &digest),
        Ok(current.clone())
    );
    assert_eq!(current.state, OperationState::OutcomeUnknown);
    assert_eq!(journal.get("op-01").unwrap().unwrap(), current);
    assert_eq!(journal.history("op-01").unwrap(), history);
    assert_eq!(
        journal.begin_attempt(&lease, 106),
        Err(JournalError::OutcomeRequiresReadback)
    );
}

#[test]
fn ambiguous_readback_digest_cannot_impersonate_a_response() {
    // A recovered dispatch has no response. A reported dispatch has a
    // different response. The latest ambiguous readback is neither one.
    for had_response in [true, false] {
        let db = TestDb::new();
        let mut journal = Journal::open(db.path()).unwrap();
        journal.prepare(&intent(), 100).unwrap();
        let original = journal.claim("op-01", "executor-a", 101, 50).unwrap();
        let attempt = journal.begin_attempt(&original, 102).unwrap();
        let lease = if had_response {
            journal
                .record_response(
                    &original,
                    attempt,
                    DispatchResponse::Unknown,
                    103,
                    &"c".repeat(64),
                )
                .unwrap();
            original
        } else {
            journal.claim("op-01", "executor-b", 155, 50).unwrap()
        };
        let d = "d".repeat(64);
        let latest = journal
            .record_readback(
                &lease,
                attempt,
                ReadbackResult::Ambiguous,
                if had_response { 104 } else { 156 },
                &d,
            )
            .unwrap();
        let history = journal.history("op-01").unwrap();
        drop(journal);
        let mut journal = Journal::open(db.path()).unwrap();
        let now = if had_response { 105 } else { 157 };
        let result = journal.record_response(&lease, attempt, DispatchResponse::Unknown, now, &d);
        assert_eq!(journal.history("op-01").unwrap(), history);
        assert_eq!(journal.get("op-01").unwrap().unwrap(), latest);
        assert_eq!(
            journal.begin_attempt(&lease, now + 1),
            Err(JournalError::OutcomeRequiresReadback)
        );
        assert_eq!(
            result,
            Err(JournalError::StaleAttempt),
            "had_response={had_response}"
        );
    }
}

#[test]
fn response_replay_preserves_every_later_outcome_and_the_readback_budget() {
    for response in [
        DispatchResponse::Unknown,
        DispatchResponse::Applied,
        DispatchResponse::Partial,
    ] {
        for readback in [
            ReadbackResult::Ambiguous,
            ReadbackResult::NotApplied,
            ReadbackResult::Applied,
            ReadbackResult::Partial,
        ] {
            let db = TestDb::new();
            let mut journal = Journal::open(db.path()).unwrap();
            journal.prepare(&intent(), 100).unwrap();
            let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
            let attempt = journal.begin_attempt(&lease, 102).unwrap();
            let c = "c".repeat(64);
            let reported = journal
                .record_response(&lease, attempt, response, 103, &c)
                .unwrap();
            assert_eq!(
                journal.record_response(&lease, attempt, response, 104, &c),
                Ok(reported)
            );
            for i in 0..3 {
                journal
                    .record_readback(
                        &lease,
                        attempt,
                        ReadbackResult::Ambiguous,
                        105 + i,
                        &format!("{i:064x}"),
                    )
                    .unwrap();
            }
            let latest = journal
                .record_readback(&lease, attempt, readback, 108, &"d".repeat(64))
                .unwrap();
            let history = journal.history("op-01").unwrap();
            assert_eq!(history.len(), 7);
            assert_eq!(
                journal.record_response(&lease, attempt, response, 109, &c),
                Ok(latest.clone())
            );
            assert_eq!(journal.get("op-01").unwrap().unwrap(), latest);
            assert_eq!(journal.history("op-01").unwrap(), history);
            if matches!(
                readback,
                ReadbackResult::Ambiguous | ReadbackResult::NotApplied
            ) {
                assert_eq!(
                    journal.record_readback(
                        &lease,
                        attempt,
                        ReadbackResult::NotApplied,
                        110,
                        &"f".repeat(64)
                    ),
                    Err(JournalError::LimitExceeded)
                );
            }
            match readback {
                ReadbackResult::NotApplied => assert_eq!(journal.begin_attempt(&lease, 111), Ok(2)),
                ReadbackResult::Ambiguous => assert_eq!(
                    journal.begin_attempt(&lease, 111),
                    Err(JournalError::OutcomeRequiresReadback)
                ),
                _ => assert_eq!(
                    journal.begin_attempt(&lease, 111),
                    Err(JournalError::TerminalState)
                ),
            }
        }
    }
}

#[test]
fn recorded_response_is_scoped_to_the_current_lease_operation_and_attempt() {
    let db = TestDb::new();
    let mut j = Journal::open(db.path()).unwrap();
    j.prepare(&intent(), 100).unwrap();
    let a = j.claim("op-01", "executor-a", 101, 50).unwrap();
    let first = j.begin_attempt(&a, 102).unwrap();
    let c = "c".repeat(64);
    let d = "d".repeat(64);
    j.record_response(&a, first, DispatchResponse::Unknown, 103, &c)
        .unwrap();
    assert_eq!(
        j.record_response(&a, first, DispatchResponse::Applied, 104, &c),
        Err(JournalError::StaleAttempt)
    );
    j.record_readback(&a, first, ReadbackResult::Ambiguous, 105, &c)
        .unwrap();
    let before = j.history("op-01").unwrap();
    assert_eq!(
        j.record_response(&a, first, DispatchResponse::Unknown, 151, &c),
        Err(JournalError::LeaseExpired)
    );
    let b = j.claim("op-01", "executor-b", 152, 500).unwrap();
    assert_eq!(
        j.record_response(&a, first, DispatchResponse::Unknown, 153, &c),
        Err(JournalError::StaleFence)
    );
    let latest = j.get("op-01").unwrap().unwrap();
    assert_eq!(
        j.record_response(&b, first, DispatchResponse::Unknown, 154, &c),
        Ok(latest)
    );
    assert_eq!(j.history("op-01").unwrap(), before);
    j.record_readback(&b, first, ReadbackResult::NotApplied, 155, &d)
        .unwrap();
    let second = j.begin_attempt(&b, 156).unwrap();
    j.record_response(&b, second, DispatchResponse::Unknown, 157, &d)
        .unwrap();
    j.record_readback(&b, second, ReadbackResult::Ambiguous, 158, &"e".repeat(64))
        .unwrap();
    let history = j.history("op-01").unwrap();
    for attempt in [first, second] {
        assert_eq!(
            j.record_response(&b, attempt, DispatchResponse::Unknown, 159, &c),
            Err(JournalError::StaleAttempt)
        );
    }
    assert_eq!(j.history("op-01").unwrap(), history);

    let other = OperationIntentV1::new(
        "op-02",
        "req-02",
        "project-02",
        "a".repeat(64),
        "b".repeat(64),
    )
    .unwrap();
    j.prepare(&other, 160).unwrap();
    let other_lease = j.claim("op-02", "executor-a", 161, 50).unwrap();
    let attempt = j.begin_attempt(&other_lease, 162).unwrap();
    j.record_response(&other_lease, attempt, DispatchResponse::Unknown, 163, &d)
        .unwrap();
    j.record_readback(
        &other_lease,
        attempt,
        ReadbackResult::Ambiguous,
        164,
        &"e".repeat(64),
    )
    .unwrap();
    assert_eq!(
        j.record_response(&other_lease, attempt, DispatchResponse::Unknown, 165, &c),
        Err(JournalError::StaleAttempt)
    );
}

#[test]
fn exact_review_and_artifact_identity_survive_restart_and_idempotent_prepare() {
    let db = TestDb::new();
    let intent = intent();
    let first = {
        let mut journal = Journal::open(db.path()).unwrap();
        journal.prepare(&intent, 100).unwrap()
    };
    let mut journal = Journal::open(db.path()).unwrap();
    let replay = journal.prepare(&intent, 101).unwrap();
    assert_eq!(first, replay);
    assert_eq!(journal.get("op-01").unwrap().unwrap().intent, intent);
}

#[test]
fn crash_after_dispatch_marker_recovers_unknown_and_never_retries_without_readback() {
    let db = TestDb::new();
    let old_lease = {
        let mut journal = Journal::open(db.path()).unwrap();
        journal.prepare(&intent(), 100).unwrap();
        let lease = journal.claim("op-01", "executor-a", 101, 50).unwrap();
        assert_eq!(journal.begin_attempt(&lease, 102).unwrap(), 1);
        lease
    };

    let mut journal = Journal::open(db.path()).unwrap();
    let lease = journal.claim("op-01", "executor-b", 200, 50).unwrap();
    let recovered = journal.get("op-01").unwrap().unwrap();
    assert_eq!(recovered.state, OperationState::OutcomeUnknown);
    assert_eq!(recovered.fence_epoch, 2);
    assert!(journal.begin_attempt(&lease, 201).is_err());
    assert!(matches!(
        journal.record_response(
            &old_lease,
            1,
            DispatchResponse::Applied,
            201,
            &"c".repeat(64)
        ),
        Err(JournalError::StaleFence)
    ));
    let reconciled = journal
        .record_readback(&lease, 1, ReadbackResult::NotApplied, 202, &"c".repeat(64))
        .unwrap();
    assert_eq!(reconciled.state, OperationState::NotAppliedObserved);
    assert_eq!(journal.begin_attempt(&lease, 203).unwrap(), 2);
    assert!(
        journal
            .history("op-01")
            .unwrap()
            .iter()
            .any(|e| e.kind == JournalEventKind::RecoveredUnknown)
    );
}

#[test]
fn stale_owner_and_late_attempt_response_cannot_overwrite_newer_state() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let old = journal.claim("op-01", "executor-a", 101, 20).unwrap();
    let first = journal.begin_attempt(&old, 102).unwrap();
    journal
        .record_response(&old, first, DispatchResponse::Unknown, 103, &"d".repeat(64))
        .unwrap();
    journal
        .record_readback(
            &old,
            first,
            ReadbackResult::NotApplied,
            104,
            &"e".repeat(64),
        )
        .unwrap();
    let second = journal.begin_attempt(&old, 105).unwrap();
    assert_eq!(second, 2);
    assert!(matches!(
        journal.record_response(&old, first, DispatchResponse::Applied, 106, &"f".repeat(64)),
        Err(JournalError::StaleAttempt)
    ));
    assert!(matches!(
        journal.record_response(&old, first, DispatchResponse::Unknown, 106, &"d".repeat(64)),
        Err(JournalError::StaleAttempt)
    ));
    assert!(matches!(
        journal.record_readback(
            &old,
            first,
            ReadbackResult::NotApplied,
            106,
            &"e".repeat(64)
        ),
        Err(JournalError::StaleAttempt)
    ));
    assert_eq!(
        journal.get("op-01").unwrap().unwrap().state,
        OperationState::Dispatching
    );
}

#[test]
fn reused_idempotency_key_with_changed_review_or_artifact_is_rejected() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();

    let changed_artifact = OperationIntentV1::new(
        "op-01",
        "req-01",
        "project-01",
        "a".repeat(64),
        "c".repeat(64),
    )
    .unwrap();
    assert!(matches!(
        journal.prepare(&changed_artifact, 101),
        Err(JournalError::IdempotencyConflict)
    ));

    let changed_operation = OperationIntentV1::new(
        "op-02",
        "req-01",
        "project-01",
        "a".repeat(64),
        "b".repeat(64),
    )
    .unwrap();
    assert!(matches!(
        journal.prepare(&changed_operation, 102),
        Err(JournalError::IdempotencyConflict)
    ));
}

#[test]
fn unknown_response_and_applied_response_never_enable_a_retry() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 100).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    let unknown = journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &"d".repeat(64),
        )
        .unwrap();
    assert_eq!(unknown.state, OperationState::OutcomeUnknown);
    assert!(matches!(
        journal.begin_attempt(&lease, 104),
        Err(JournalError::OutcomeRequiresReadback)
    ));

    let applied = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Applied,
            105,
            &"e".repeat(64),
        )
        .unwrap();
    assert_eq!(applied.state, OperationState::AppliedObserved);
    assert!(matches!(
        journal.begin_attempt(&lease, 106),
        Err(JournalError::TerminalState)
    ));
}

#[test]
fn a_fresh_conflicting_readback_before_retry_keeps_the_attempt_blocked() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 100).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &"d".repeat(64),
        )
        .unwrap();
    let absent = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::NotApplied,
            104,
            &"e".repeat(64),
        )
        .unwrap();
    assert_eq!(absent.state, OperationState::NotAppliedObserved);

    let applied = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Applied,
            105,
            &"f".repeat(64),
        )
        .unwrap();
    assert_eq!(applied.state, OperationState::AppliedObserved);
    assert!(matches!(
        journal.begin_attempt(&lease, 106),
        Err(JournalError::TerminalState)
    ));
}

#[test]
fn invalid_identity_hash_and_time_limits_are_rejected_at_the_boundary() {
    assert!(matches!(
        OperationIntentV1::new(
            "../op",
            "req-01",
            "project-01",
            "a".repeat(64),
            "b".repeat(64)
        ),
        Err(JournalError::InvalidInput)
    ));
    assert!(matches!(
        OperationIntentV1::new(
            "op-01",
            "req-01",
            "project-01",
            "A".repeat(64),
            "b".repeat(64)
        ),
        Err(JournalError::InvalidInput)
    ));

    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    assert!(matches!(
        journal.prepare(&intent(), -1),
        Err(JournalError::InvalidInput)
    ));
    journal.prepare(&intent(), 100).unwrap();
    assert!(matches!(
        journal.claim("op-01", "executor-a", 101, 86_400_001),
        Err(JournalError::InvalidInput)
    ));
}

#[test]
fn foreign_database_is_rejected_without_changing_its_schema_or_journal_mode() {
    let db = TestDb::new();
    let existing = Connection::open(db.path()).unwrap();
    existing
        .execute_batch("CREATE TABLE user_data (value TEXT NOT NULL);")
        .unwrap();
    let mode_before: String = existing
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    drop(existing);

    assert!(matches!(
        Journal::open(db.path()),
        Err(JournalError::UnsupportedSchema)
    ));

    let reopened = Connection::open(db.path()).unwrap();
    let mode_after: String = reopened
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    let table_count: i64 = reopened
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'user_data'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let version: i64 = reopened
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    let app_id: i64 = reopened
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .unwrap();
    assert_eq!(mode_before, mode_after);
    assert_eq!(table_count, 1);
    assert_eq!(version, 0);
    assert_eq!(app_id, 0);
}

#[test]
fn busy_write_leaves_no_partial_record_and_succeeds_after_lock_release() {
    let db = TestDb::new();
    let mut journal =
        Journal::open_with_busy_timeout(db.path(), Duration::from_millis(30)).unwrap();
    let blocker = Connection::open(db.path()).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();

    assert!(matches!(
        journal.prepare(&intent(), 100),
        Err(JournalError::Busy)
    ));
    drop(blocker);
    assert_eq!(journal.get("op-01").unwrap(), None);
    journal.prepare(&intent(), 101).unwrap();
    assert_eq!(
        journal.get("op-01").unwrap().unwrap().state,
        OperationState::Ready
    );
}

#[test]
fn attempt_count_limit_is_per_operation_and_does_not_block_other_operations() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 10_000).unwrap();

    let mut now_ms = 102_i64;
    for attempt_id in 1..=64_u32 {
        now_ms += 1;
        assert_eq!(journal.begin_attempt(&lease, now_ms).unwrap(), attempt_id);
        let response_hash = format!("{attempt_id:064x}");
        now_ms += 1;
        journal
            .record_response(
                &lease,
                attempt_id,
                DispatchResponse::Unknown,
                now_ms,
                &response_hash,
            )
            .unwrap();
        let readback_hash = format!("{:064x}", u64::from(attempt_id) + 1_000);
        now_ms += 1;
        journal
            .record_readback(
                &lease,
                attempt_id,
                ReadbackResult::NotApplied,
                now_ms,
                &readback_hash,
            )
            .unwrap();
    }

    assert!(matches!(
        journal.begin_attempt(&lease, now_ms + 1),
        Err(JournalError::LimitExceeded)
    ));
    let other = OperationIntentV1::new(
        "op-02",
        "req-02",
        "project-01",
        "1".repeat(64),
        "2".repeat(64),
    )
    .unwrap();
    journal.prepare(&other, 501).unwrap();
    assert_eq!(
        journal.get("op-02").unwrap().unwrap().state,
        OperationState::Ready
    );
}

#[test]
fn repeated_ambiguous_readbacks_have_a_per_attempt_bound() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 100).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &"d".repeat(64),
        )
        .unwrap();

    for index in 0..4_u64 {
        let evidence = format!("{index:064x}");
        let state = journal
            .record_readback(
                &lease,
                attempt,
                ReadbackResult::Ambiguous,
                104 + index as i64,
                &evidence,
            )
            .unwrap();
        assert_eq!(state.state, OperationState::OutcomeUnknown);
        // An acknowledgement replay for the same evidence is idempotent.
        if index == 0 {
            journal
                .record_readback(&lease, attempt, ReadbackResult::Ambiguous, 104, &evidence)
                .unwrap();
        }
    }

    assert!(matches!(
        journal.record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            200,
            &"f".repeat(64),
        ),
        Err(JournalError::LimitExceeded)
    ));
}

#[test]
fn ambiguous_readback_sharing_response_digest_is_recorded_once_and_survives_restart() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    let shared_evidence = "d".repeat(64);
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &shared_evidence,
        )
        .unwrap();

    let observed = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            104,
            &shared_evidence,
        )
        .unwrap();
    assert_eq!(observed.state, OperationState::OutcomeUnknown);
    let history = journal.history("op-01").unwrap();
    assert_eq!(history.len(), 4, "the first readback is a distinct receipt");
    assert_eq!(history[2].kind, JournalEventKind::ResponseRecorded);
    assert_eq!(history[3].kind, JournalEventKind::ReadbackRecorded);
    assert_eq!(history[3].occurred_at_ms, 104);
    assert_eq!(
        history[3].evidence_sha256.as_deref(),
        Some(shared_evidence.as_str())
    );
    drop(journal);

    let mut reopened = Journal::open(db.path()).unwrap();
    assert_eq!(reopened.get("op-01").unwrap().unwrap(), observed);
    assert_eq!(reopened.history("op-01").unwrap(), history);
    reopened
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            105,
            &shared_evidence,
        )
        .unwrap();
    assert_eq!(reopened.history("op-01").unwrap(), history);
}

#[test]
fn first_ambiguous_readback_sharing_response_digest_consumes_readback_budget() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    let shared_evidence = "d".repeat(64);
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &shared_evidence,
        )
        .unwrap();
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            104,
            &shared_evidence,
        )
        .unwrap();
    for index in 0..3_u64 {
        journal
            .record_readback(
                &lease,
                attempt,
                ReadbackResult::Ambiguous,
                105 + index as i64,
                &format!("{index:064x}"),
            )
            .unwrap();
    }
    let history = journal.history("op-01").unwrap();
    assert!(matches!(
        journal.record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            108,
            &"f".repeat(64),
        ),
        Err(JournalError::LimitExceeded)
    ));
    assert_eq!(journal.history("op-01").unwrap(), history);
    assert_eq!(
        history
            .iter()
            .filter(|event| event.kind == JournalEventKind::ReadbackRecorded)
            .count(),
        4
    );
}

#[test]
fn historical_not_applied_replay_after_restart_cannot_reopen_retry() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &"d".repeat(64),
        )
        .unwrap();
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::NotApplied,
            104,
            &"e".repeat(64),
        )
        .unwrap();
    let current = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            105,
            &"f".repeat(64),
        )
        .unwrap();
    let history = journal.history("op-01").unwrap();
    drop(journal);
    let mut reopened = Journal::open(db.path()).unwrap();
    let replay = reopened
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::NotApplied,
            106,
            &"e".repeat(64),
        )
        .unwrap();
    let retry = reopened.begin_attempt(&lease, 107);
    assert!(
        matches!(retry, Err(JournalError::OutcomeRequiresReadback)),
        "older evidence reopened retry: {retry:?}"
    );
    assert_eq!(replay, current);
    assert_eq!(reopened.get("op-01").unwrap().unwrap(), current);
    assert_eq!(reopened.history("op-01").unwrap(), history);
}

#[test]
fn historical_replay_preserves_each_newer_readback_outcome() {
    for first in [ReadbackResult::NotApplied, ReadbackResult::Ambiguous] {
        for latest in [
            ReadbackResult::NotApplied,
            ReadbackResult::Ambiguous,
            ReadbackResult::Applied,
            ReadbackResult::Partial,
        ] {
            let db = TestDb::new();
            let mut journal = Journal::open(db.path()).unwrap();
            journal.prepare(&intent(), 100).unwrap();
            let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
            let attempt = journal.begin_attempt(&lease, 102).unwrap();
            journal
                .record_response(
                    &lease,
                    attempt,
                    DispatchResponse::Unknown,
                    103,
                    &"d".repeat(64),
                )
                .unwrap();
            journal
                .record_readback(&lease, attempt, first, 104, &"e".repeat(64))
                .unwrap();
            let current = journal
                .record_readback(&lease, attempt, latest, 105, &"f".repeat(64))
                .unwrap();
            let history = journal.history("op-01").unwrap();
            let replay = journal
                .record_readback(&lease, attempt, first, 106, &"e".repeat(64))
                .unwrap();
            assert_eq!(replay, current, "first={first:?}, latest={latest:?}");
            assert_eq!(journal.history("op-01").unwrap(), history);
            match latest {
                ReadbackResult::NotApplied => {
                    assert_eq!(journal.begin_attempt(&lease, 107).unwrap(), 2)
                }
                ReadbackResult::Ambiguous => assert!(matches!(
                    journal.begin_attempt(&lease, 107),
                    Err(JournalError::OutcomeRequiresReadback)
                )),
                _ => assert!(matches!(
                    journal.begin_attempt(&lease, 107),
                    Err(JournalError::TerminalState)
                )),
            }
        }
    }
}

#[test]
fn historical_replays_do_not_consume_per_attempt_readback_budget() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let attempt = journal.begin_attempt(&lease, 102).unwrap();
    // A response digest alone must not make the first readback a duplicate.
    let first_evidence = "d".repeat(64);
    journal
        .record_response(
            &lease,
            attempt,
            DispatchResponse::Unknown,
            103,
            &first_evidence,
        )
        .unwrap();
    let first = journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::NotApplied,
            104,
            &first_evidence,
        )
        .unwrap();
    assert_eq!(first.state, OperationState::NotAppliedObserved);
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            105,
            &"e".repeat(64),
        )
        .unwrap();
    let history = journal.history("op-01").unwrap();
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::NotApplied,
            106,
            &first_evidence,
        )
        .unwrap();
    assert_eq!(journal.history("op-01").unwrap(), history);
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            107,
            &"f".repeat(64),
        )
        .unwrap();
    journal
        .record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            108,
            &"0".repeat(64),
        )
        .unwrap();
    let current = journal.get("op-01").unwrap().unwrap();
    let history = journal.history("op-01").unwrap();
    assert_eq!(
        journal
            .record_readback(
                &lease,
                attempt,
                ReadbackResult::NotApplied,
                109,
                &first_evidence
            )
            .unwrap(),
        current
    );
    assert_eq!(journal.history("op-01").unwrap(), history);
    assert!(matches!(
        journal.record_readback(
            &lease,
            attempt,
            ReadbackResult::Ambiguous,
            110,
            &"1".repeat(64)
        ),
        Err(JournalError::LimitExceeded)
    ));
    assert_eq!(journal.history("op-01").unwrap(), history);
}

#[test]
fn known_readback_digest_is_scoped_to_operation_attempt_and_current_lease() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 1_000).unwrap();
    let first = journal.begin_attempt(&lease, 102).unwrap();
    journal
        .record_response(
            &lease,
            first,
            DispatchResponse::Unknown,
            103,
            &"d".repeat(64),
        )
        .unwrap();
    journal
        .record_readback(
            &lease,
            first,
            ReadbackResult::NotApplied,
            104,
            &"e".repeat(64),
        )
        .unwrap();
    let second = journal.begin_attempt(&lease, 105).unwrap();
    journal
        .record_response(
            &lease,
            second,
            DispatchResponse::Unknown,
            106,
            &"d".repeat(64),
        )
        .unwrap();
    let current = journal
        .record_readback(
            &lease,
            second,
            ReadbackResult::NotApplied,
            107,
            &"e".repeat(64),
        )
        .unwrap();
    assert_eq!(current.state, OperationState::NotAppliedObserved);
    assert_eq!(
        journal
            .history("op-01")
            .unwrap()
            .iter()
            .filter(|e| e.kind == JournalEventKind::ReadbackRecorded)
            .count(),
        2
    );
    let other = OperationIntentV1::new(
        "op-02",
        "req-02",
        "project-02",
        "a".repeat(64),
        "b".repeat(64),
    )
    .unwrap();
    journal.prepare(&other, 108).unwrap();
    let other_lease = journal.claim("op-02", "executor-a", 109, 1_000).unwrap();
    let other_attempt = journal.begin_attempt(&other_lease, 110).unwrap();
    journal
        .record_response(
            &other_lease,
            other_attempt,
            DispatchResponse::Unknown,
            111,
            &"d".repeat(64),
        )
        .unwrap();
    let observed = journal
        .record_readback(
            &other_lease,
            other_attempt,
            ReadbackResult::NotApplied,
            112,
            &"e".repeat(64),
        )
        .unwrap();
    assert_eq!(observed.state, OperationState::NotAppliedObserved);
    let renewed = journal.claim("op-01", "executor-b", 2_000, 1_000).unwrap();
    let history = journal.history("op-01").unwrap();
    assert!(matches!(
        journal.record_readback(
            &lease,
            second,
            ReadbackResult::NotApplied,
            2_001,
            &"e".repeat(64)
        ),
        Err(JournalError::StaleFence)
    ));
    assert!(matches!(
        journal.record_readback(
            &renewed,
            first,
            ReadbackResult::NotApplied,
            2_002,
            &"e".repeat(64)
        ),
        Err(JournalError::StaleAttempt)
    ));
    assert_eq!(journal.history("op-01").unwrap(), history);
}

#[test]
fn foreign_intent_lease_cannot_clear_unknown_after_reopen() {
    let a = TestDb::new();
    let b = TestDb::new();
    let other = OperationIntentV1::new(
        "op-01",
        "req-01",
        "project-01",
        "a".repeat(64),
        "c".repeat(64),
    )
    .unwrap();
    let start = |db: &TestDb, operation: &OperationIntentV1| {
        let mut journal = Journal::open(db.path()).unwrap();
        journal.prepare(operation, 100).unwrap();
        let lease = journal.claim("op-01", "executor-a", 101, 100).unwrap();
        assert_eq!(journal.begin_attempt(&lease, 102).unwrap(), 1);
        journal
            .record_response(&lease, 1, DispatchResponse::Unknown, 103, &"d".repeat(64))
            .unwrap();
        lease
    };
    let foreign = start(&a, &intent());
    let current = start(&b, &other);
    let mut journal = Journal::open(b.path()).unwrap();
    let before = journal.history("op-01").unwrap();
    let evidence = "e".repeat(64);
    let receipt = journal.record_readback(&foreign, 1, ReadbackResult::NotApplied, 104, &evidence);
    let retry = journal.begin_attempt(&current, 105);
    assert_eq!(
        (receipt.map(|s| s.state), retry),
        (
            Err(JournalError::StaleFence),
            Err(JournalError::OutcomeRequiresReadback)
        )
    );
    assert_eq!(journal.history("op-01").unwrap(), before);
    let observed = journal
        .record_readback(&current, 1, ReadbackResult::Ambiguous, 106, &evidence)
        .unwrap();
    // A duplicate receipt cannot bypass the intent check either.
    assert_eq!(
        journal.record_readback(&foreign, 1, ReadbackResult::NotApplied, 107, &evidence),
        Err(JournalError::StaleFence)
    );
    assert_eq!(journal.get("op-01").unwrap(), Some(observed));
}

#[test]
fn lease_binds_every_intent_field_before_renew_dispatch_and_response() {
    let source = TestDb::new();
    let mut first = Journal::open(source.path()).unwrap();
    first.prepare(&intent(), 100).unwrap();
    let foreign = first.claim("op-01", "executor-a", 101, 100).unwrap();
    for (key, project, review, artifact) in [
        ("req-02", "project-01", "a", "b"),
        ("req-01", "project-02", "a", "b"),
        ("req-01", "project-01", "c", "b"),
        ("req-01", "project-01", "a", "c"),
    ] {
        let db = TestDb::new();
        let mut journal = Journal::open(db.path()).unwrap();
        let other = OperationIntentV1::new(
            "op-01",
            key,
            project,
            review.repeat(64),
            artifact.repeat(64),
        )
        .unwrap();
        journal.prepare(&other, 100).unwrap();
        let current = journal.claim("op-01", "executor-a", 101, 100).unwrap();
        let before = journal.get("op-01").unwrap();
        assert_eq!(
            journal.renew(&foreign, 102, 1000),
            Err(JournalError::StaleFence)
        );
        assert_eq!(
            journal.begin_attempt(&foreign, 103),
            Err(JournalError::StaleFence)
        );
        assert_eq!(journal.get("op-01").unwrap(), before);
        assert_eq!(journal.begin_attempt(&current, 104).unwrap(), 1);
        let evidence = "f".repeat(64);
        assert_eq!(
            journal.record_response(&foreign, 1, DispatchResponse::Applied, 105, &evidence),
            Err(JournalError::StaleFence)
        );
        let applied = journal
            .record_response(&current, 1, DispatchResponse::Applied, 106, &evidence)
            .unwrap();
        assert_eq!(
            journal.record_response(&foreign, 1, DispatchResponse::Applied, 107, &evidence),
            Err(JournalError::StaleFence)
        );
        assert_eq!(
            journal.record_response(&current, 1, DispatchResponse::Applied, 108, &evidence),
            Ok(applied)
        );
        assert_eq!(journal.history("op-01").unwrap().len(), 3);
    }
}

#[test]
fn inconsistent_stored_identity_blocks_claim_recovery_and_existing_lease() {
    let db = TestDb::new();
    let mut journal = Journal::open(db.path()).unwrap();
    journal.prepare(&intent(), 100).unwrap();
    let lease = journal.claim("op-01", "executor-a", 101, 100).unwrap();
    journal.begin_attempt(&lease, 102).unwrap();
    let before = journal.get("op-01").unwrap();
    let events = journal.history("op-01").unwrap();
    drop(journal);

    // Simulate an inconsistent row in this synthetic database. Restore the field
    // after exercising the failure paths to check the original state and history.
    let set_artifact = |digit: &str| {
        Connection::open(db.path())
            .unwrap()
            .execute(
                "UPDATE operations SET artifact_sha256 = ?1",
                [digit.repeat(64)],
            )
            .unwrap();
    };
    set_artifact("c");
    let mut journal = Journal::open(db.path()).unwrap();
    assert_eq!(journal.get("op-01"), Err(JournalError::Storage));
    assert_eq!(journal.history("op-01"), Err(JournalError::Storage));
    assert_eq!(journal.prepare(&intent(), 103), Err(JournalError::Storage));
    // The alternate key resolves the same row even if the operation ID is new.
    let same_request = OperationIntentV1::new(
        "op-02",
        "req-01",
        "project-01",
        "a".repeat(64),
        "b".repeat(64),
    )
    .unwrap();
    assert_eq!(
        journal.prepare(&same_request, 103),
        Err(JournalError::Storage)
    );
    assert_eq!(journal.renew(&lease, 104, 1000), Err(JournalError::Storage));
    assert_eq!(
        journal.begin_attempt(&lease, 105),
        Err(JournalError::Storage)
    );
    assert_eq!(
        journal.record_response(&lease, 1, DispatchResponse::Unknown, 106, &"d".repeat(64)),
        Err(JournalError::Storage)
    );
    assert_eq!(
        journal.record_readback(&lease, 1, ReadbackResult::Applied, 107, &"e".repeat(64)),
        Err(JournalError::Storage)
    );
    assert_eq!(
        journal.claim("op-01", "other", 201, 100),
        Err(JournalError::Storage)
    );
    drop(journal);
    set_artifact("b");
    let journal = Journal::open(db.path()).unwrap();
    assert_eq!(journal.get("op-01").unwrap(), before);
    assert_eq!(journal.history("op-01").unwrap(), events);
}

fn assert_foreign_schema_untouched(setup: &str, probe: &str, expected: &str) {
    let db = TestDb::new();
    let existing = Connection::open(db.path()).unwrap();
    existing.execute_batch(setup).unwrap();
    let mode_before: String = existing
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    drop(existing);
    let original = std::fs::read(db.path()).unwrap();
    let result = Journal::open(db.path()).map(drop);
    assert_eq!(result, Err(JournalError::UnsupportedSchema));
    assert!(std::fs::read(db.path()).unwrap() == original);
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = db.path().as_os_str().to_owned();
        sidecar.push(suffix);
        assert!(!PathBuf::from(sidecar).exists());
    }

    let reopened = Connection::open(db.path()).unwrap();
    let data: String = reopened.query_row(probe, [], |row| row.get(0)).unwrap();
    assert_eq!(data, expected);
    let mode: String = reopened
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(mode, mode_before);
    for marker in ["application_id", "user_version"] {
        let value: i64 = reopened
            .pragma_query_value(None, marker, |row| row.get(0))
            .unwrap();
        assert_eq!(value, 0, "{marker}");
    }
}

#[test]
fn view_only_database_is_never_initialized_as_a_journal() {
    assert_foreign_schema_untouched(
        "CREATE VIEW user_statistics AS SELECT 'retained' AS value;",
        "SELECT value FROM user_statistics",
        "retained",
    );
}

#[test]
fn sqlite_prefixed_user_table_keeps_its_data_and_mode() {
    assert_foreign_schema_untouched(
        "CREATE TABLE sqliteCache (value TEXT); INSERT INTO sqliteCache VALUES ('retained');",
        "SELECT value FROM sqliteCache",
        "retained",
    );
}

#[test]
fn leftover_autoincrement_schema_is_not_an_empty_database() {
    assert_foreign_schema_untouched(
        "CREATE TABLE previous (id INTEGER PRIMARY KEY AUTOINCREMENT); DROP TABLE previous;",
        "SELECT name FROM sqlite_schema WHERE type = 'table'",
        "sqlite_sequence",
    );
}

#[test]
fn empty_file_initializes_and_recognized_journal_reopens_with_its_intent() {
    let db = TestDb::new();
    std::fs::File::create_new(db.path()).unwrap();
    let snapshot = Journal::open(db.path())
        .unwrap()
        .prepare(&intent(), 100)
        .unwrap();
    let existing = Connection::open(db.path()).unwrap();
    for (marker, expected) in [("application_id", 0x5354_4a31), ("user_version", 1)] {
        let value: i64 = existing
            .pragma_query_value(None, marker, |row| row.get(0))
            .unwrap();
        assert_eq!(value, expected, "{marker}");
    }
    let mode: String = existing
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    drop(existing);
    let reopened = Journal::open(db.path()).unwrap();
    assert_eq!(reopened.get("op-01").unwrap(), Some(snapshot));
    assert_eq!(reopened.history("op-01").unwrap().len(), 1);

    // The existing WAL requirement excludes SQLite's private memory database.
    assert_eq!(
        Journal::open(":memory:").map(drop),
        Err(JournalError::Storage)
    );
}
