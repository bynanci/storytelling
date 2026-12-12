// SPDX-License-Identifier: MIT

use serde_json::{Value, json};
use storytelling_core::narrative::{
    NarrativeDocumentV1, NarrativeOriginV1, NarrativeProjectedVariantV1,
};
use storytelling_engine::{
    MAX_INPUT_BYTES, NarrativeAuthorDecisionV1, render_narrative, track_narrative_revisions,
};

const VALID: &[u8] = include_bytes!("../../../tests/fixtures/narrative-v1/valid-v1.json");
const N03: &[u8] = include_bytes!("../../../tests/fixtures/narrative-v1/n03-authoring-v1.json");
const N04: &[u8] =
    include_bytes!("../../../tests/fixtures/narrative-v1/n04-revision-history-v1.json");

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/narrative-v1")
            .join(name),
    )
    .unwrap()
}

#[test]
fn accepted_fixtures_project_variants_and_keep_source_provenance() {
    for (bytes, expected_id) in [(VALID, "door-repair"), (N03, "door-repair")] {
        let projection = render_narrative(bytes).unwrap();
        assert_eq!(projection.document_id, expected_id);
        assert!(projection.variants.len() >= 2);
        match &projection.variants[0] {
            NarrativeProjectedVariantV1::SpokenOutline { beats, .. } => {
                assert!(!beats.is_empty());
                assert_eq!(beats[0].source.unit_id, "S01");
                assert_eq!(beats[0].source.revision, 1);
                assert_eq!(beats[0].source.origin.as_str(), "supplied_observation");
            }
            _ => panic!("first declared variant must remain the oral outline"),
        }
        match &projection.variants[1] {
            NarrativeProjectedVariantV1::SingleIllustration { sources, .. } => {
                assert!(sources.iter().any(|source| source.unit_id == "C01"));
                assert!(sources.iter().all(|source| source.revision == 1));
            }
            _ => panic!("second declared variant must remain the illustration"),
        }
    }
}

#[test]
fn paired_contract_fixtures_return_their_declared_diagnostics() {
    let cases = [
        ("invalid-order-cycle.json", "narrative.order_conflict"),
        (
            "invalid-multiple-order-cycles.json",
            "narrative.order_conflict",
        ),
        (
            "invalid-dangling-reference.json",
            "narrative.dangling_reference",
        ),
        ("invalid-stale-revision.json", "narrative.stale_revision"),
        ("invalid-unknown-field.json", "narrative.unknown_field"),
        (
            "invalid-unknown-version.json",
            "narrative.unsupported_version",
        ),
        ("invalid-duplicate-field.json", "narrative.duplicate_field"),
    ];
    for (name, expected_code) in cases {
        let result = render_narrative(&fixture(name));
        assert_eq!(result.unwrap_err().code, expected_code, "{name}");
    }

    let cycle = render_narrative(&fixture("invalid-multiple-order-cycles.json")).unwrap_err();
    assert_eq!(cycle.relation_ids, ["R03", "R04", "R05"]);
}

#[test]
fn provenance_reference_relation_scope_and_explicit_order_rules_reject() {
    fn changed(change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut document: Value = serde_json::from_slice(VALID).unwrap();
        change(&mut document);
        serde_json::to_vec(&document).unwrap()
    }

    let cases: Vec<(Vec<u8>, &str)> = vec![
        (
            changed(|document| {
                document["units"][0]["based_on"] = json!([{"unit_id":"S02","revision":1}]);
            }),
            "narrative.observation_has_basis",
        ),
        (
            changed(|document| document["units"][4]["based_on"] = json!([])),
            "narrative.missing_basis",
        ),
        (
            changed(|document| {
                document["units"][0]["origin"] = json!("author_interpretation");
                document["units"][0]["based_on"] = json!([{"unit_id":"I01","revision":1}]);
                document["units"][4]["based_on"][0]["unit_id"] = json!("S01");
            }),
            "narrative.derivation_cycle",
        ),
        (
            changed(|document| {
                document["variants"][0]["beats"]
                    .as_array_mut()
                    .unwrap()
                    .swap(0, 1);
            }),
            "narrative.order_violation",
        ),
        (
            changed(|document| {
                document["relations"][2]["variant_id"] = json!("illustration-wide");
            }),
            "narrative.invalid_relation_scope",
        ),
        (
            changed(|document| {
                document["variants"][0]["beats"][1]["unit_ref"]["unit_id"] = json!("S01");
            }),
            "narrative.duplicate_reference",
        ),
    ];
    for (bytes, expected_code) in cases {
        assert_eq!(render_narrative(&bytes).unwrap_err().code, expected_code);
    }
}

#[test]
fn diagnostic_precedence_checks_all_ids_and_references_before_basis_and_scope() {
    fn changed(change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut document: Value = serde_json::from_slice(VALID).unwrap();
        change(&mut document);
        serde_json::to_vec(&document).unwrap()
    }

    let bad_reference_before_missing_basis = changed(|document| {
        document["units"][4]["based_on"] = json!([]);
        document["variants"][0]["beats"][0]["unit_ref"]["unit_id"] = json!("MISSING");
    });
    assert_eq!(
        render_narrative(&bad_reference_before_missing_basis)
            .unwrap_err()
            .code,
        "narrative.dangling_reference"
    );

    let later_duplicate_relation_id_before_earlier_dangling_reference = changed(|document| {
        document["relations"][0]["from"]["unit_id"] = json!("MISSING");
        document["relations"][1]["id"] = json!("R01");
    });
    assert_eq!(
        render_narrative(&later_duplicate_relation_id_before_earlier_dangling_reference)
            .unwrap_err()
            .code,
        "narrative.duplicate_id"
    );
}

#[test]
fn raw_byte_and_container_depth_boundaries_are_inclusive() {
    let mut exact_bytes = VALID.to_vec();
    exact_bytes.extend(std::iter::repeat_n(
        b' ',
        MAX_INPUT_BYTES - exact_bytes.len(),
    ));
    assert_eq!(exact_bytes.len(), MAX_INPUT_BYTES);
    assert!(render_narrative(&exact_bytes).is_ok());
    exact_bytes.push(b' ');
    assert_eq!(
        render_narrative(&exact_bytes).unwrap_err().code,
        "input.too_large"
    );

    // The root object has depth one. Thirty-one nested arrays make 32 containers.
    let at_limit = format!(
        "{{\"schema_version\":1,\"extra\":{}0{}}}",
        "[".repeat(31),
        "]".repeat(31)
    );
    assert_eq!(
        render_narrative(at_limit.as_bytes()).unwrap_err().code,
        "narrative.unknown_field"
    );
    let over_limit = format!(
        "{{\"schema_version\":1,\"extra\":{}0{}}}",
        "[".repeat(32),
        "]".repeat(32)
    );
    assert_eq!(
        render_narrative(over_limit.as_bytes()).unwrap_err().code,
        "narrative.depth_exceeded"
    );
}

#[test]
fn revision_ledger_reports_exact_impacts_and_preserves_snapshots_and_choices() {
    let report = track_narrative_revisions(N04).unwrap();
    assert_eq!(report.document_id, "door-repair");

    let shared = report
        .events
        .iter()
        .find(|event| event.id == "shared-observation-change")
        .unwrap();
    assert_eq!(shared.from_revision, Some(1));
    assert_eq!(shared.to_revision, Some(2));
    assert_eq!(
        shared.affected_variants,
        ["oral", "illustration-wide", "illustration-close"]
    );

    let local = report
        .events
        .iter()
        .find(|event| event.id == "b-only-detail-change")
        .unwrap();
    assert_eq!(local.unit_id.as_deref(), Some("C01"));
    assert_eq!(local.from_revision, Some(1));
    assert_eq!(local.to_revision, Some(2));
    assert_eq!(local.affected_variants, ["illustration-close"]);

    let prior_shared = report
        .source_history
        .iter()
        .find(|source| source.unit_id == "S02" && source.revision == 1)
        .unwrap();
    let revised_shared = report
        .source_history
        .iter()
        .find(|source| source.unit_id == "S02" && source.revision == 2)
        .unwrap();
    assert!(prior_shared.text.contains("阿梅扶住門"));
    assert!(revised_shared.text.contains("阿安扶住門"));

    let choices = &report.author_decisions;
    assert_eq!(choices.len(), 2);
    assert_eq!(choices[0].decision, NarrativeAuthorDecisionV1::Declined);
    assert_eq!(choices[0].variant_id, "illustration-wide");
    assert_eq!(choices[1].decision, NarrativeAuthorDecisionV1::Accepted);
    assert_eq!(choices[1].variant_id, "illustration-close");
    assert_eq!(choices[1].proposal_ref.unit_id, "C01");
    assert_eq!(choices[1].proposal_ref.revision, 1);
    assert_eq!(report.suggestions.len(), 1);
    assert_eq!(report.suggestions[0].variant_id, "illustration-close");

    let oral = report
        .current_variants
        .iter()
        .find(|variant| variant.variant_id == "oral")
        .unwrap();
    let wide = report
        .current_variants
        .iter()
        .find(|variant| variant.variant_id == "illustration-wide")
        .unwrap();
    let close = report
        .current_variants
        .iter()
        .find(|variant| variant.variant_id == "illustration-close")
        .unwrap();
    assert_eq!(oral.status, "current");
    assert_eq!(wide.status, "current");
    assert_eq!(close.status, "needs_review");
    assert!(!oral.content.contains("紅傘") && !oral.content.contains("C01"));
    assert!(!wide.content.contains("紅傘") && !wide.content.contains("C01"));
    assert!(close.content.contains("紅傘") && close.content.contains("C01"));
    assert!(report.variant_history.iter().any(|variant| {
        variant.variant_id == "illustration-wide"
            && variant.revision == 1
            && variant
                .source_refs
                .iter()
                .any(|reference| reference.unit_id == "C01")
    }));

    let prior_proposal = report
        .source_history
        .iter()
        .find(|source| source.unit_id == "C01" && source.revision == 1)
        .unwrap();
    let revised_proposal = report
        .source_history
        .iter()
        .find(|source| source.unit_id == "C01" && source.revision == 2)
        .unwrap();
    assert_eq!(prior_proposal.origin, NarrativeOriginV1::CreativeProposal);
    assert_eq!(revised_proposal.origin, NarrativeOriginV1::CreativeProposal);
    assert!(prior_proposal.text.contains("紅傘"));
    assert!(revised_proposal.text.contains("左後方"));
}

#[test]
fn assistant_suggestion_cannot_self_record_author_confirmation() {
    let mut ledger: Value = serde_json::from_slice(N04).unwrap();
    ledger["events"][0]["decision"] = json!("accepted");
    let bytes = serde_json::to_vec(&ledger).unwrap();
    let error = track_narrative_revisions(&bytes).unwrap_err();
    assert_eq!(error.code, "revision.untrusted_decision");
    assert_eq!(error.path, "$.events[0].decision");
}

#[test]
fn revision_ledger_requires_current_revisions_and_review_before_next_source_change() {
    let mut stale: Value = serde_json::from_slice(N04).unwrap();
    stale["events"][3]["expected_revision"] = json!(8);
    assert_eq!(
        track_narrative_revisions(&serde_json::to_vec(&stale).unwrap())
            .unwrap_err()
            .code,
        "narrative.stale_revision"
    );

    let mut skipped_review: Value = serde_json::from_slice(N04).unwrap();
    skipped_review["events"] = json!([
        skipped_review["events"][3].clone(),
        skipped_review["events"][7].clone()
    ]);
    assert_eq!(
        track_narrative_revisions(&serde_json::to_vec(&skipped_review).unwrap())
            .unwrap_err()
            .code,
        "revision.pending_review"
    );
}

#[test]
fn ledger_checks_raw_keys_then_version_then_suggestion_before_typed_shape() {
    let cases: &[(&[u8], &str, &str)] = &[
        (
            br#"{"schema_version":2,"events":[{"kind":"assistant_suggestion","decision":0,"decisi\u006fn":1}]}"#,
            "narrative.duplicate_field",
            "$",
        ),
        (
            br#"{"schema_version":2,"events":[{"kind":"assistant_suggestion","decision":0}]}"#,
            "narrative.unsupported_version",
            "$.schema_version",
        ),
        (
            br#"{"schema_version":1.0,"events":[{"kind":"assistant_suggestion","decision":0}]}"#,
            "narrative.invalid_shape",
            "$.schema_version",
        ),
        (
            br#"{"schema_version":1,"events":[{},{"kind":"assistant_suggestion","accepted_by_\u0061uthor":false}]}"#,
            "revision.untrusted_decision",
            "$.events[1].decision",
        ),
        // Typed validation must follow the caller's field order.
        (
            br#"{"schema_version":1,"events":2,"bad":1}"#,
            "narrative.invalid_shape",
            "$",
        ),
        (
            br#"{"schema_version":1,"bad":1,"events":2}"#,
            "narrative.unknown_field",
            "$",
        ),
    ];
    for (bytes, code, path) in cases {
        let err = track_narrative_revisions(bytes).unwrap_err();
        assert_eq!((err.code.as_str(), err.path.as_str()), (*code, *path));
    }
}

#[test]
fn ledger_base_keeps_nested_diagnostics_and_normalized_size_limit() {
    let mut ledger: Value = serde_json::from_slice(N04).unwrap();
    for fixture_name in [
        "invalid-unknown-version.json",
        "invalid-stale-revision.json",
        "invalid-multiple-order-cycles.json",
    ] {
        let bytes = fixture(fixture_name);
        let mut expected = render_narrative(&bytes).unwrap_err();
        expected.path.insert_str(1, ".base_document");
        ledger["base_document"] = serde_json::from_slice(&bytes).unwrap();
        let err = track_narrative_revisions(&serde_json::to_vec(&ledger).unwrap()).unwrap_err();
        assert_eq!(err, expected, "{fixture_name}");
    }

    // Serde also decodes positional struct fields. Expanding them to named
    // fields can exceed the nested limit even below the raw ledger limit.
    ledger["base_document"]["schema_version"] = json!(2);
    let positional = json!(["u", 1, "supplied_observation", "x".repeat(2900), []]);
    ledger["base_document"]["units"] = Value::Array(vec![positional; 340]);
    ledger["base_document"]["purpose"] = json!("");
    let base: NarrativeDocumentV1 =
        serde_json::from_value(ledger["base_document"].clone()).unwrap();
    let padding = MAX_INPUT_BYTES - serde_json::to_vec(&base).unwrap().len();
    for (len, code, path) in [
        (
            padding,
            "narrative.unsupported_version",
            "$.base_document.schema_version",
        ),
        (padding + 1, "input.too_large", "$.base_document"),
    ] {
        ledger["base_document"]["purpose"] = json!("x".repeat(len));
        let bytes = serde_json::to_vec(&ledger).unwrap();
        assert!(bytes.len() < MAX_INPUT_BYTES);
        let err = track_narrative_revisions(&bytes).unwrap_err();
        assert_eq!((err.code.as_str(), err.path.as_str()), (code, path));
    }
}

#[test]
fn repeated_source_change_marks_only_active_direct_refs_in_variant_order() {
    let mut ledger: Value = serde_json::from_slice(N04).unwrap();
    // Repeat the shared edit after all three reviews, with declaration order
    // different from ID order and from the previous review event order.
    ledger["base_document"]["variants"]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    ledger["events"][7] = json!({
        "kind": "source_revision", "id": "shared-again",
        "unit_id": "S02", "expected_revision": 2, "text": "Revised again."
    });
    let bytes = serde_json::to_vec(&ledger).unwrap();
    let report = track_narrative_revisions(&bytes).unwrap();
    let change = storytelling_engine::query_narrative_impact(&bytes, "shared-again").unwrap();
    assert_eq!(change, report.events[7]);
    let history: Vec<_> = report
        .source_history
        .iter()
        .filter(|source| source.unit_id == "S02")
        .map(|source| (source.revision, source.text.as_str()))
        .collect();
    assert_eq!(
        history,
        [
            (1, "阿梅扶住門；阿安收緊上方鉸鏈的一顆螺絲。"),
            (2, "阿安扶住門；阿梅收緊上方鉸鏈的一顆螺絲。"),
            (3, "Revised again.")
        ]
    );
    assert_eq!(
        change.affected_variants,
        ["illustration-wide", "oral", "illustration-close"]
    );
    for variant in &report.current_variants {
        assert_eq!(variant.status, "needs_review");
        assert_eq!(variant.stale_source_refs.len(), 1);
        let stale = &variant.stale_source_refs[0];
        assert_eq!(stale.unit_id, "S02");
        assert_eq!(stale.revision, 2);
    }
}
