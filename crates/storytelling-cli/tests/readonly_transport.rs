// SPDX-License-Identifier: MIT
//! Real process contract. Keep the input and golden bytes frozen at G2.
#![cfg(feature = "readonly-transport")]
use std::io::Write;
use std::process::{Command, Stdio};

const DESCRIBE: &[u8] = include_bytes!(
    "../../../docs/proposals/m4-02-readonly-transport/examples/valid-describe.request.bin"
);
const DESCRIBED: &[u8] = include_bytes!(
    "../../../docs/proposals/m4-02-readonly-transport/examples/proposed-describe.response.bin"
);

fn invoke(input: &[u8]) -> Vec<u8> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_storytelling"))
        .arg("sdk-readonly-v1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Early validation can close the read side before a large write finishes.
    let mut stdin = child.stdin.take().unwrap();
    let out = std::thread::scope(|scope| {
        let sent = scope.spawn(move || stdin.write_all(input));
        let output = child.wait_with_output().unwrap();
        if let Err(e) = sent.join().unwrap() {
            assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe);
        }
        output
    });
    assert!(out.stderr.is_empty());
    assert_eq!(out.status.code(), Some(0));
    out.stdout
}

#[test]
fn describe_is_exactly_one_frozen_frame() {
    assert_eq!(invoke(DESCRIBE), DESCRIBED);
}

use serde_json::{Value, json};
use storytelling_engine::consumer_v1 as sdk;
const HEADER: usize = 16_384;
const REQUEST: usize = 16_777_216;
fn frame(header: &[u8], body: &[u8]) -> Vec<u8> {
    [
        b"STRO",
        &(header.len() as u32).to_be_bytes()[..],
        header,
        body,
    ]
    .concat()
}
fn send(header: &Value, body: &[u8]) -> Vec<u8> {
    invoke(&frame(&serde_json::to_vec(header).unwrap(), body))
}
fn header(op: &str, inputs: &[(&str, &[u8])]) -> Value {
    json!({"protocol":"storytelling.readonly","wire_version":1,"facade_version":1,
        "request_id":"test","operation":op,"params":{},
        "buffers":inputs.iter().map(|(k,b)|json!({"name":k,"byte_length":b.len()})).collect::<Vec<_>>()})
}
fn unpack(bytes: &[u8]) -> (Value, Vec<&[u8]>) {
    assert_eq!(&bytes[0..4], b"STRO");
    let h = u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize;
    assert!((1..=HEADER).contains(&h));
    let v: Value = serde_json::from_slice(&bytes[8..8 + h]).unwrap();
    let mut cursor = 8 + h;
    let mut parts = vec![];
    for d in v["buffers"].as_array().unwrap() {
        let n = d["byte_length"].as_u64().unwrap() as usize;
        parts.push(&bytes[cursor..cursor + n]);
        cursor += n;
    }
    assert_eq!(cursor, bytes.len());
    (v, parts)
}
fn failure(bytes: &[u8], code: &str, path: Option<&str>) {
    let (h, b) = unpack(bytes);
    assert!(b.is_empty());
    assert_eq!(
        h,
        json!({"protocol":"storytelling.readonly","wire_version":1,"facade_version":1,
        "request_id":null,"operation":null,"status":"transport_error","buffers":[],
        "error":{"code":format!("transport.{code}"),"path":path}})
    );
}
#[test]
fn structural_probe_rejects_sequences_even_when_serde_can_populate_structs() {
    let array = br#"["storytelling.readonly",1,1,"id","describe",{},[]]"#;
    failure(&invoke(&frame(array, &[])), "invalid_header", None);
    let mut h = header("validate_plan", &[]);
    h["buffers"] = json!([["document", 0]]);
    failure(&send(&h, &[]), "invalid_header", None);
}
#[test]
fn bad_magic_length_eof_and_literal_g2_frames() {
    for raw in [
        &b"STR"[..],
        b"STRO\0\0\0\0",
        b"STRO\0\0\0\x09{}",
        b"BAD!\0\0\0\x01a",
        &[DESCRIBE, &[0]].concat(),
        &[DESCRIBE, DESCRIBE].concat(),
    ] {
        failure(&invoke(raw), "invalid_frame", None);
    }
    for (raw,code,path) in [
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-future-and-operation.request.bin").as_slice(),"unsupported_wire_version",Some("$.wire_version")),
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-large-header-prefix.request.bin").as_slice(),"header_too_large",None),
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-duplicate-header.request.bin").as_slice(),"invalid_header",None),
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-surplus-lf.request.bin").as_slice(),"invalid_frame",None),
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-truncated-body.request.bin").as_slice(),"invalid_frame",None),
        (include_bytes!("../../../docs/proposals/m4-02-readonly-transport/examples/invalid-path-role.request.bin").as_slice(),"invalid_buffers",Some("$.buffers")),
    ] {failure(&invoke(raw),code,path);}
    for n in [HEADER - 1, HEADER, HEADER + 1] {
        let mut h = DESCRIBE[8..].to_vec();
        h.resize(n, b' ');
        let result = invoke(&frame(&h, &[]));
        if n > HEADER {
            failure(&result, "header_too_large", None)
        } else {
            assert_eq!(result, DESCRIBED)
        }
    }
}
#[test]
fn malformed_headers_do_not_cross_version_or_operation_boundaries() {
    let s = std::str::from_utf8(&DESCRIBE[8..]).unwrap();
    for encoded in [
        format!("\u{feff}{s}"),
        s.replace("example-01", r"\ud800"),
        s.replace(r#""params":{}"#, r#""params":{"a":1,"\u0061":2}"#),
        s.replace(r#""params":{}"#, r#""params":{"x":[[[[[[[1]]]]]]] }"#),
        s.replace("example-01", &"A".repeat(65)),
        s.replace("example-01", "_bad"),
        s.replace("example-01", ""),
        s.replace("example-01", r"ok\u0000"),
        s.replace("example-01", r"ok\n"),
        s.replace("example-01", r"ok\r"),
        s.replace("example-01", "ok\u{2028}"),
        s.replace("example-01", "ok\u{2029}"),
        s.replace("storytelling.readonly", "anything"),
    ] {
        failure(
            &invoke(&frame(encoded.as_bytes(), &[])),
            "invalid_header",
            None,
        );
    }
    failure(&invoke(&frame(&[0xff], &[])), "invalid_header", None);
    for bad in ["-1", "-0", "1e0", "1.0", "9007199254740993", "4294967296"] {
        let raw = serde_json::to_string(&header("validate_plan", &[("document", b"")]))
            .unwrap()
            .replace("\"byte_length\":0", &format!("\"byte_length\":{bad}"));
        failure(&invoke(&frame(raw.as_bytes(), &[])), "invalid_header", None);
    }
    let mut h = header("describe", &[]);
    h["request_id"] = json!("z".repeat(64));
    assert_eq!(unpack(&send(&h, &[])).0["status"], "ok");
    h["wire_version"] = json!(2);
    h["facade_version"] = json!(2);
    h["operation"] = json!("execute");
    for key in ["path", "catalog_path", "host", "credential"] {
        let mut x = h.clone();
        x[key] = json!("private");
        failure(&send(&x, &[]), "invalid_header", None);
    }
    failure(
        &send(&h, &[]),
        "unsupported_wire_version",
        Some("$.wire_version"),
    );
    h["wire_version"] = json!(1);
    failure(
        &send(&h, &[]),
        "unsupported_facade_version",
        Some("$.facade_version"),
    );
    for op in [
        "execute", "approve", "retry", "recover", "dispatch", "journal", "shell",
    ] {
        failure(
            &send(&header(op, &[]), &[]),
            "unsupported_operation",
            Some("$.operation"),
        );
    }
}
#[test]
fn params_roles_and_request_budget_are_checked_before_domain_validation() {
    for params in [
        json!({}),
        json!({"change_id":1}),
        json!({"change_id":"x","extra":true}),
    ] {
        let mut h = header("query_impact", &[]);
        h["params"] = params;
        failure(&send(&h, &[]), "invalid_header", Some("$.params"));
    }
    for names in [
        vec![],
        vec!["proposal", "snapshot"],
        vec!["proposal", "proposal", "context"],
        vec!["context", "snapshot", "proposal"],
        vec!["context", "snapshot", "proposal", "extra"],
    ] {
        let inputs: Vec<_> = names.into_iter().map(|n| (n, &b""[..])).collect();
        failure(
            &send(&header("prepare_story_review", &inputs), &[]),
            "invalid_buffers",
            Some("$.buffers"),
        );
    }
    let mut h = header("validate_plan", &[("document", b"")]);
    h["buffers"][0]["byte_length"] = json!(u32::MAX);
    failure(&send(&h, &[]), "input_limit_exceeded", None);
    for n in [REQUEST - 1, REQUEST, REQUEST + 1] {
        h["buffers"][0]["byte_length"] = json!(REQUEST);
        let size = n - 8 - serde_json::to_vec(&h).unwrap().len();
        h["buffers"][0]["byte_length"] = json!(size);
        assert_eq!(size + 8 + serde_json::to_vec(&h).unwrap().len(), n);
        if n > REQUEST {
            failure(&send(&h, &[]), "input_limit_exceeded", None)
        } else {
            let out = send(&h, &vec![0; size]);
            let (v, _) = unpack(&out);
            assert_eq!(v["status"], "domain_error");
            assert_eq!(v["domain_error"]["code"], "input.too_large");
        }
    }
}
#[test]
fn facade_owns_rejection_order_null_path_and_rich_error_bytes() {
    fn reject(op: &str, inputs: &[(&str, &[u8])], params: Value, e: sdk::SdkErrorV1) {
        let mut h = header(op, inputs);
        h["params"] = params;
        let raw = send(
            &h,
            &inputs
                .iter()
                .flat_map(|(_, b)| b.iter().copied())
                .collect::<Vec<_>>(),
        );
        let (v, b) = unpack(&raw);
        assert_eq!(v["status"], "domain_error");
        assert_eq!(
            v["domain_error"],
            json!({"code":e.code(),"path":e.path(),"details_encoding_error":null})
        );
        assert_eq!(b, vec![e.source_details_json().unwrap().as_slice()]);
    }
    for bytes in [
        &b"\xff"[..],
        b"{}",
        br#"{"schema_version":1,"schema_version":1}"#,
    ] {
        reject(
            "video_coverage",
            &[("coverage", bytes)],
            json!({}),
            sdk::video_coverage(bytes).unwrap_err(),
        );
        reject(
            "plan_story",
            &[("request", bytes)],
            json!({}),
            sdk::plan_story(bytes).unwrap_err(),
        );
    }
    let big = vec![0; 1_048_577];
    for id in ["bad/id", &"a".repeat(129)] {
        let err = sdk::query_impact(&big, id).unwrap_err();
        assert_eq!(err.path(), Some("$.change_id"));
        reject(
            "query_impact",
            &[("ledger", &big)],
            json!({"change_id":id}),
            err,
        );
    }
    let proposal = vec![0; 4_194_337];
    let bundle = vec![0; 4_292_673];
    reject(
        "prepare_story_review",
        &[
            ("proposal", &proposal),
            ("snapshot", &big),
            ("context", &big),
        ],
        json!({}),
        sdk::prepare_story_review(&proposal, &big, &big).unwrap_err(),
    );
    reject(
        "check_story_review",
        &[
            ("bundle", &bundle),
            ("proposal", &proposal),
            ("snapshot", &big),
            ("context", &big),
        ],
        json!({}),
        sdk::check_story_review(&bundle, &proposal, &big, &big).unwrap_err(),
    );
}
