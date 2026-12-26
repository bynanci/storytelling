// SPDX-License-Identifier: MIT
//! Real process contract. Keep the input and golden bytes frozen at G2.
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
