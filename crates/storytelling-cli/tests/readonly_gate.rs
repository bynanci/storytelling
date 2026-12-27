// SPDX-License-Identifier: MIT
//! The transport is explicit and never accepts a file path as a CLI argument.
use std::process::Command;

#[test]
fn readonly_command_requires_the_opt_in_feature_and_exact_argv() {
    let mut command = Command::new(env!("CARGO_BIN_EXE_storytelling"));
    command.arg("sdk-readonly-v1");
    if !cfg!(feature = "readonly-transport") {
        let result = command.output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(!result.stdout.starts_with(b"STRO"));
    }
    let result = command.arg("project.json").output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(!result.stdout.starts_with(b"STRO"));
}
