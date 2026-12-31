// SPDX-License-Identifier: MIT
//! W01 uses supplied bytes only. No authority, storage, process or editor adapter.
use serde_json::{Value, json};
use storytelling_core::ValidationError;
use storytelling_core::execution::{ExecutionRequestV1, ExecutionResultV1};
use storytelling_engine::execution::{ProjectionV1, bind_execution_intent};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../tests/fixtures/execution-contract-v1/",
            $name,
            ".json"
        ))
        .as_slice()
    };
}
const REQUEST: &[u8] = fixture!("valid-request");
const RESULT: &[u8] = fixture!("applied-result");
const PROPOSAL: &[u8] =
    include_bytes!("../../../tests/fixtures/consumer-sdk-v1/proposal-response.json");
const SNAPSHOT: &[u8] =
    include_bytes!("../../../tests/fixtures/openfilm/finite-v1/video-trim.json");
const CONTEXT: &[u8] = include_bytes!("../../../tests/fixtures/story-review-v1/context.json");
fn json(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}
fn wire(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}
fn digest(bytes: &[u8]) -> String {
    storytelling_core::source_evidence::sha256_digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
fn expect_error<T>(result: Result<T, ValidationError>, case: &str) {
    let all = json(fixture!("cases"));
    let entry = all["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == case)
        .unwrap();
    let expected = &entry["expected"];
    let error = result.err().unwrap_or_else(|| panic!("{case} must reject"));
    assert_eq!(error.code, expected["code"], "{case}");
    assert_eq!(error.path, expected["path"], "{case}");
}

#[test]
fn strict_admission_matches_frozen_code_path_and_precedence() {
    for (case, bytes) in [
        ("EX24", fixture!("duplicate-json")),
        ("EX25", fixture!("unknown-version")),
        ("EX30", fixture!("depth-nine")),
        ("EX31", fixture!("unknown-field")),
        ("EX32", fixture!("null-approval")),
        ("EX33", fixture!("bad-hash")),
        ("EX35", fixture!("noninteger-version")),
        ("EX36", fixture!("depth-eight")),
        (
            "EX24",
            br#"{"schema_version":2,"x":[{"name":1,"\u006eame":2}]}"#,
        ),
        ("EX24", br#"{"schema_version":1} {}"#),
        ("EX24", &[0xff]),
    ] {
        expect_error(ExecutionRequestV1::parse(bytes), case)
    }
    let mut padded = REQUEST.to_vec();
    padded.resize(65_536, b' ');
    assert!(ExecutionRequestV1::parse(&padded).is_ok(), "EX34");
    padded.push(b'!');
    expect_error(ExecutionRequestV1::parse(&padded), "EX26");
    let mut changed = json(REQUEST);
    changed["intent"]["artifact_sha256"] = json!("0".repeat(64));
    expect_error(ExecutionRequestV1::parse(&wire(&changed)), "EX27");
    changed["approval_ref"] = Value::Null;
    expect_error(ExecutionRequestV1::parse(&wire(&changed)), "EX32");
}

#[test]
fn canonical_identity_uses_frozen_order_and_excludes_only_the_approval_locator() {
    let expected = json(fixture!("identity-vector"));
    let req = ExecutionRequestV1::parse(REQUEST).unwrap();
    assert_eq!(
        req.identity_payload(),
        expected["payload_utf8"].as_str().unwrap().as_bytes()
    );
    assert_eq!(req.intent_sha256(), expected["intent_sha256"]);
    let mut raw = json(REQUEST);
    raw["approval_ref"] = json!("new-approval");
    let reordered = ExecutionRequestV1::parse(&wire(&raw)).unwrap();
    assert_eq!(req.intent_sha256(), reordered.intent_sha256());
    assert_ne!(req.approval_ref(), reordered.approval_ref());
    assert_eq!(serde_json::to_value(&reordered).unwrap(), raw);
    for key in raw["intent"].as_object().unwrap().keys() {
        let mut missing = raw.clone();
        missing["intent"].as_object_mut().unwrap().remove(key);
        let err = ExecutionRequestV1::parse(&wire(&missing)).unwrap_err();
        assert_eq!(
            err,
            ValidationError::new("execution.invalid_shape", format!("/intent/{key}"))
        );
    }
    for invalid in ["", "abc\n", "_bad", "a/b", "é", &"a".repeat(129)] {
        raw["approval_ref"] = json!(invalid);
        expect_error(ExecutionRequestV1::parse(&wire(&raw)), "EX32");
    }
    raw["approval_ref"] = json!("A".repeat(128));
    ExecutionRequestV1::parse(&wire(&raw)).unwrap();
}

#[test]
fn receipt_is_untrusted_and_must_match_vector_ids_bounds_and_outcome() {
    let expected = json(fixture!("receipt-vector"));
    let parsed = ExecutionResultV1::parse(RESULT).unwrap();
    let receipt = parsed.receipt().unwrap();
    assert_eq!(
        receipt.canonical_payload(),
        expected["payload_utf8"].as_str().unwrap().as_bytes()
    );
    assert_eq!(receipt.sha256(), expected["receipt_sha256"]);
    assert_eq!(serde_json::to_value(&parsed).unwrap(), json(RESULT));
    for (path, bad) in [
        ("/operation_id", json!("different")),
        ("/intent_sha256", json!("a".repeat(64))),
        ("/receipt/sha256", json!("a".repeat(64))),
        ("/outcome", json!("unknown")),
        ("/receipt/payload/attempt_id", json!(65)),
        ("/receipt/payload/project_fence_epoch", json!(0)),
        ("/receipt/payload/operation_fence_epoch", json!(0)),
        ("/receipt/payload/readback_sha256", Value::Null),
        ("/receipt/payload/quiescence_sha256", Value::Null),
        ("/receipt/payload/recorded_at_ms", json!(1.0)),
        ("/receipt/payload/target_revision_after_sha256", Value::Null),
        ("/receipt", Value::Null),
    ] {
        let mut v = json(RESULT);
        *v.pointer_mut(path).unwrap() = bad;
        assert!(ExecutionResultV1::parse(&wire(&v)).is_err(), "{path}");
    }
    let mut ready = json(RESULT);
    ready["receipt"] = Value::Null;
    ready["outcome"] = json!("ready");
    assert!(ExecutionResultV1::parse(&wire(&ready)).is_ok());
    ready["operation_id"] = Value::Null;
    assert!(ExecutionResultV1::parse(&wire(&ready)).is_err());
    ready["outcome"] = json!("rejected");
    ready["error"] = json!({"code":"execution.invalid_json","path":"$"});
    assert!(ExecutionResultV1::parse(&wire(&ready)).is_ok());
    ready["error"]["path"] = json!("/a~x");
    assert!(ExecutionResultV1::parse(&wire(&ready)).is_err());
}

// Build an independent request from the existing P2 public surface and raw inputs.
fn fresh() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut raw = json(REQUEST);
    let i = &mut raw["intent"];
    let mut ctx = json(CONTEXT);
    ctx["project_id"] = i["project_resource_id"].clone();
    ctx["target_revision"] = i["target_revision_sha256"].clone();
    ctx["host"]["profile_id"] = i["host_profile_id"].clone();
    ctx["host"]["binary_sha256"] = i["host_binary_sha256"].clone();
    let ctx = wire(&ctx);
    let review = storytelling_engine::prepare_story_review(PROPOSAL, SNAPSHOT, &ctx).unwrap();
    let artifact = review.compiled_otio().to_vec();
    i["review_binding_sha256"] = json!(review.record().binding_sha256);
    i["artifact_sha256"] = json!(digest(&artifact));
    i["report_sha256"] = json!(review.record().identity.report_sha256);
    i["compiler_version"] = json!(review.record().identity.compiler_version);
    i["export_profile"] = json!(review.record().identity.profile_id);
    i["proposal_sha256"] = json!(digest(PROPOSAL));
    i["snapshot_sha256"] = json!(digest(SNAPSHOT));
    // Synthetic profile uses the original bytes as its projection.
    i["expected_projection_sha256"] = json!(digest(&artifact));
    let rebuilt = ExecutionRequestV1::from_intent(
        serde_json::from_value(i.clone()).unwrap(),
        "local-approval-001",
    )
    .unwrap();
    (serde_json::to_vec(&rebuilt).unwrap(), ctx, artifact)
}

#[test]
fn ex01_exact_p2_artifact_is_retained_and_ex03_rechecks_current_inputs() {
    let (bytes, ctx, artifact) = fresh();
    let projection = ProjectionV1 {
        artifact_sha256: &digest(&artifact),
        bytes: &artifact,
    };
    let before = (bytes.clone(), ctx.clone(), artifact.clone());
    let bound = bind_execution_intent(&bytes, PROPOSAL, SNAPSHOT, &ctx, projection).unwrap();
    assert_eq!(bound.compiled_otio(), artifact);
    assert_eq!(
        bound.request().intent_sha256(),
        json(&bytes)["intent_sha256"]
    );
    let trimmed = &PROPOSAL[..PROPOSAL.len() - 1];
    let mut source = json(SNAPSHOT);
    source["assets"][0]["contentHash"] = json!("c".repeat(64));
    let mut loss = json(&ctx);
    loss["loss_choices"] = json!([]);
    let mut cut = json(PROPOSAL);
    cut["planning"]["plan"]["shots"][0]["source_range"]["start"]["numerator"] = json!("2");
    for (p, s, c) in [
        (trimmed, SNAPSHOT, ctx.as_slice()),
        (PROPOSAL, wire(&source).as_slice(), &ctx),
        (&wire(&cut), SNAPSHOT, &ctx),
        (PROPOSAL, SNAPSHOT, &wire(&loss)),
        (PROPOSAL, SNAPSHOT, CONTEXT),
    ] {
        expect_error(bind_execution_intent(&bytes, p, s, c, projection), "EX03");
    }
    let stale = ProjectionV1 {
        bytes: b"different",
        ..projection
    };
    expect_error(
        bind_execution_intent(&bytes, PROPOSAL, SNAPSHOT, &ctx, stale),
        "EX27",
    );
    assert_eq!((bytes, ctx, artifact), before);
}

use storytelling_core::execution::OutcomeV1;
use storytelling_engine::execution::{
    ApprovalObservationV1 as Approval, HostObservationV1, LocalDecisionV1, PreflightFactsV1,
    PriorAttemptV1, SessionV1, TargetObservationV1,
};
#[test]
fn protected_observations_must_match_without_issuing_a_permit_or_mutating_inputs() {
    let (request, ctx, artifact) = fresh();
    let bound = bind_execution_intent(
        &request,
        PROPOSAL,
        SNAPSHOT,
        &ctx,
        ProjectionV1 {
            artifact_sha256: &digest(&artifact),
            bytes: &artifact,
        },
    )
    .unwrap();
    let r = bound.request();
    let i = r.intent();
    let approval = LocalDecisionV1 {
        approval_ref: r.approval_ref(),
        intent_sha256: r.intent_sha256(),
        operation_id: &i.operation_id,
        resource: &i.project_resource_id,
        action: &i.action,
        principal: "person",
        session: "session",
        executor: "worker",
        confirmation_sha256: &"a".repeat(64),
        issued_ms: 100,
        expires_ms: 300100,
        policy_epoch: 2,
        revoked: false,
        consumed: false,
    };
    let session = SessionV1 {
        principal: "person",
        session: "session",
        executor: "worker",
        policy_epoch: 2,
        now_ms: Some(100),
        permitted: true,
        approval: Approval::Local(&approval),
    };
    let target = TargetObservationV1 {
        canonical_resource: &i.project_resource_id,
        baseline_sha256: &i.target_revision_sha256,
        isolated_empty: true,
        exclusive: true,
    };
    let caps = storytelling_engine::parse_review_context(&ctx)
        .unwrap()
        .host
        .declared_capabilities;
    let host = HostObservationV1 {
        id: "filmcraft",
        profile_id: &i.host_profile_id,
        profile_sha256: &i.host_profile_sha256,
        version: &i.host_version,
        binary_sha256: &i.host_binary_sha256,
        adapter_sha256: &i.adapter_build_sha256,
        capabilities: &caps,
        profile_available: true,
    };
    let sources = [("synthetic-video", "b".repeat(64))];
    let observed = [(sources[0].0, sources[0].1.as_str())];
    let facts = PreflightFactsV1 {
        prior: PriorAttemptV1::None,
        writer_conflict: false,
        quarantined: false,
        host,
        target: Some(target),
        sources: &observed,
        sources_immutable: true,
        session: Some(session),
    };
    let before = (request.clone(), ctx.clone(), artifact.clone(), facts);
    for _ in 0..2 {
        bound.check_preflight(&facts).unwrap();
    }
    let check = |f: PreflightFactsV1<'_>, case: &str| expect_error(bound.check_preflight(&f), case);
    let check_session = |s: SessionV1<'_>, case: &str| {
        check(
            PreflightFactsV1 {
                session: Some(s),
                ..facts
            },
            case,
        )
    };
    let check_grant = |g: LocalDecisionV1<'_>, case: &str| {
        check_session(
            SessionV1 {
                approval: Approval::Local(&g),
                ..session
            },
            case,
        )
    };
    for h in [
        HostObservationV1 {
            id: "other",
            ..host
        },
        HostObservationV1 {
            profile_id: "other",
            ..host
        },
        HostObservationV1 {
            profile_sha256: "",
            ..host
        },
        HostObservationV1 {
            version: "0.18.1",
            ..host
        },
        HostObservationV1 {
            binary_sha256: "",
            ..host
        },
        HostObservationV1 {
            adapter_sha256: "",
            ..host
        },
        HostObservationV1 {
            capabilities: &[],
            ..host
        },
        HostObservationV1 {
            profile_available: false,
            ..host
        },
    ] {
        check(
            PreflightFactsV1 {
                host: h,
                target: None,
                session: None,
                ..facts
            },
            "EX04",
        );
    }
    check(
        PreflightFactsV1 {
            target: None,
            ..facts
        },
        "EX29",
    );
    for t in [
        TargetObservationV1 {
            canonical_resource: "other",
            ..target
        },
        TargetObservationV1 {
            baseline_sha256: "",
            ..target
        },
        TargetObservationV1 {
            isolated_empty: false,
            ..target
        },
        TargetObservationV1 {
            exclusive: false,
            ..target
        },
    ] {
        check(
            PreflightFactsV1 {
                target: Some(t),
                sources_immutable: false,
                ..facts
            },
            "EX05",
        );
    }
    for s in [
        &[][..],
        &[("other", observed[0].1)],
        &[("synthetic-video", "different")],
        &[observed[0], observed[0]],
    ] {
        check(
            PreflightFactsV1 {
                sources: s,
                session: None,
                ..facts
            },
            "EX37",
        );
    }
    check(
        PreflightFactsV1 {
            sources_immutable: false,
            ..facts
        },
        "EX37",
    );
    check(
        PreflightFactsV1 {
            session: None,
            ..facts
        },
        "EX06",
    );
    check_session(
        SessionV1 {
            approval: Approval::Absent,
            ..session
        },
        "EX06",
    );
    check_session(
        SessionV1 {
            permitted: false,
            ..session
        },
        "EX06",
    );
    check_session(
        SessionV1 {
            approval: Approval::Unsupported,
            ..session
        },
        "EX07",
    );
    for g in [
        LocalDecisionV1 {
            approval_ref: "wrong",
            ..approval
        },
        LocalDecisionV1 {
            operation_id: "wrong",
            ..approval
        },
        LocalDecisionV1 {
            principal: "other",
            ..approval
        },
        LocalDecisionV1 {
            resource: "other",
            ..approval
        },
        LocalDecisionV1 {
            executor: "other",
            ..approval
        },
        LocalDecisionV1 {
            action: "other",
            ..approval
        },
        LocalDecisionV1 {
            intent_sha256: "other",
            ..approval
        },
        LocalDecisionV1 {
            session: "",
            ..approval
        },
        LocalDecisionV1 {
            confirmation_sha256: "",
            ..approval
        },
    ] {
        check_grant(g, "EX06");
    }
    for now_ms in [None, Some(-1), Some(99), Some(300100), Some(i64::MAX)] {
        check_session(SessionV1 { now_ms, ..session }, "EX08");
    }
    for g in [
        LocalDecisionV1 {
            issued_ms: -1,
            ..approval
        },
        LocalDecisionV1 {
            expires_ms: 300101,
            ..approval
        },
        LocalDecisionV1 {
            expires_ms: 100,
            ..approval
        },
        LocalDecisionV1 {
            issued_ms: i64::MIN,
            expires_ms: i64::MAX,
            ..approval
        },
    ] {
        check_grant(g, "EX08");
    }
    check_grant(
        LocalDecisionV1 {
            revoked: true,
            ..approval
        },
        "EX09",
    );
    check_grant(
        LocalDecisionV1 {
            policy_epoch: 3,
            ..approval
        },
        "EX09",
    );
    check_grant(
        LocalDecisionV1 {
            consumed: true,
            ..approval
        },
        "EX10",
    );
    let prior = PriorAttemptV1::Recorded {
        intent_sha256: &"a".repeat(64),
        outcome: OutcomeV1::Applied,
    };
    check(
        PreflightFactsV1 {
            prior,
            writer_conflict: true,
            ..facts
        },
        "EX12",
    );
    for (writer_conflict, quarantined) in [(true, false), (false, true)] {
        check(
            PreflightFactsV1 {
                writer_conflict,
                quarantined,
                target: None,
                ..facts
            },
            "EX13",
        );
    }
    for outcome in [OutcomeV1::Unknown, OutcomeV1::Dispatching] {
        let prior = PriorAttemptV1::Recorded {
            intent_sha256: r.intent_sha256(),
            outcome,
        };
        check(
            PreflightFactsV1 {
                prior,
                writer_conflict: true,
                ..facts
            },
            "EX14",
        );
    }
    for outcome in [
        OutcomeV1::Applied,
        OutcomeV1::Partial,
        OutcomeV1::NotApplied,
        OutcomeV1::Ready,
        OutcomeV1::Rejected,
    ] {
        let prior = PriorAttemptV1::Recorded {
            intent_sha256: r.intent_sha256(),
            outcome,
        };
        assert!(
            bound
                .check_preflight(&PreflightFactsV1 { prior, ..facts })
                .is_err()
        );
    }
    assert_eq!((request, ctx, artifact, facts), before);
    assert_eq!(serde_json::to_vec(bound.request()).unwrap(), before.0);
}

// Recompute the receipt digest independently using the original ordered vector,
// so a changed field reaches correlation rather than failing the digest gate.
fn reframe(change: &[(&str, &str)]) -> Vec<u8> {
    let mut result = json(RESULT);
    let mut payload = json(fixture!("receipt-vector"))["payload_utf8"]
        .as_str()
        .unwrap()
        .to_owned();
    for &(key, value) in change {
        let field = &mut result["receipt"]["payload"][key];
        let replacement: Value = serde_json::from_str(value).unwrap();
        let before = format!("\"{key}\":{field}");
        assert!(payload.contains(&before));
        payload = payload.replacen(&before, &format!("\"{key}\":{replacement}"), 1);
        *field = replacement;
    }
    let framed = [
        b"storytelling.execution-receipt.v1\0".as_slice(),
        &(payload.len() as u64).to_be_bytes(),
        payload.as_bytes(),
    ]
    .concat();
    result["receipt"]["sha256"] = json!(digest(&framed));
    wire(&result)
}
#[test]
fn a_valid_hash_does_not_correlate_another_target_fence_or_attempt() {
    use storytelling_core::execution::AttemptContextV1;
    let req = ExecutionRequestV1::parse(REQUEST).unwrap();
    let report = ExecutionResultV1::parse(RESULT).unwrap();
    let expected = AttemptContextV1 {
        attempt_id: 1,
        operation_fence_epoch: 1,
        project_fence_epoch: 1,
        authority_receipt_sha256: &report.receipt().unwrap().payload().authority_receipt_sha256,
    };
    report.check_correlation(&req, &expected).unwrap();
    let other = format!("\"{}\"", "5".repeat(64));
    for (field, value) in [
        ("project_resource_id", "\"other-project\""),
        ("host_profile_id", "\"other-profile\""),
        ("host_version", "\"0.18.1\""),
        ("attempt_id", "2"),
        ("operation_fence_epoch", "2"),
        ("project_fence_epoch", "2"),
        ("host_binary_sha256", other.as_str()),
        ("host_profile_sha256", &other),
        ("authority_receipt_sha256", &other),
        ("target_revision_before_sha256", &other),
    ] {
        let changed = ExecutionResultV1::parse(&reframe(&[(field, value)])).unwrap();
        expect_error(
            changed.check_correlation(&req, &expected),
            if matches!(
                field,
                "attempt_id" | "operation_fence_epoch" | "project_fence_epoch"
            ) {
                "EX21"
            } else {
                "EX18"
            },
        );
    }
    let mut altered = json(REQUEST);
    altered["intent"]["operation_id"] = json!("other");
    let other_request = ExecutionRequestV1::from_intent(
        serde_json::from_value(altered["intent"].clone()).unwrap(),
        "new-decision",
    )
    .unwrap();
    expect_error(report.check_correlation(&other_request, &expected), "EX18");
}

#[test]
fn optional_evidence_is_explicit_and_unknown_may_preserve_the_dispatch_marker() {
    let mut unknown = json(&reframe(&[
        ("outcome", "\"dispatching\""),
        ("quiescence_sha256", "null"),
        ("readback_sha256", "null"),
        ("target_revision_after_sha256", "null"),
    ]));
    unknown["outcome"] = json!("unknown");
    unknown["error"] = json!({"code":"execution.storage_failure","path":"/journal"});
    let parsed = ExecutionResultV1::parse(&wire(&unknown)).unwrap();
    assert_eq!(parsed.outcome(), OutcomeV1::Unknown);
    assert_eq!(
        parsed.receipt().unwrap().payload().outcome,
        OutcomeV1::Dispatching
    );
    for k in [
        "readback_sha256",
        "quiescence_sha256",
        "target_revision_after_sha256",
    ] {
        let mut missing = unknown.clone();
        missing["receipt"]["payload"]
            .as_object_mut()
            .unwrap()
            .remove(k);
        let error = ExecutionResultV1::parse(&wire(&missing)).unwrap_err();
        assert_eq!(
            error,
            ValidationError::new("execution.invalid_shape", format!("/receipt/payload/{k}"))
        );
    }
    for (kind, code, path) in [
        (
            "not_applied",
            "execution.retry_forbidden",
            "/intent/operation_id",
        ),
        ("partial", "execution.partial_outcome", "/readback"),
    ] {
        let mut changes = vec![("outcome", format!("\"{kind}\""))];
        if kind == "not_applied" {
            changes.push((
                "target_revision_after_sha256",
                json(RESULT)["receipt"]["payload"]["target_revision_before_sha256"].to_string(),
            ));
        } else {
            changes.push(("quiescence_sha256", "null".to_owned()));
        }
        let mut report = json(&reframe(
            &changes
                .iter()
                .map(|(k, v)| (*k, v.as_str()))
                .collect::<Vec<_>>(),
        ));
        report["outcome"] = json!(kind);
        report["error"] = json!({"code":code,"path":path});
        assert!(ExecutionResultV1::parse(&wire(&report)).is_ok(), "{kind}");
        report["error"] = Value::Null;
        assert!(ExecutionResultV1::parse(&wire(&report)).is_err());
    }
}

#[test]
fn every_wire_member_is_required_and_bounded_before_semantic_checks() {
    let mut root = json(REQUEST);
    for key in ["schema_version", "intent", "intent_sha256", "approval_ref"] {
        let mut absent = root.clone();
        absent.as_object_mut().unwrap().remove(key);
        assert_eq!(
            ExecutionRequestV1::parse(&wire(&absent)).unwrap_err(),
            ValidationError::new("execution.invalid_shape", format!("/{key}"))
        );
    }
    root["intent"]["/private/clinical-path.mov"] = json!("not-a-real-path");
    let err = ExecutionRequestV1::parse(&wire(&root)).unwrap_err();
    assert_eq!(err.path, "/intent");
    let mut max = RESULT.to_vec();
    max.resize(65536, b' ');
    ExecutionResultV1::parse(&max).unwrap();
    max.push(0);
    expect_error(ExecutionResultV1::parse(&max), "EX26");
    let mut r = json(RESULT);
    for k in r["receipt"]["payload"].as_object().unwrap().keys() {
        let mut altered = r.clone();
        altered["receipt"]["payload"]
            .as_object_mut()
            .unwrap()
            .remove(k);
        assert_eq!(
            ExecutionResultV1::parse(&wire(&altered)).unwrap_err().path,
            format!("/receipt/payload/{k}")
        );
    }
    r["schema_version"] = json!(2);
    r["receipt"] = json!({});
    expect_error(ExecutionResultV1::parse(&wire(&r)), "EX25");
    let too_big = vec![0u8; 65537];
    let projection = ProjectionV1 {
        artifact_sha256: "",
        bytes: &[],
    };
    expect_error(
        bind_execution_intent(b"not json", PROPOSAL, SNAPSHOT, &too_big, projection),
        "EX26",
    );
}

#[test]
fn result_and_payload_outcomes_must_be_plain_string_tokens() {
    let mut ready = json(RESULT);
    ready["receipt"] = Value::Null;
    ready["outcome"] = json!({"ready":null});
    let rejected = ExecutionResultV1::parse(&wire(&ready));
    assert_eq!(
        rejected.unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/outcome")
    );
    let mut result = json(RESULT);
    result["receipt"]["payload"]["outcome"] = json!({"applied":null});
    let rejected = ExecutionResultV1::parse(&wire(&result));
    assert_eq!(
        rejected.unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/receipt/payload/outcome")
    );
}

#[test]
fn malformed_result_fields_precede_conflicting_not_applied_evidence() {
    let mut report = json(&reframe(&[("outcome", "\"not_applied\"")]));
    report["outcome"] = json!("not_applied");
    report["error"] = json!({"code":"execution.retry_forbidden","path":"/intent/operation_id"});
    let payload = &report["receipt"]["payload"];
    assert_ne!(
        payload["target_revision_before_sha256"],
        payload["target_revision_after_sha256"]
    );
    let check = |v: &Value, code: &str, path: &str| {
        assert_eq!(
            ExecutionResultV1::parse(&wire(v)).unwrap_err(),
            ValidationError::new(code, path)
        );
    };
    check(
        &report,
        "execution.identity_mismatch",
        "/receipt/payload/target_revision_after_sha256",
    );
    let mut malformed = report.clone();
    malformed["error"] = Value::Null;
    check(&malformed, "execution.invalid_shape", "/error");
    malformed["receipt"]["sha256"] = json!("not-a-digest");
    check(&malformed, "execution.invalid_shape", "/receipt/sha256");
    report["receipt"]["sha256"] = json!("0".repeat(64));
    check(&report, "execution.identity_mismatch", "/receipt/sha256");
}

#[test]
fn receipt_version_is_checked_before_result_shape_but_after_document_admission() {
    let mut result = json(RESULT);
    result["receipt"]["payload"]["schema_version"] = json!(2);
    let check = |doc: &Value, code: &str, path: &str| {
        assert_eq!(
            ExecutionResultV1::parse(&wire(doc)).unwrap_err(),
            ValidationError::new(code, path)
        );
    };
    let path = "/receipt/payload/schema_version";
    check(&result, "execution.unsupported_version", path);
    for extra in ["/operation_id", "/intent_sha256", "/outcome"] {
        let mut both = result.clone();
        *both.pointer_mut(extra).unwrap() = json!([]);
        check(&both, "execution.unsupported_version", path);
    }
    result["receipt"]["payload"]["extra"] = json!(0);
    result["receipt"]["extra"] = json!(0);
    result["extra"] = json!(0);
    check(&result, "execution.unsupported_version", path);
    result["receipt"]["payload"]["schema_version"] = json!("2");
    check(&result, "execution.invalid_shape", path);
    result["schema_version"] = json!(3);
    check(&result, "execution.unsupported_version", "/schema_version");
    let mut too_big = wire(&result);
    too_big.resize(65537, b' ');
    assert_eq!(
        ExecutionResultV1::parse(&too_big).unwrap_err(),
        ValidationError::new("execution.input_too_large", "$")
    );
    let dup = br#"{"schema_version":1,"receipt":{"payload":{"schema_version":2,"x":1,"x":2}}}"#;
    assert_eq!(
        ExecutionResultV1::parse(dup).unwrap_err(),
        ValidationError::new("execution.invalid_json", "$")
    );
}

#[test]
fn earlier_required_evidence_wins_over_later_malformed_receipt_fields() {
    let check = |doc: &Value, path: &str| {
        assert_eq!(
            ExecutionResultV1::parse(&wire(doc)).unwrap_err(),
            ValidationError::new("execution.invalid_shape", path)
        );
    };
    for tag in ["applied", "not_applied", "partial"] {
        let mut result = json(RESULT);
        result["receipt"]["payload"]["outcome"] = json!(tag);
        result["receipt"]["payload"]["recorded_at_ms"] = json!(-1);
        result["receipt"]["payload"]["quiescence_sha256"] = Value::Null;
        result["receipt"]["payload"]["readback_sha256"] = Value::Null;
        check(&result, "/receipt/payload/readback_sha256");
        result["receipt"]["payload"]["attempt_id"] = json!(65);
        check(&result, "/receipt/payload/attempt_id");
        result["receipt"]["payload"]["target_revision_after_sha256"] = Value::Null;
        check(&result, "/receipt/payload/target_revision_after_sha256");
        result["receipt"]["payload"]["project_resource_id"] = Value::Null;
        check(&result, "/receipt/payload/project_resource_id");
    }
    let mut applied = json(RESULT);
    applied["receipt"]["payload"]["recorded_at_ms"] = json!(-1);
    applied["receipt"]["payload"]["quiescence_sha256"] = Value::Null;
    check(&applied, "/receipt/payload/quiescence_sha256");
    applied["receipt"]["payload"]["outcome"] = json!("partial");
    check(&applied, "/receipt/payload/recorded_at_ms");
}

#[test]
fn required_result_ids_precede_a_later_shape_failure() {
    let mut doc = json(RESULT);
    doc["operation_id"] = Value::Null;
    doc["intent_sha256"] = json!("invalid");
    assert_eq!(
        ExecutionResultV1::parse(&wire(&doc)).unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/operation_id")
    );
    for tag in ["ready", "not_applied", "partial", "dispatching", "unknown"] {
        doc["outcome"] = json!(tag);
        assert_eq!(
            ExecutionResultV1::parse(&wire(&doc)).unwrap_err(),
            ValidationError::new("execution.invalid_shape", "/operation_id")
        );
    }
    doc["outcome"] = json!("rejected");
    assert_eq!(
        ExecutionResultV1::parse(&wire(&doc)).unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/intent_sha256")
    );
}

#[test]
fn invalid_outcomes_do_not_invent_evidence_requirements() {
    let mut result = json(RESULT);
    let payload = &mut result["receipt"]["payload"];
    payload["outcome"] = json!("invalid");
    payload["target_revision_after_sha256"] = Value::Null;
    payload["readback_sha256"] = Value::Null;
    payload["quiescence_sha256"] = Value::Null;
    payload["recorded_at_ms"] = json!(-1);
    assert_eq!(
        ExecutionResultV1::parse(&wire(&result)).unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/receipt/payload/outcome")
    );
    result["operation_id"] = Value::Null;
    result["intent_sha256"] = Value::Null;
    result["outcome"] = json!({"ready": null});
    assert_eq!(
        ExecutionResultV1::parse(&wire(&result)).unwrap_err(),
        ValidationError::new("execution.invalid_shape", "/outcome")
    );
}
