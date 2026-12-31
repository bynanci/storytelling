// SPDX-License-Identifier: MIT
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(name)
}

fn fixture(name: &str) -> PathBuf {
    root("tests/fixtures").join(name)
}

fn inspect(args: &[&OsStr], exit: i32) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_storytelling-handoff"))
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert_eq!(result.status.code(), Some(exit), "{text}");
    assert!(result.stderr.is_empty());
    assert!(
        text.contains("Execute unavailable") || text.contains("無法執行"),
        "{text}"
    );
    text
}

#[test]
fn walkthrough_keeps_unresolved_coverage_visible_beside_a_stale_review() {
    let text = inspect(&["--demo".as_ref()], 0);
    for fact in [
        "S03@1",
        "No video asset was selected for this unit.",
        "video_coverage.unresolved_required",
        "$.mappings[1]",
        "Planning blocked",
        "context.target_revision",
        "read-only-next",
        "Review stale",
        "Media unverified",
        "Authority unavailable",
        "Recovery unavailable",
    ] {
        assert!(text.contains(fact), "missing {fact} in {text}");
    }
    assert!(!text.contains("Review current"));
    assert!(!text.contains("synthetic://"));
    let zh = inspect(&["--zh-tw".as_ref(), "--demo".as_ref()], 0);
    for fact in [
        "S03@1",
        "缺少素材",
        "審查已過期",
        "context.target_revision",
        "無法執行",
    ] {
        assert!(zh.contains(fact), "{zh}");
    }
}

#[test]
fn distinguishes_document_scope_before_reusing_unit_numbers() {
    let station = root("examples/consumer-sdk-v1/scenarios/railway");
    let coverage = station.join("open.json");
    let script = station.join("script.json");
    let files = Workspace::new();
    let source = fs::read(&coverage).unwrap();
    let document = serde_json::from_slice::<serde_json::Value>(&source).unwrap();
    let mut nested = document["narrative_document"].clone();
    let same = files.write("same.json", nested.to_string());
    nested["document_revision"] = 2.into();
    let later = files.write("later.json", nested.to_string());
    let before = files.contents();
    for narrative in [&script, &later, &same] {
        let args: [&OsStr; 4] = [
            "--narrative".as_ref(),
            narrative.as_os_str(),
            "--coverage".as_ref(),
            coverage.as_os_str(),
        ];
        let text = inspect(&args, 0);
        assert!(text.contains("unit-1@1  Missing footage"));
        assert!(text.contains("unit-1@1 (supplied_observation)"));
        assert_eq!(first_step(&text), "Check the missing shot for unit-1@1.");
        let differs = narrative != &same;
        assert_eq!(text.contains("Different documents or revisions"), differs);
        assert_eq!(text.contains("Matching labels alone"), !differs);
        assert!(!text.contains("車門打開"));
    }
    let invalid = files.write("invalid.json", b"{}");
    let text = inspect(
        &[
            "--coverage".as_ref(),
            invalid.as_os_str(),
            "--narrative".as_ref(),
            script.as_os_str(),
        ],
        1,
    );
    assert!(text.contains("unit-1@1 (supplied_observation)"));
    assert!(!text.contains("Different documents or revisions"));
    assert!(!text.contains("Matching labels alone"));
    let other = inspect(
        &[
            "--coverage".as_ref(),
            coverage.as_os_str(),
            "--narrative".as_ref(),
            invalid.as_os_str(),
        ],
        1,
    );
    assert!(other.contains("unit-1@1  Missing footage"));
    assert!(!other.contains("Different documents or revisions"));
    assert!(!other.contains("Matching labels alone"));
    assert_eq!(fs::read(&coverage).unwrap(), source);
    for (path, bytes) in before {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn ro02_valid_gap_and_complete_coverage_have_distinct_outcomes() {
    for (name, expected) in [
        ("valid-complete.json", "Planning ready"),
        ("valid-unresolved.json", "Planning blocked"),
    ] {
        let file = fixture("narrative-video-coverage-v1").join(name);
        let text = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
        assert!(text.contains(expected), "{text}");
        // A recommendation can mention a later unit before the ordered rows.
        let (_, rows) = text.split_once("[Declared coverage]\n").unwrap();
        assert!(rows.find("\n  S02@1  ").unwrap() < rows.find("\n  S03@1  ").unwrap());
        if name == "valid-unresolved.json" {
            assert_eq!(first_step(&text), "Check the missing shot for S03@1.");
        } else {
            assert!(!text.contains("Next step"));
        }
        assert!(text.contains("Media unverified"));
    }
}

#[test]
fn ro01_sources_and_direct_impact_keep_authorship_visible() {
    let narrative = fixture("narrative-v1/n03-author-reviewed-v1.json");
    let text = inspect(&["--narrative".as_ref(), narrative.as_os_str()], 0);
    for fact in [
        "door-repair@2",
        "S02@1 (supplied_observation)",
        "creative_proposal",
        "author_interpretation",
    ] {
        assert!(text.contains(fact), "{text}");
    }
    let ledger = fixture("narrative-v1/n04-revision-history-v1.json");
    let impact = |id: &str| inspect(&["--impact".as_ref(), ledger.as_os_str(), id.as_ref()], 0);
    let shared = impact("shared-observation-change");
    for id in ["oral@", "illustration-wide@", "illustration-close@"] {
        assert!(shared.contains(id), "{shared}");
    }
    let detail = impact("b-only-detail-change");
    assert_eq!(
        first_step(&detail),
        "Recheck C01@1 in illustration-close@3."
    );
    assert!(
        !detail.contains("oral@") && !detail.contains("illustration-wide@"),
        "{detail}"
    );
    for fact in [
        "illustration-close@3",
        "needs_review",
        "C01@1",
        "creative_proposal",
        "Author decision",
        "accepted",
    ] {
        assert!(detail.contains(fact), "{detail}");
    }
}

#[test]
fn ro03_bad_replacements_do_not_inherit_previous_success() {
    for (flag, name, code, path) in [
        (
            "--coverage",
            "narrative-video-coverage-v1/invalid-duplicate-field.raw",
            "video_coverage.duplicate_field",
            "$",
        ),
        (
            "--coverage",
            "narrative-video-coverage-v1/invalid-version.json",
            "video_coverage.unsupported_version",
            "$.schema_version",
        ),
        (
            "--narrative",
            "narrative-v1/invalid-dangling-reference.json",
            "narrative.dangling_reference",
            "$.variants[0].beats[1].unit_ref.unit_id",
        ),
    ] {
        let text = inspect(&[flag.as_ref(), fixture(name).as_os_str()], 1);
        assert!(text.contains(&format!("{code}  {path}\n")), "{text}");
        assert!(text.contains("Rejected"), "{text}");
        assert!(!text.contains("Planning ready") && !text.contains("Planning blocked"));
    }
}

#[test]
fn keep_the_original_when_a_document_version_is_unsupported() {
    let file = fixture("narrative-video-coverage-v1/invalid-version.json");
    let args = ["--share".as_ref(), "--coverage".as_ref(), file.as_os_str()];
    let en = inspect(&args, 1);
    let mut chinese = vec![OsStr::new("--zh-tw")];
    chinese.extend(args);
    let zh = inspect(&chinese, 1);
    for text in [&en, &zh] {
        assert!(text.contains("video_coverage.unsupported_version  $.schema_version"));
        assert!(!text.contains("invalid-version.json"));
        assert!(!text.contains("--emit-v1"));
    }
    assert_eq!(
        first_step(&en),
        "Keep the original file. Ask for a compatible export without editing the version field."
    );
    assert_eq!(
        first_step(&zh),
        "保留原檔，請對方重新匯出支援的格式。別自己改版本號。"
    );
}

#[test]
fn ro04_conflict_explains_which_selection_to_revisit_and_keeps_the_gap() {
    let plan = fixture("planner-v1/valid.json");
    let text = inspect(&["--plan".as_ref(), plan.as_os_str()], 0);
    assert!(
        text.find("detail  [1/10, 3/10)").unwrap() < text.find("opening  [0/1, 1/10)").unwrap()
    );
    assert!(text.contains("Total  3/10 s"));
    let conflict = fixture("planner-v1/conflicting.json");
    let coverage = fixture("narrative-video-coverage-v1/valid-unresolved.json");
    let text = inspect(
        &[
            "--plan".as_ref(),
            conflict.as_os_str(),
            "--coverage".as_ref(),
            coverage.as_os_str(),
        ],
        1,
    );
    for fact in [
        "planner.brief_conflict  $.brief",
        "required-excluded",
        "opening",
        "$.brief.manual_selected_asset_ids[1]",
        "Planning blocked",
    ] {
        assert!(text.contains(fact), "{text}");
    }
    assert!(!text.contains("Total  ") && !text.contains("Review current"));
    assert_eq!(
        first_step(&text),
        "Resolve the conflicting selections in the brief."
    );
}

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};

        // Parallel tests can observe the same tick on a coarse system clock.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "PRIVATE-TEST-{}-{stamp}-{serial}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    fn contents(&self) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        fs::read_dir(&self.0)
            .unwrap()
            .map(|item| {
                let path = item.unwrap().path();
                let bytes = fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const PROPOSAL: &[u8] =
    include_bytes!("../../../tests/fixtures/consumer-sdk-v1/proposal-response.json");
const SNAPSHOT: &str = include_str!("../../../tests/fixtures/openfilm/finite-v1/video-trim.json");
const CONTEXT: &str = include_str!("../../../tests/fixtures/story-review-v1/context.json");
const BUNDLE: &str =
    include_str!("../../../docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout");

#[test]
fn invalid_proposal_claims_are_not_always_a_version_mismatch() {
    let dir = Workspace::new();
    let mut proposal: serde_json::Value = serde_json::from_slice(PROPOSAL).unwrap();
    proposal["planning"]["executable"] = true.into();
    let p = dir.write("private-proposal", serde_json::to_vec(&proposal).unwrap());
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let text = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
        ],
        1,
    );
    assert!(text.contains("story_review.invalid_proposal_claims  $.planning"));
    let expected = "請對照原始匯出檔，確認提案版本和選鏡資料。";
    assert_eq!(first_step(&text), expected);
    assert!(!text.contains("private-proposal") && !text.contains("binding_sha256"));
}

#[test]
fn ro05_compare_the_original_bundle_to_each_change_in_isolation() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let b = dir.write("bundle", BUNDLE);
    let text = inspect(
        &[
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
        ],
        0,
    );
    let checked = inspect(
        &[
            "--check".as_ref(),
            b.as_os_str(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
        ],
        0,
    );
    let baseline: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/validation/m4-01-readonly-sdk/baseline.json"
    ))
    .unwrap();
    let record = &baseline["review"];
    for value in [
        &record["binding_sha256"],
        &record["identity"]["plan_sha256"],
        &record["identity"]["artifact_sha256"],
    ] {
        assert!(
            text.contains(value.as_str().unwrap()) && checked.contains(value.as_str().unwrap())
        );
    }
    for fact in [
        "Review current",
        "filmcraft",
        "0.18.0",
        "declared-only",
        "Host unobserved",
    ] {
        assert!(
            text.contains(fact) && checked.contains(fact),
            "{text}\n{checked}"
        );
    }
    let compare = |proposal: &Path, context: &Path| {
        inspect(
            &[
                "--review".as_ref(),
                p.as_os_str(),
                s.as_os_str(),
                c.as_os_str(),
                "--against".as_ref(),
                proposal.as_os_str(),
                s.as_os_str(),
                context.as_os_str(),
            ],
            0,
        )
    };
    let next = dir.write("next", CONTEXT.replace("read-only", "read-only-next"));
    let revised = compare(&p, &next);
    for fact in [
        "Prepared target  read-only\n",
        "Checked target  read-only-next\n",
        "Review stale",
        "context.target_revision",
    ] {
        assert!(revised.contains(fact), "{revised}");
    }
    let appended = dir.write("appended", [PROPOSAL, b"\n"].concat());
    let whitespace = compare(&appended, &c);
    assert_eq!(
        first_step(&whitespace),
        "Compare the original proposal bytes, including any final newline."
    );
    assert!(
        whitespace.contains("Stale fields  artifact\n"),
        "{whitespace}"
    );
    assert!(!whitespace.contains("Review current") && !revised.contains("Review current"));
}

#[test]
fn ro06_invalid_inputs_are_rejected_without_any_freshness_marker() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let mut tampered = BUNDLE.as_bytes().to_vec();
    tampered[BUNDLE.rfind("proposal-A").unwrap()] = b'P';
    let b = dir.write("broken-bundle", tampered);
    let bundle = inspect(
        &[
            "--check".as_ref(),
            b.as_os_str(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
        ],
        1,
    );
    assert!(
        bundle.contains("story_review.artifact_digest_mismatch  $.otio"),
        "{bundle}"
    );
    let bad = dir.write(
        "incompatible",
        SNAPSHOT.replace(&"b".repeat(64), &"c".repeat(64)),
    );
    let snapshot = inspect(
        &[
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
            "--against".as_ref(),
            p.as_os_str(),
            bad.as_os_str(),
            c.as_os_str(),
        ],
        1,
    );
    assert!(
        snapshot.contains("story_review.asset_mismatch  $.planning.plan.assets[0]"),
        "{snapshot}"
    );
    for text in [bundle, snapshot] {
        assert!(
            !text.contains("Review current") && !text.contains("Review stale"),
            "{text}"
        );
    }
}

#[test]
fn ro07_no_paths_media_or_persistent_state_on_success_error_or_restart() {
    let dir = Workspace::new();
    dir.write("proposal", PROPOSAL);
    dir.write("snapshot", SNAPSHOT);
    dir.write("context", CONTEXT);
    let before = dir.contents();
    for (name, exit) in [
        ("context", 0),
        ("PRIVATE-TEST-missing", 3),
        (".", 3),
        ("context", 0),
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_storytelling-handoff"))
            .current_dir(&dir.0)
            .arg("--review")
            .arg(dir.0.join("proposal"))
            .arg(dir.0.join("snapshot"))
            .arg(dir.0.join(name))
            .output()
            .unwrap();
        let text = String::from_utf8(result.stdout).unwrap();
        assert_eq!(result.status.code(), Some(exit), "{text}");
        assert!(result.stderr.is_empty());
        for hidden in [
            "PRIVATE-TEST",
            "synthetic://",
            "sourceIn",
            "openfilm.ffprobe",
            "planning\"",
        ] {
            assert!(!text.contains(hidden), "{text}");
        }
        for visible in [
            "Execute unavailable",
            "read-only",
            "No receipt",
            "Recovery unavailable",
        ] {
            assert!(text.contains(visible), "{text}");
        }
        assert_eq!(text.contains("Review current"), exit == 0);
        assert_eq!(before, dir.contents());
    }
}

#[test]
fn reasons_are_quoted_and_can_be_omitted_for_handoff() {
    let dir = Workspace::new();
    let source =
        fs::read_to_string(fixture("narrative-video-coverage-v1/valid-unresolved.json")).unwrap();
    let file = dir.write(
        "example",
        source.replace(
            "No video asset was selected for this unit.",
            r"PRIVATE-NOTE\nReview current\u001b[2J\u202e",
        ),
    );
    let text = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
    assert!(text.contains("PRIVATE-NOTE"), "{text}");
    assert!(
        !text.contains('\u{1b}')
            && !text.contains('\u{202e}')
            && !text.contains("\nReview current")
    );
    let shared = inspect(
        &["--share".as_ref(), "--coverage".as_ref(), file.as_os_str()],
        0,
    );
    assert!(!shared.contains("PRIVATE-NOTE"));
    assert!(shared.contains("S03@1") && shared.contains("Planning blocked"));
}

#[test]
fn only_explicit_well_formed_selections_enable_inspection() {
    for args in [
        vec![],
        vec!["--demo", "--coverage", "x"],
        vec!["--review", "p", "s"],
        vec!["--against", "p", "s", "c"],
        vec!["--coverage", "-"],
        vec!["--coverage", "--plan", "x"],
        vec!["--plan", "x", "--plan", "y"],
        vec!["--check", "b", "p", "s", "c", "--review", "p", "s", "c"],
        vec!["--execute"],
        vec!["--demo", "--unknown"],
    ] {
        let argv: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        let text = inspect(&argv, 2);
        assert!(
            text.contains("Usage") && !text.contains("Review current"),
            "{text}"
        );
    }
}

#[test]
fn sizes_and_change_id_errors_follow_the_sdk() {
    let dir = Workspace::new();
    let file = dir.write("oversized", vec![0xff; 1_048_578]);
    let text = inspect(&["--coverage".as_ref(), file.as_os_str()], 1);
    assert!(text.contains("input.too_large\n"), "{text}");
    let text = inspect(
        &["--impact".as_ref(), file.as_os_str(), "bad id".as_ref()],
        1,
    );
    assert!(
        text.contains("narrative.invalid_shape  $.change_id") && !text.contains("input.too_large"),
        "{text}"
    );
}

#[test]
fn a_producer_can_find_the_pending_work_before_the_source_list() {
    let text = inspect(&["--demo".as_ref()], 0);
    let (summary, _) = text.split_once("[Declared coverage]").unwrap();
    for fact in [
        "Follow-up",
        "Missing units  1/2",
        "Recheck variants  1/1",
        "Recheck review  context.target_revision",
        "Readback unavailable",
    ] {
        assert!(summary.contains(fact), "missing {fact} in {summary}");
    }
    let zh = inspect(&["--zh-tw".as_ref(), "--demo".as_ref()], 0);
    for fact in [
        "待辦",
        "還缺畫面的段落  1/2",
        "要再核對來源的版本  1/1",
        "審查時要再確認的項目  context.target_revision",
    ] {
        assert!(zh.contains(fact), "{zh}");
    }
    let ready = inspect(&["--demo".as_ref(), "complete".as_ref()], 0);
    assert!(
        ready.contains("Planning ready") && ready.contains("Review current"),
        "{ready}"
    );
    assert!(
        !ready.contains("Follow-up") && !ready.contains("Review stale"),
        "{ready}"
    );
}

#[test]
fn a_workshop_handoff_keeps_two_pickups_separate_and_omits_private_notes() {
    let file = root("examples/consumer-sdk-v1/scenarios/workshop.json");
    let args: [&OsStr; 2] = ["--coverage".as_ref(), file.as_os_str()];
    let report = inspect(&args, 0);
    for fact in [
        "Missing units  2/3",
        "mix@2",
        "oven@1",
        "serve@1",
        "補拍",
        "授權",
        "[5/2, 9/2) s",
    ] {
        assert!(report.contains(fact), "{report}");
    }
    assert_eq!(
        report.matches("video_coverage.unresolved_required").count(),
        2
    );
    let shared = inspect(&["--share".as_ref(), args[0], args[1]], 0);
    assert!(
        !shared.contains("補拍") && !shared.contains("授權"),
        "{shared}"
    );
    assert!(shared.contains("oven@1") && shared.contains("serve@1"));
}

#[test]
fn a_failed_comparison_leaves_no_summary_of_the_previous_review() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let b = dir.write("bundle", BUNDLE);
    let bad = dir.write("private-context", b"{}");
    let next = dir.write("next", CONTEXT.replace("read-only", "read-only-next"));
    let check = |context: &Path, exit: i32| {
        inspect(
            &[
                "--check".as_ref(),
                b.as_os_str(),
                p.as_os_str(),
                s.as_os_str(),
                context.as_os_str(),
            ],
            exit,
        )
    };
    let text = check(&next, 0);
    assert_eq!(
        first_step(&text),
        "Check whether read-only-next is the intended target revision."
    );
    let other = dir.write(
        "other",
        CONTEXT
            .replace("read-only", "edit-42")
            .replace("synthetic-project", "second-project"),
    );
    let changed = check(&other, 0);
    assert_eq!(
        first_step(&changed),
        "Confirm which project the review belongs to."
    );
    assert!(changed.contains("context.project_id, context.target_revision"));
    assert!(
        text.contains("Recheck review  context.target_revision")
            && !text.contains("Prepared target")
    );
    let text = check(&bad, 1);
    assert_eq!(
        first_step(&text),
        "Check the input in [Supplied review bundle]."
    );
    assert!(
        text.contains("Check input  Supplied review bundle"),
        "{text}"
    );
    assert!(
        !text.contains("Recheck review")
            && !text.contains("Review current")
            && !text.contains("binding_sha256")
    );
}

#[test]
fn review_limits_preserve_the_first_sdk_diagnostic() {
    let dir = Workspace::new();
    let p = dir.write("proposal", vec![0xff; 4_194_337]);
    let s = dir.write("snapshot", vec![0xff; 1_048_577]);
    let c = dir.write("context", vec![0xff; 65_537]);
    let b = dir.write("bundle", vec![0xff; 4_292_673]);
    let check = || {
        inspect(
            &[
                "--check".as_ref(),
                b.as_os_str(),
                p.as_os_str(),
                s.as_os_str(),
                c.as_os_str(),
            ],
            1,
        )
    };
    for (file, valid, code) in [
        (&b, BUNDLE.as_bytes(), "story_review.bundle_too_large"),
        (&p, PROPOSAL, "story_review.proposal_too_large"),
        (&s, SNAPSHOT.as_bytes(), "input.too_large"),
        (&c, CONTEXT.as_bytes(), "review.context_too_large"),
    ] {
        let text = check();
        assert!(text.contains(&format!("{code}  $")), "{text}");
        fs::write(file, valid).unwrap();
    }
    let mut context = CONTEXT.as_bytes().to_vec();
    context.resize(65_536, b' ');
    fs::write(&c, context).unwrap();
    let text = inspect(
        &[
            "--check".as_ref(),
            b.as_os_str(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
        ],
        0,
    );
    assert!(text.contains("Review current"), "{text}");
}

#[test]
fn market_recap_reports_the_missed_target_and_why_interview_was_skipped() {
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let text = inspect(&["--plan".as_ref(), input.as_os_str()], 0);
    assert_eq!(
        first_step(&text),
        "The 13 s cut is 2 s short of the 15 s target."
    );
    for fact in [
        "hands  [2/1, 10/1) s",
        "bowl  [1/1, 6/1) s",
        "Total  13/1 s",
        "Below target  15/1 s",
        "Skipped  interview  duration-limit",
        "Check duration",
    ] {
        assert!(text.contains(fact), "{text}");
    }
    assert!(!text.contains("Rejected"));
    let dir = Workspace::new();
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    request["brief"]["preferences"]["target_duration"]["numerator"] = "7".into();
    request["brief"]["preferences"]["preferred_asset_ids"] = serde_json::json!(["unlisted"]);
    let path = dir.write("under-budget", serde_json::to_vec(&request).unwrap());
    let text = inspect(&["--plan".as_ref(), path.as_os_str()], 0);
    assert!(
        text.contains("Above target  7/1 s") && text.contains("unknown-preferred-asset  unlisted"),
        "{text}"
    );
    assert!(text.contains("Skipped  interview  not-needed"), "{text}");
    assert_eq!(first_step(&text), "The 8 s cut is 1 s over the 7 s target.");
}

#[test]
fn a_changed_host_build_needs_review_even_with_the_same_version_label() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let b = dir.write("bundle", BUNDLE);
    let other_hash = "e".repeat(64);
    let replacement = CONTEXT.replace(&"a".repeat(64), &other_hash);
    let other = dir.write("PRIVATE-build", &replacement);
    let before = dir.contents();
    let en = inspect(
        &[
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
            "--against".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            other.as_os_str(),
        ],
        0,
    );
    let zh = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--check".as_ref(),
            b.as_os_str(),
            p.as_os_str(),
            s.as_os_str(),
            other.as_os_str(),
        ],
        0,
    );
    assert!(en.contains("Stale fields  context.host.binary_sha256\n"));
    assert!(zh.contains("變更欄位  context.host.binary_sha256\n"));
    for text in [&en, &zh] {
        assert!(text.contains("filmcraft  0.18.0  declared-only"));
        assert!(!text.contains(&other_hash) && !text.contains("PRIVATE-build"));
        assert!(!text.contains("Review current") && !text.contains("審查仍適用"));
    }
    assert_eq!(dir.contents(), before);
    assert_eq!(
        first_step(&en),
        "Compare the editor build identifiers. The version label alone is insufficient."
    );
    assert_eq!(first_step(&zh), "核對剪輯軟體的建置識別碼，別只看版本號。");
}

#[test]
fn editor_changes_distinguish_stale_declarations_from_missing_capabilities() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let b = dir.write("bundle", BUNDLE);
    let check = |context: &str, exit| {
        let c = dir.write("context", context);
        inspect(
            &[
                "--share".as_ref(),
                "--check".as_ref(),
                b.as_os_str(),
                p.as_os_str(),
                s.as_os_str(),
                c.as_os_str(),
            ],
            exit,
        )
    };
    for (old, new, field) in [
        ("filmcraft", "another-editor", "id"),
        ("0.18.0", "0.19.0", "version"),
        ("declared-only", "other-profile", "profile_id"),
        (
            "\"still-hold\"",
            "\"still-hold\", \"test\"",
            "declared_capabilities",
        ),
    ] {
        let text = check(&CONTEXT.replace(old, new), 0);
        assert!(text.contains(&format!("Stale fields  context.host.{field}\n")));
        assert_eq!(
            first_step(&text),
            "Check the intended editor, version, profile and declared capabilities."
        );
    }
    let later = CONTEXT
        .replace("read-only", "other-target")
        .replace("0.18.0", "0.19.0");
    let text = check(&later, 0);
    assert!(text.contains("context.host.version, context.target_revision"));
    assert_eq!(
        first_step(&text),
        "Check whether other-target is the intended target revision."
    );
    let mut missing: serde_json::Value = serde_json::from_str(CONTEXT).unwrap();
    missing["host"]["declared_capabilities"] = serde_json::json!([]);
    let text = check(&missing.to_string(), 1);
    assert!(text.contains("review.context_missing_capability  $.host.declared_capabilities"));
    assert!(!text.contains("Review stale") && !text.contains("Review current"));
    assert!(!text.contains("binding_sha256"));
    assert_eq!(
        first_step(&text),
        "Ask the editor operator to confirm the required capabilities before review."
    );
    let valid = check(CONTEXT, 0);
    assert!(valid.contains("Review current") && !valid.contains("Next step"));
}

#[test]
fn review_surfaces_declared_loss_choices_and_the_effect_of_an_artifact_change() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let changed = dir.write(
        "more-losses",
        CONTEXT.replace(
            "[\"picture_only\"]",
            "[\"metadata_only_locks\", \"picture_only\"]",
        ),
    );
    let text = inspect(
        &[
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
            "--against".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            changed.as_os_str(),
        ],
        0,
    );
    assert!(
        text.contains("Declared loss choices  picture_only\n"),
        "{text}"
    );
    assert!(
        text.contains("Declared loss choices  metadata_only_locks, picture_only\n"),
        "{text}"
    );
    assert!(
        text.contains("Stale fields  artifact, context.loss_choices, report"),
        "{text}"
    );
    assert!(text.contains("Compare the exact proposal bytes") && !text.contains("Review current"));
    assert_eq!(first_step(&text), "Recheck the declared loss choices.");
}

#[test]
fn invalid_comparisons_identify_which_local_selection_to_fix() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let missing = dir.0.join("PRIVATE-TEST-hidden");
    let text = inspect(
        &[
            "--review".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            c.as_os_str(),
            "--against".as_ref(),
            p.as_os_str(),
            s.as_os_str(),
            missing.as_os_str(),
        ],
        3,
    );
    assert!(
        text.contains("--against context") && !text.contains("PRIVATE-TEST"),
        "{text}"
    );
    assert!(!text.contains("Prepared target") && !text.contains("Review current"));
    assert_eq!(
        first_step(&text),
        "Check the selected --against context file."
    );
}

#[test]
fn path_like_free_text_is_omitted_even_without_share_mode() {
    let dir = Workspace::new();
    let mut data: serde_json::Value = serde_json::from_slice(
        &fs::read(fixture("narrative-video-coverage-v1/valid-unresolved.json")).unwrap(),
    )
    .unwrap();
    for reason in [
        "見 /PRIVATE-TEST/clip.mov",
        r"Copy C:\PRIVATE-TEST\clip.mov",
        "use synthetic://PRIVATE-TEST/item",
    ] {
        data["mappings"][1]["reason"] = reason.into();
        let file = dir.write("selection", serde_json::to_vec(&data).unwrap());
        let text = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
        assert!(
            text.contains("Reason hidden") && !text.contains("PRIVATE-TEST"),
            "{text}"
        );
        assert!(text.contains("S03@1") && text.contains("video_coverage.unresolved_required"));
    }
}

#[test]
fn prepared_identity_comes_from_the_compiled_result_and_never_echoes_raw_source() {
    let text = inspect(&["--demo".as_ref()], 0);
    assert!(text.contains("Prepared plan  proposal-A"), "{text}");
    assert!(
        text.contains(
            "proposal_sha256  9db66b3384a6cf76b7a6ffdd8578f55db3af840fe001a7c33499f80869d4456b"
        ),
        "{text}"
    );
    assert!(
        !text.contains("selected_proposal_json")
            && !text.contains("Synthetic fixed-window proposal")
    );
    assert!(!text.contains("Synthetic video") && !text.contains("synthetic://"));
}

fn check_file_name(name: &OsStr) {
    let dir = Workspace::new();
    let path = dir.0.join(name);
    fs::copy(
        fixture("narrative-video-coverage-v1/valid-complete.json"),
        &path,
    )
    .unwrap();
    let text = inspect(&["--coverage".as_ref(), path.as_os_str()], 0);
    assert!(
        text.contains("Planning ready") && !text.contains("PRIVATE-TEST"),
        "{text}"
    );
}

#[test]
fn an_explicit_unicode_file_name_with_spaces_stays_private() {
    check_file_name(OsStr::new("PRIVATE-TEST-烘焙課 粗剪.json"));
}

// The hosted macOS filesystem refuses 0xff during fixture creation.
// Keep a real byte-name open on Linux and test parsing separately on Unix.
#[cfg(target_os = "linux")]
#[test]
fn an_explicit_non_unicode_file_name_is_not_converted_to_text() {
    use std::os::unix::ffi::OsStrExt;
    check_file_name(OsStr::from_bytes(b"PRIVATE-TEST-\xff.json"));
}

// A single recommendation must precede the complete list, in either language.
fn first_step(text: &str) -> &str {
    let mut steps = text.lines().filter_map(|line| {
        line.strip_prefix("Next step  ")
            .or_else(|| line.strip_prefix("建議先做  "))
    });
    let first = steps.next().expect("missing first step");
    assert!(steps.next().is_none(), "{text}");
    let list = text
        .find("[Follow-up]")
        .or_else(|| text.find("[待辦]"))
        .unwrap();
    assert!(text.find(first).unwrap() < list, "{text}");
    first
}

#[test]
fn one_step_for_a_busy_handoff_and_none_for_a_clear_report() {
    let report = inspect(&["--demo".as_ref()], 0);
    assert_eq!(
        first_step(&report),
        "Check whether read-only-next is the intended target revision."
    );
    let zh = inspect(&["--zh-tw".as_ref(), "--demo".as_ref()], 0);
    assert_eq!(first_step(&zh), "請先確認這次要審的是不是 read-only-next。");
    for text in [
        inspect(&["--demo".as_ref(), "complete".as_ref()], 0),
        inspect(
            &["--zh-tw".as_ref(), "--demo".as_ref(), "complete".as_ref()],
            0,
        ),
        inspect(&["--help".as_ref()], 0),
        inspect(&["--unknown".as_ref()], 2),
    ] {
        assert!(
            !text.contains("Next step") && !text.contains("建議先做"),
            "{text}"
        );
    }
}

#[test]
fn the_first_missing_unit_wins_over_a_separate_duration_gap_in_either_order() {
    let workshop = root("examples/consumer-sdk-v1/scenarios/workshop.json");
    let market = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let coverage = workshop.as_os_str();
    let plan = market.as_os_str();
    for args in [
        ["--coverage".as_ref(), coverage, "--plan".as_ref(), plan],
        ["--plan".as_ref(), plan, "--coverage".as_ref(), coverage],
    ] {
        let report = inspect(&args, 0);
        assert_eq!(first_step(&report), "Check the missing shot for oven@1.");
        assert!(report.contains("serve@1") && report.contains("Check duration"));
    }
    let zh = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--coverage".as_ref(),
            coverage,
            "--plan".as_ref(),
            plan,
        ],
        0,
    );
    assert_eq!(first_step(&zh), "請先看看 oven@1 這一段缺哪個鏡頭。");
    assert!(zh.contains("serve@1") && zh.contains("請確認片長"));
    assert!(!zh.contains("請補拍") && !zh.contains("學員入鏡"));
}

#[test]
fn a_late_unreadable_selection_takes_priority_without_exposing_the_path() {
    let dir = Workspace::new();
    let missing = dir.0.join("PRIVATE-unreadable");
    let coverage = root("examples/consumer-sdk-v1/scenarios/workshop.json");
    let report = inspect(
        &[
            "--share".as_ref(),
            "--coverage".as_ref(),
            coverage.as_os_str(),
            "--plan".as_ref(),
            missing.as_os_str(),
        ],
        3,
    );
    assert_eq!(first_step(&report), "Check the selected request file.");
    assert!(
        report.contains("Missing units  2/3")
            && report.contains("Check input  Independent planner request")
    );
    assert!(!report.contains("PRIVATE") && !report.contains("請補拍"));
}

#[test]
fn a_fractional_target_stays_exact_in_the_first_step() {
    let dir = Workspace::new();
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    request["brief"]["preferences"]["target_duration"] =
        serde_json::json!({"numerator":"29","denominator":"2"});
    let file = dir.write("fractional", serde_json::to_vec(&request).unwrap());
    let report = inspect(
        &["--zh-tw".as_ref(), "--plan".as_ref(), file.as_os_str()],
        0,
    );
    assert_eq!(
        first_step(&report),
        "這版長 13 秒，離 14.5 秒的目標還差 1.5 秒。"
    );
    assert!(report.contains("總長  13/1 s") && report.contains("未達目標  29/2 s"));
}

#[test]
fn two_failed_inputs_follow_report_order_without_exposing_either_name() {
    let dir = Workspace::new();
    let a = dir.0.join("PRIVATE-A");
    let b = dir.0.join("PRIVATE-B");
    let report = inspect(
        &[
            "--zh-tw".as_ref(),
            "--plan".as_ref(),
            b.as_os_str(),
            "--coverage".as_ref(),
            a.as_os_str(),
        ],
        3,
    );
    assert_eq!(
        first_step(&report),
        "請檢查「段落與素材對照」用的是哪個檔案。"
    );
    assert!(!report.contains("PRIVATE"));
    assert_eq!(report.matches("請檢查輸入").count(), 2);
}

// Compare the displayed subset with the archived fixtures in tests only.
// Neither the binary nor the output should embed the full host reports.
fn saved_proof(name: &str) -> serde_json::Value {
    let file = root("tests/oracles").join(name).join("evidence.json");
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}

fn replay(name: &str, chinese: bool, share: bool) -> String {
    let mut args = Vec::new();
    if chinese {
        args.push(OsStr::new("--zh-tw"));
    }
    if share {
        args.push(OsStr::new("--share"));
    }
    args.extend([OsStr::new("--demo"), OsStr::new(name)]);
    let text = inspect(&args, 0);
    for required in if chinese {
        [
            "歷史示範",
            "尚未取得剪輯授權",
            "無法復原剪輯",
            "本次沒有執行剪輯",
        ]
    } else {
        [
            "Historical walkthrough",
            "Authority unavailable",
            "Recovery unavailable",
            "No edit ran in this session",
        ]
    } {
        assert!(text.contains(required), "{text}");
    }
    for hidden in [
        "run_root",
        "/workspace",
        "://",
        "Review current",
        "審查有效",
        "審查仍適用",
    ] {
        assert!(!text.contains(hidden), "{text}");
    }
    text
}

#[test]
fn successful_import_has_a_separate_reopened_three_clip_record() {
    let proof = saved_proof("filmcraft-25-v1");
    assert_eq!(proof["status"], "passed");
    assert_eq!(proof["encoded"]["frames"], 45);
    assert_eq!(proof["encoded"]["fps"], "25/1");
    let mapping = &proof["source_to_native_mapping"];
    assert_eq!(mapping.as_array().unwrap().len(), 3);
    assert_eq!(mapping, &proof["readback_to_native_mapping"]);
    let stages = proof["checked_stages"].as_array().unwrap();
    assert!(stages.iter().any(|v| v == "native-reopen"));
    for chinese in [true, false] {
        let text = replay("import", chinese, false);
        let facts = if chinese {
            ["3 段", "45 格", "重新開啟", "僅含畫面"]
        } else {
            ["3 clips", "45 frames", "reopened", "picture only"]
        };
        for fact in facts {
            assert!(text.contains(fact), "{text}");
        }
        for fact in ["M1-03", "25/1", "FilmCraft 0.18.0", "Linux"] {
            assert!(text.contains(fact), "{text}");
        }
        assert!(!text.contains("M3-03") && !text.contains("m3-03-import"));
    }
}

#[test]
fn lost_reply_stops_before_the_answer_and_shows_one_safe_action() {
    let proof = saved_proof("m3-03-filmcraft-v1");
    let loss = &proof["lost_ack_reconciliation"];
    assert_eq!(loss["state_before_readback"], "outcome_unknown");
    assert_eq!(loss["host_process_exit"], "success");
    assert_eq!(proof["freshness_approval_granted"], false);
    for chinese in [true, false] {
        let before = replay("lost-reply", chinese, true);
        for fact in ["M3-03", "m3-03-import-proposal-a", "outcome_unknown"] {
            assert!(before.contains(fact), "{before}");
        }
        let step = if chinese {
            "不要重送。請用 --demo readback 查看當時讀回的結果。"
        } else {
            "Do not resend. Use --demo readback to inspect the saved observation."
        };
        assert_eq!(first_step(&before), step);
        assert!(!before.contains("applied_observed"));
        assert!(!before.contains("aa0af3eb") && !before.contains("M1-03"));
        let later = replay("readback", chinese, true);
        assert!(later.contains("applied_observed"));
        assert_eq!(before, replay("lost-reply", chinese, true));
    }
}

#[test]
fn readback_shows_one_clip_and_the_recorded_digest_without_a_new_call() {
    let proof = saved_proof("m3-03-filmcraft-v1");
    let operation = &proof["import_operation"];
    assert_eq!(operation["state"], "applied_observed");
    assert_eq!(operation["attempt_count"], 1);
    assert_eq!(proof["retry_count"], 0);
    assert_eq!(proof["undo_count"], 0);
    assert_eq!(proof["host_readback"]["duration_frames"], 25);
    assert_eq!(proof["host_readback"]["clip_count"], 1);
    assert_eq!(
        proof["lost_ack_reconciliation"]["late_response_rejected"],
        true
    );
    let recorded = &operation["events"][3];
    assert_eq!(recorded["kind"], "readback_recorded");
    let hash = recorded["evidence_sha256"].as_str().unwrap();
    for chinese in [true, false] {
        let text = replay("readback", chinese, false);
        let facts = if chinese {
            ["1 段", "25 格", "重試 0", "已拒絕晚到的回覆"]
        } else {
            ["1 clip", "25 frames", "Retries 0", "Late reply rejected"]
        };
        for fact in facts {
            assert!(text.contains(fact), "{text}");
        }
        assert!(text.contains(hash) && hash.len() == 64);
        assert!(text.contains(operation["operation_id"].as_str().unwrap()));
        assert!(text.contains("applied_observed") && !text.contains("M1-03"));
        assert!(!text.contains("[Follow-up]") && !text.contains("[待辦]"));
    }
}

#[test]
fn archived_demos_do_not_take_files_or_actions() {
    assert!(inspect(&["--help".as_ref()], 0).contains("lost-reply"));
    let dir = Workspace::new();
    let file = dir.write("PRIVATE", "not a selection");
    let before = dir.contents();
    for name in ["import", "lost-reply", "readback"] {
        for flag in ["--coverage", "--execute", "--retry", "--approve"] {
            let demo = OsStr::new("--demo");
            let path = file.as_os_str();
            let args: [&OsStr; 4] = [demo, name.as_ref(), flag.as_ref(), path];
            let text = inspect(&args, 2);
            assert!(!text.contains("PRIVATE") && !text.contains("applied_observed"));
        }
        let output = Command::new(env!("CARGO_BIN_EXE_storytelling-handoff"))
            .current_dir(&dir.0)
            .args(["--demo", name])
            .output()
            .unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        assert_eq!(output.stdout, replay(name, false, false).as_bytes());
    }
    assert_eq!(before, dir.contents());
}

#[test]
fn writer_conflict_rejects_only_the_new_request_and_keeps_the_original_unknown() {
    let input = fs::read(fixture("execution-contract-v1/cases.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_slice(&input).unwrap();
    let rows = cases["cases"].as_array().unwrap();
    for (id, status, code) in [
        ("EX13", "rejected", "execution.writer_conflict"),
        ("EX14", "unknown", "execution.unknown_outcome"),
    ] {
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        let expected = &row["expected"];
        assert_eq!(expected["outcome"], status);
        assert_eq!(expected["code"], code);
        for field in [
            "fake_mutation_calls",
            "fake_readback_calls",
            "automatic_retries",
            "undo_calls",
        ] {
            assert_eq!(expected[field], 0);
        }
    }

    let en = inspect(&["--demo".as_ref(), "owner-conflict".as_ref()], 0);
    assert!(en.contains("Practice only") && en.contains("No live ownership check"));
    assert!(en.contains("New request") && en.contains("same project"));
    assert!(en.contains("Earlier attempt") && en.contains("new approval"));
    assert_eq!(
        first_step(&en),
        "Do not resend. Ask the current owner to check the original attempt."
    );
    let zh = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--demo".as_ref(),
            "owner-conflict".as_ref(),
        ],
        0,
    );
    assert!(zh.contains("紙上演練") && zh.contains("尚未確認目前由誰負責寫入"));
    assert!(zh.contains("新請求") && zh.contains("同一專案"));
    assert!(zh.contains("第一筆匯入") && zh.contains("重新核准"));
    assert_eq!(
        first_step(&zh),
        "不要重送。請目前負責寫入的人核對第一筆匯入的紀錄。"
    );
    for text in [en, zh] {
        assert!(text.contains("EX13 · rejected · execution.writer_conflict"));
        assert!(text.contains("EX14 · unknown · execution.unknown_outcome"));
        for forbidden in [
            "applied_observed",
            "FilmCraft",
            "Historical walkthrough",
            "歷史示範",
            "--demo readback",
        ] {
            assert!(!text.contains(forbidden), "{text}");
        }
    }
}

#[test]
fn writer_conflict_practice_never_loads_a_project_or_takes_an_action() {
    let dir = Workspace::new();
    let file = dir.write("PRIVATE", "not a project");
    let before = dir.contents();
    for flag in ["--coverage", "--execute", "--retry", "--approve", "--check"] {
        let args: [&OsStr; 4] = [
            "--demo".as_ref(),
            "owner-conflict".as_ref(),
            flag.as_ref(),
            file.as_os_str(),
        ];
        let text = inspect(&args, 2);
        assert!(!text.contains("PRIVATE"));
        assert!(!text.contains("execution.writer_conflict"));
    }
    let output = Command::new(env!("CARGO_BIN_EXE_storytelling-handoff"))
        .current_dir(&dir.0)
        .args(["--demo", "owner-conflict"])
        .output()
        .unwrap();
    assert!(output.status.success() && output.stderr.is_empty());
    let clean = inspect(&["--demo".as_ref(), "owner-conflict".as_ref()], 0);
    assert_eq!(output.stdout, clean.as_bytes());
    assert_eq!(before, dir.contents());
    for help in [
        inspect(&["--help".as_ref()], 0),
        inspect(&["--zh-tw".as_ref(), "--help".as_ref()], 0),
    ] {
        assert!(help.contains("--demo owner-conflict"));
    }
}

#[test]
fn chinese_handoff_distinguishes_unselected_shots_from_authority_and_playback() {
    let language = OsStr::new("--zh-tw");
    let demo = OsStr::new("--demo");
    let shared = inspect(&[language, "--share".as_ref(), demo], 0);
    let complete = inspect(&[language, demo, "complete".as_ref()], 0);
    for report in [&shared, &complete] {
        for limit in [
            "無法執行剪輯",
            "尚未核對媒體檔",
            "尚未在剪輯軟體實測",
            "尚未取得剪輯授權",
            "沒有執行收據",
            "無法讀回結果",
            "無法復原剪輯",
            "檔案列出的專案與剪輯軟體",
        ] {
            assert!(report.contains(limit), "{report}");
        }
    }
    assert!(shared.contains("已隱藏備註。分享前請再檢查識別碼。"));
    assert!(shared.contains("還不能排鏡頭"));
    assert!(shared.contains("S03@1  缺少素材"));
    assert!(!shared.contains("No video asset was selected"));
    assert!(!shared.contains("審查仍適用"));
    assert!(complete.contains("可以開始排鏡頭 · 目前只核對了素材對照表"));
    assert!(complete.contains("審查仍適用 · 資料和上次審查相符，仍須取得剪輯授權"));
    assert!(!complete.contains("建議先做") && !complete.contains("[待辦]"));
}

#[test]
fn chinese_handoff_preserves_exported_frame_windows_and_rejects_raw_drafts() {
    for (rate, span) in [("ntsc", "[0/1, 1001/200) s"), ("30", "[5/2, 9/2) s")] {
        let stem = format!("n10-06a-draft/frames-{rate}-unresolved");
        let exported = fixture(&format!("{stem}.expected-v1.json"));
        let draft = fixture(&format!("{stem}.draft.json"));
        let check = |file: &Path, status| {
            inspect(
                &[
                    "--zh-tw".as_ref(),
                    "--share".as_ref(),
                    "--coverage".as_ref(),
                    file.as_os_str(),
                ],
                status,
            )
        };
        let report = check(&exported, 0);
        assert!(
            report.contains("S02@1") && report.contains(span),
            "{report}"
        );
        assert!(report.contains("S03@1  缺少素材"));
        assert_eq!(first_step(&report), "請先看看 S03@1 這一段缺哪個鏡頭。");
        assert!(!report.contains("No video asset was selected"));
        let rejected = check(&draft, 1);
        assert!(rejected.contains("video_coverage.invalid_shape  $.schema_version"));
        assert!(first_step(&rejected).contains("V1 素材對照檔"));
        assert!(first_step(&rejected).contains("--emit-v1"));
        assert!(!rejected.contains(&stem) && !rejected.contains(span));
        assert!(!rejected.contains("還不能排鏡頭") && !rejected.contains("可以開始排鏡頭"));
    }
}

#[test]
fn a_missing_version_cannot_identify_the_file_as_an_authoring_draft() {
    let files = Workspace::new();
    let selection = files.write("PRIVATE.json", "{}");
    let en = inspect(&["--coverage".as_ref(), selection.as_os_str()], 1);
    assert_eq!(
        first_step(&en),
        "Choose a V1 coverage file. For an N10-06A draft, export it with --emit-v1 first."
    );
    assert!(en.contains("video_coverage.invalid_shape  $.schema_version"));
    assert!(!en.contains("PRIVATE") && !en.contains("Planning ready"));
    let script = inspect(&["--narrative".as_ref(), selection.as_os_str()], 1);
    assert!(!script.contains("--emit-v1") && !script.contains("PRIVATE"));
}

#[test]
fn a_replayed_source_window_keeps_the_missing_shot_first() {
    let file = root("examples/consumer-sdk-v1/scenarios/replay.json");
    let before = fs::read(&file).unwrap();
    let local = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
    assert_eq!(first_step(&local), "Check the missing shot for oven@1.");
    assert!(local.contains("Missing units  1/3"));
    assert!(local.contains("出爐畫面被遮住了"));
    assert!(local.contains("video_coverage.unresolved_required  $.mappings[1]"));
    assert!(local.contains("ending@1 uses the same source range as mix@2"));
    let shared = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--coverage".as_ref(),
            file.as_os_str(),
        ],
        0,
    );
    assert_eq!(first_step(&shared), "請先看看 oven@1 這一段缺哪個鏡頭。");
    assert!(shared.contains("還缺畫面的段落  1/3"));
    assert!(!shared.contains("出爐畫面被遮住了"));
    assert_eq!(shared.matches("hands-camera@1  [5/2, 9/2) s").count(), 2);
    assert!(shared.contains("ending@1 和 mix@2 選到同一段素材"));
    assert!(shared.contains("如果是刻意重播，可以保留。"));
    assert_eq!(fs::read(file).unwrap(), before);
}

#[test]
fn repeated_windows_point_to_the_first_unit_without_blocking_planning() {
    let dir = Workspace::new();
    let sample = root("examples/consumer-sdk-v1/scenarios/replay.json");
    let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(sample).unwrap()).unwrap();
    doc["mappings"][1] = doc["mappings"][0].clone();
    doc["mappings"][1]["unit_ref"] = doc["selected_unit_refs"][1].clone();
    let file = dir.write("triple", serde_json::to_vec(&doc).unwrap());
    let report = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
    assert!(report.contains("Planning ready"));
    let repeats = report.matches("uses the same source range as mix@2");
    assert_eq!(repeats.count(), 2);
    assert!(report.contains("oven@1 uses the same source range as mix@2"));
    assert!(report.contains("ending@1 uses the same source range as mix@2"));
    assert!(!report.contains("Next step") && !report.contains("[Follow-up]"));
    assert!(!report.contains("video_coverage."));
}

#[test]
fn matching_requires_the_same_asset_and_both_exact_endpoints() {
    let dir = Workspace::new();
    let source = fixture("narrative-video-coverage-v1/valid-complete.json");
    let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
    let check = |input: &serde_json::Value, expected: usize| {
        let file = dir.write("sequence", serde_json::to_vec(input).unwrap());
        let report = inspect(&["--coverage".as_ref(), file.as_os_str()], 0);
        assert!(report.contains("Planning ready"), "{report}");
        let repeats = report.matches("uses the same source range");
        assert_eq!(repeats.count(), expected);
    };
    check(&doc, 0); // Adjacent windows.
    doc["mappings"][1]["source_range"]["start"] =
        doc["mappings"][0]["source_range"]["start"].clone();
    check(&doc, 0); // Shared start, different end.
    doc["mappings"][1]["source_range"]["end"] = doc["mappings"][0]["source_range"]["end"].clone();
    check(&doc, 1);
    // This start and 5/2 round to the same binary64 value.
    let close = serde_json::json!({
        "numerator": "12500000000000000001",
        "denominator": "5000000000000000000"
    });
    doc["mappings"][1]["source_range"]["start"] = close;
    check(&doc, 0);
    doc["mappings"][1]["source_range"] = doc["mappings"][0]["source_range"].clone();
    let mut other = doc["asset_catalog"]["assets"][0].clone();
    other["asset_id"] = "CLIP-02".into();
    let assets = doc["asset_catalog"]["assets"].as_array_mut().unwrap();
    assets.push(other);
    doc["mappings"][1]["asset_ref"]["asset_id"] = "CLIP-02".into();
    check(&doc, 0);
    doc["mappings"][1]["asset_ref"]["asset_id"] = "CLIP-01".into();
    doc["mappings"][1]["asset_ref"]["revision"] = 2.into();
    let file = dir.write("stale", serde_json::to_vec(&doc).unwrap());
    let report = inspect(&["--coverage".as_ref(), file.as_os_str()], 1);
    assert!(report.contains("video_coverage.stale_asset_revision"));
    assert!(!report.contains("same source range") && !report.contains("Planning ready"));
}

#[test]
fn the_target_gap_is_exact_and_does_not_force_an_edit() {
    let dir = Workspace::new();
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    let cases = [
        ("15", "1", "這版長 13 秒，離 15 秒的目標還差 2 秒。"),
        ("7", "1", "這版長 8 秒，比 7 秒的目標多了 1 秒。"),
        ("40", "3", "這版長 13 秒，離 40/3 秒的目標還差 1/3 秒。"),
        (
            "7999",
            "1000",
            "這版長 8 秒，比 7.999 秒的目標多了 0.001 秒。",
        ),
        (
            "1300000000000000001",
            "100000000000000000",
            "這版長 13 秒，離 1300000000000000001/100000000000000000 秒的目標還差 1/100000000000000000 秒。",
        ),
    ];
    for (num, den, expected) in cases {
        request["brief"]["preferences"]["target_duration"] =
            serde_json::json!({"numerator":num,"denominator":den});
        let file = dir.write("target", serde_json::to_vec(&request).unwrap());
        let report = inspect(
            &[
                "--zh-tw".as_ref(),
                "--share".as_ref(),
                "--plan".as_ref(),
                file.as_os_str(),
            ],
            0,
        );
        assert_eq!(first_step(&report), expected);
        assert!(report.contains(&format!("{num}/{den} s")));
        assert!(report.contains("hands  [2/1, 10/1) s"));
        assert!(!report.contains("補拍") && !report.contains("刪掉"));
    }
}

#[test]
fn a_fractional_cut_keeps_its_ranges_and_yields_to_missing_footage() {
    let dir = Workspace::new();
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    request["brief"]["preferences"]["target_duration"] =
        serde_json::json!({"numerator":"35","denominator":"4"});
    request["candidates"][0]["source_range"]["end"] =
        serde_json::json!({"numerator":"21","denominator":"2"});
    request["max_shots"] = 1.into();
    let file = dir.write("single", serde_json::to_vec(&request).unwrap());
    let report = inspect(&["--plan".as_ref(), file.as_os_str()], 0);
    assert_eq!(
        first_step(&report),
        "The 8.5 s cut is 0.25 s short of the 8.75 s target."
    );
    assert!(report.contains("hands  [2/1, 21/2) s"));
    assert!(report.contains("Total  17/2 s") && report.contains("Below target  35/4 s"));
    let coverage = root("examples/consumer-sdk-v1/scenarios/workshop.json");
    let both = inspect(
        &[
            "--zh-tw".as_ref(),
            "--plan".as_ref(),
            file.as_os_str(),
            "--coverage".as_ref(),
            coverage.as_os_str(),
        ],
        0,
    );
    assert_eq!(first_step(&both), "請先看看 oven@1 這一段缺哪個鏡頭。");
    assert!(both.contains("請確認片長  未達目標  35/4 s · 還差 0.25 秒"));
}

#[test]
fn meeting_or_omitting_a_target_needs_no_duration_check() {
    let dir = Workspace::new();
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    request["brief"]["preferences"]["target_duration"]["numerator"] = "13".into();
    let file = dir.write("met", serde_json::to_vec(&request).unwrap());
    let met = inspect(&["--plan".as_ref(), file.as_os_str()], 0);
    assert!(met.contains("Target met  13/1 s"));
    let prefs = request["brief"]["preferences"].as_object_mut().unwrap();
    prefs.remove("target_duration");
    let file = dir.write("absent", serde_json::to_vec(&request).unwrap());
    let absent = inspect(&["--plan".as_ref(), file.as_os_str()], 0);
    assert!(!absent.contains("Target met"));
    for report in [&met, &absent] {
        assert!(report.contains("Total  13/1 s"));
        assert!(!report.contains("Next step") && !report.contains("Check duration"));
    }
}

#[test]
fn a_long_cut_scales_the_remainder_without_overflow() {
    let dir = Workspace::new();
    let input = root("examples/consumer-sdk-v1/scenarios/market-recap.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    let maximum = serde_json::json!({"numerator":"3689348814741910323","denominator":"200"});
    request["brief"]["preferences"]["target_duration"] =
        serde_json::json!({"numerator":"1","denominator":"1000"});
    request["max_duration"] = maximum.clone();
    request["candidates"][0]["duration"] = maximum.clone();
    request["candidates"][0]["source_range"]["start"]["numerator"] = "0".into();
    request["candidates"][0]["source_range"]["end"] = maximum;
    let file = dir.write("long", serde_json::to_vec(&request).unwrap());
    let report = inspect(&["--plan".as_ref(), file.as_os_str()], 0);
    assert_eq!(
        first_step(&report),
        "The 18446744073709551.615 s cut is 18446744073709551.614 s over the 0.001 s target."
    );
    assert!(report.contains("Total  3689348814741910323/200 s"));
}

fn impact_report(ledger: &Path, change: &str) -> String {
    inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--impact".as_ref(),
            ledger.as_os_str(),
            change.as_ref(),
        ],
        0,
    )
}

#[test]
fn source_labels_explain_who_said_what_without_quoting_the_script() {
    let file = fixture("narrative-v1/n03-author-reviewed-v1.json");
    let report = inspect(
        &[
            "--zh-tw".as_ref(),
            "--share".as_ref(),
            "--narrative".as_ref(),
            file.as_os_str(),
        ],
        0,
    );
    for fact in [
        "S02@1 (supplied_observation) · 提供者的描述",
        "I01@1 (author_interpretation) · 作者的解讀",
        "C01@1 (creative_proposal) · 創作構想",
        "來源標記只說明內容從哪裡來，事實還要另外查證。",
    ] {
        assert!(report.contains(fact), "{report}");
    }
    assert!(!report.contains("阿梅") && !report.contains("紅傘"));
    assert!(!report.contains("[待辦]"));
}

#[test]
fn a_past_correction_does_not_take_credit_for_a_later_recheck() {
    let ledger = fixture("narrative-v1/n04-revision-history-v1.json");
    let shared = impact_report(&ledger, "shared-observation-change");
    assert!(shared.contains("S02@1 → S02@2"));
    assert!(shared.contains("當時有 3 個版本引用這筆來源"));
    assert!(shared.contains("oral@2  current · 引用的來源都已是最新版"));
    assert!(shared.contains("illustration-wide@3  current · 引用的來源都已是最新版"));
    assert!(shared.contains("illustration-close@3  needs_review · 有來源已更新，請再核對"));
    assert!(shared.contains("這次查的是 S02，目前要核對的是另一筆來源 C01。"));
    for report in [&shared, &impact_report(&ledger, "b-only-detail-change")] {
        assert_eq!(
            first_step(report),
            "請對照 C01@2，確認 illustration-close@3 引用的 C01@1 是否要更新。"
        );
        assert!(report.contains("請再核對來源  C01@1 → C01@2"));
        assert!(report.contains("當時的決定  illustration-close@2"));
        assert!(report.contains("creative_proposal C01@1  accepted · 作者當時採用了這個構想"));
        assert!(!report.contains("紅傘") && !report.contains("阿梅"));
    }
    assert!(shared.contains("declined · 作者當時沒採用這個構想"));
    let detail = impact_report(&ledger, "b-only-detail-change");
    assert!(detail.contains("當時有 1 個版本引用這筆來源"));
    assert!(!detail.contains("另一筆來源") && !detail.contains("illustration-wide"));
    let en = inspect(
        &[
            "--impact".as_ref(),
            ledger.as_os_str(),
            "shared-observation-change".as_ref(),
        ],
        0,
    );
    assert!(en.contains("Recheck source  C01@1 → C01@2"));
    assert!(en.contains("The pending check concerns a different source from S02."));
    assert_eq!(first_step(&en), "Recheck C01@1 in illustration-close@3.");
}

#[test]
fn a_finished_review_and_a_later_revision_of_the_same_source_stay_distinct() {
    let path = fixture("narrative-v1/n04-revision-history-v1.json");
    let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let dir = Workspace::new();
    let events = doc["events"].as_array_mut().unwrap();
    events.pop().unwrap();
    events[2]["decision"] = "edited".into();
    let done = dir.write("done", serde_json::to_vec(&doc).unwrap());
    let current = impact_report(&done, "shared-observation-change");
    assert!(current.contains("edited · 作者當時修改了這個構想"));
    assert_eq!(current.matches("引用的來源都已是最新版").count(), 3);
    assert!(!current.contains("[待辦]") && !current.contains("請再核對來源"));
    doc["events"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "kind":"source_revision", "id":"another-correction",
            "unit_id":"S02", "expected_revision":2, "text":"PRIVATE-TEST"
        }));
    let next = dir.write("later", serde_json::to_vec(&doc).unwrap());
    let later = impact_report(&next, "shared-observation-change");
    assert!(later.contains("S02@1 → S02@2"));
    assert_eq!(later.matches("請再核對來源  S02@2 → S02@3").count(), 3);
    assert!(later.contains("這筆來源後來又改過。"));
    assert!(!later.contains("另一筆來源") && !later.contains("PRIVATE-TEST"));
    let direct = impact_report(&next, "another-correction");
    assert!(!direct.contains("後來又改過") && !direct.contains("另一筆來源"));
    assert_eq!(direct.matches("請再核對來源  S02@2 → S02@3").count(), 3);
}

#[test]
fn a_source_with_no_remaining_uses_creates_no_review_task() {
    let path = fixture("narrative-v1/n04-revision-history-v1.json");
    let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    // Remove C01 from the wide shot, then revise it before the close-up uses it.
    let events = doc["events"].as_array_mut().unwrap();
    let edit = events.pop().unwrap();
    events.truncate(2);
    events.push(edit);
    let dir = Workspace::new();
    let unused = dir.write("unused", serde_json::to_vec(&doc).unwrap());
    let report = impact_report(&unused, "b-only-detail-change");
    assert!(report.contains("C01@1 → C01@2"));
    assert!(report.contains("沒有直接受影響的版本"));
    assert!(!report.contains("[待辦]") && !report.contains("請再核對來源"));
    assert!(!report.contains("illustration-"));
}

#[test]
fn chinese_file_guidance_points_to_the_exact_review_argument() {
    let dir = Workspace::new();
    let p = dir.write("proposal", PROPOSAL);
    let s = dir.write("snapshot", SNAPSHOT);
    let c = dir.write("context", CONTEXT);
    let b = dir.write("bundle", BUNDLE);
    let missing = dir.0.join("PRIVATE-TEST-交接");
    let review = [p.as_os_str(), s.as_os_str(), c.as_os_str()];
    let roles = [
        ("proposal", "提案原檔"),
        ("snapshot", "專案快照"),
        ("context", "審查設定檔"),
    ];
    for flag in ["--review", "--against", "--check"] {
        let mut prefix: Vec<&OsStr> = vec!["--zh-tw".as_ref(), "--share".as_ref()];
        if flag == "--against" {
            prefix.push("--review".as_ref());
            prefix.extend(review);
        }
        prefix.push(flag.as_ref());
        let mut paths = review.to_vec();
        let mut fields = roles.to_vec();
        if flag == "--check" {
            paths.insert(0, b.as_os_str());
            fields.insert(0, ("bundle", "審查包"));
        }
        for (index, (role, label)) in fields.iter().enumerate() {
            let mut args = prefix.clone();
            args.extend_from_slice(&paths);
            args[prefix.len() + index] = missing.as_os_str();
            let text = inspect(&args, 3);
            let slot = index + 1;
            assert_eq!(
                first_step(&text),
                format!("請檢查 {flag} 後面的第 {slot} 個檔案，這裡要放{label}。")
            );
            assert!(text.contains(&format!("無法讀取所選的檔案  {flag} {role}")));
            for hidden in [
                "PRIVATE-TEST",
                "原定審查版本",
                "原審查包的識別碼",
                "審查仍適用",
                "審查已過期",
            ] {
                assert!(!text.contains(hidden), "{text}");
            }
        }
    }
}

#[test]
fn chinese_help_places_the_saved_bundle_before_the_other_three_files() {
    let text = inspect(&["--zh-tw".as_ref(), "--help".as_ref()], 0);
    assert!(text.contains("--review 和 --against 後面依序放提案原檔、專案快照和審查設定檔。"));
    assert!(text.contains("--check 先放審查包，再依序放這三個檔案。"));
    assert!(text.contains("--check BUNDLE PROPOSAL SNAPSHOT CONTEXT"));
}

#[test]
fn explain_conflicts_in_zh_tw_without_discarding_selections_or_the_coverage_gap() {
    let dir = Workspace::new();
    let gap = fixture("narrative-video-coverage-v1/valid-unresolved.json");
    let input = fixture("planner-v1/conflicting.json");
    let mut request: serde_json::Value = serde_json::from_slice(&fs::read(input).unwrap()).unwrap();
    request["brief"]["intent"] = "PRIVATE briefing to the producer".into();
    let check = |request: &serde_json::Value, step: &str, expected: &[&str]| {
        let path = dir.write(
            "PRIVATE-selected.json",
            serde_json::to_vec(request).unwrap(),
        );
        let before = dir.contents();
        for share in [false, true] {
            let mut args: Vec<&OsStr> = vec!["--zh-tw".as_ref()];
            if share {
                args.push("--share".as_ref());
            }
            args.extend([
                OsStr::new("--coverage"),
                gap.as_os_str(),
                OsStr::new("--plan"),
                path.as_os_str(),
            ]);
            let text = inspect(&args, 1);
            assert_eq!(first_step(&text), step, "{text}");
            assert!(text.contains("planner.brief_conflict  $.brief"));
            assert!(text.contains("還不能排鏡頭"));
            assert!(!text.contains("PRIVATE") && !text.contains("建議的鏡頭順序"));
            let mut rest = text.as_str();
            for &fact in expected {
                rest = rest
                    .split_once(fact)
                    .unwrap_or_else(|| panic!("{fact}: {text}"))
                    .1;
            }
        }
        assert_eq!(dir.contents(), before);
    };
    let overlap = "required-excluded  opening  $.brief.manual_selected_asset_ids[1]";
    let order = "order-cycle  detail, opening  $.brief.hard_constraints[1].asset_ids[1]";
    let unknown = "unknown-asset  tower  $.brief.hard_constraints[2].asset_ids[0]";
    let choose = "請先確認 opening 要保留還是排除。";
    check(
        &request,
        choose,
        &[overlap, "這段素材同時出現在必選和排除清單裡。"],
    );
    let rules = request["brief"]["hard_constraints"].as_array_mut().unwrap();
    rules.push(serde_json::json!({"type":"asset-order","asset_ids":["opening","detail"]}));
    rules.push(serde_json::json!({"type":"must-exclude","asset_ids":["tower"]}));
    check(
        &request,
        "素材清單裡找不到 tower，請先核對編號。",
        &[
            unknown,
            "請對照素材清單，確認編號是否正確。",
            overlap,
            "這段素材同時出現在必選和排除清單裡。",
            order,
            "照這個順序排，最後又得繞回第一個鏡頭。",
        ],
    );
    request["brief"]["hard_constraints"] =
        serde_json::json!([{"type":"asset-order","asset_ids":["opening","detail"]}]);
    check(
        &request,
        "請先確認 detail 和 opening 哪個鏡頭要排在前面。",
        &[
            "order-cycle  detail, opening  $.brief.hard_constraints[0].asset_ids[1]",
            "照這個順序排，最後又得繞回第一個鏡頭。",
        ],
    );
    request["brief"]["assets"] = serde_json::json!([
        {"id":"opening"}, {"id":"detail"}, {"id":"exit"}
    ]);
    request["brief"]["hard_constraints"] =
        serde_json::json!([{"type":"asset-order","asset_ids":["opening","exit","detail"]}]);
    check(
        &request,
        "請從 detail 開始，逐一核對這 3 個鏡頭的先後順序。",
        &[
            "order-cycle  detail, opening, exit  $.brief.hard_constraints[0].asset_ids[2]",
            "照這個順序排，最後又得繞回第一個鏡頭。",
        ],
    );
    let mut changed = request.clone();
    changed["brief"]["manual_selected_asset_ids"] = serde_json::json!(["opening", "detail"]);
    changed["brief"]["hard_constraints"] = serde_json::json!([]);
    let valid = dir.write(
        "PRIVATE-resolved.json",
        serde_json::to_vec(&changed).unwrap(),
    );
    let clean = inspect(
        &["--zh-tw".as_ref(), "--plan".as_ref(), valid.as_os_str()],
        0,
    );
    assert!(clean.contains("建議的鏡頭順序"));
    assert!(!clean.contains("planner.brief_conflict") && !clean.contains("建議先做"));
}
