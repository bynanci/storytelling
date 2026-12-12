// SPDX-License-Identifier: MIT
//! The bytes emitted by the draft helper must fit the receiving V1 command.
#![cfg(feature = "draft-video-input")]

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use storytelling_engine::MAX_INPUT_BYTES;

fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_storytelling"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty());
    output
}

fn inputs(v1_len: usize) -> (Vec<u8>, Vec<u8>) {
    let mut draft: Value = serde_json::from_slice(include_bytes!(
        "../../../tests/fixtures/n10-06a-draft/seconds-unresolved.draft.json"
    ))
    .unwrap();
    let mut v1: Value = serde_json::from_slice(include_bytes!(
        "../../../tests/fixtures/n10-06a-draft/seconds-unresolved.expected-v1.json"
    ))
    .unwrap();
    // This conversion expands enough to offset the draft wrapper.
    draft["coverage"]["mappings"][0]["source_range"]["start"] = json!("2.500001");
    v1["mappings"][0]["source_range"]["start"] =
        json!({"numerator":"2500001", "denominator":"1000000"});

    // Distribute padding across valid source units, away from the selected rows.
    let units = v1["narrative_document"]["units"].as_array_mut().unwrap();
    let first = units.len();
    const N: usize = 128;
    for i in 0..N {
        units.push(json!({"id":format!("pad-{i}"), "revision":1,
            "origin":"supplied_observation", "text":"", "based_on":[]}));
    }
    let padding = v1_len - serde_json::to_vec(&v1).unwrap().len();
    let units = v1["narrative_document"]["units"].as_array_mut().unwrap();
    for (i, unit) in units[first..].iter_mut().enumerate() {
        unit["text"] = json!("x".repeat(padding / N + usize::from(i < padding % N)));
    }
    draft["coverage"]["narrative_document"] = v1["narrative_document"].clone();
    let draft = serde_json::to_vec(&draft).unwrap();
    let expected = serde_json::to_vec(&v1).unwrap();
    assert!(draft.len() <= MAX_INPUT_BYTES);
    assert_eq!(expected.len(), v1_len);
    (draft, expected)
}

#[test]
fn emitted_v1_replays_at_the_inclusive_byte_limit() {
    for len in [MAX_INPUT_BYTES - 1, MAX_INPUT_BYTES] {
        let (draft, mut expected) = inputs(len);
        let emitted = run(&["draft-video-coverage-input", "-", "--emit-v1"], &draft);
        assert_eq!(emitted.status.code(), Some(0));
        let replay = run(&["render-video-coverage", "-"], &emitted.stdout);
        assert_eq!(
            replay.status.code(),
            Some(0),
            "{} emitted bytes, V1 returned {}",
            emitted.stdout.len(),
            String::from_utf8_lossy(&replay.stdout)
        );
        let result: Value = serde_json::from_slice(&replay.stdout).unwrap();
        assert_eq!(result["ready_for_planning"], false);
        assert_eq!(result["mappings"][1]["status"], "unresolved");
        if len < MAX_INPUT_BYTES {
            expected.push(b'\n');
        }
        assert!(emitted.stdout == expected);
    }
}

#[test]
fn over_budget_conversion_still_returns_the_v1_error() {
    let (draft, _) = inputs(MAX_INPUT_BYTES + 1);
    let emitted = run(&["draft-video-coverage-input", "-", "--emit-v1"], &draft);
    assert_eq!(emitted.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&emitted.stdout).unwrap(),
        json!({"error":{"stage":"v1","code":"input.too_large","path":null}})
    );
}

#[test]
fn closed_output_at_the_byte_limit_is_an_io_failure() {
    let (draft, _) = inputs(MAX_INPUT_BYTES);
    let mut child = Command::new(env!("CARGO_BIN_EXE_storytelling"))
        .args(["draft-video-coverage-input", "-", "--emit-v1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Close the read end before sending any input so the first write always fails.
    drop(child.stdout.take());
    child.stdin.take().unwrap().write_all(&draft).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stderr.is_empty());
}
