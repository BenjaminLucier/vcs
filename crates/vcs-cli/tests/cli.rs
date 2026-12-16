//! Tests for the `vcs` command line.

use std::process::Command;

fn vcs() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vcs"))
}

#[test]
fn prints_tagline() {
    let output = vcs().output().expect("run vcs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert_eq!(stdout.trim(), "Version control for the agent era.");
}

#[test]
fn version() {
    let output = vcs().arg("--version").output().expect("run vcs --version");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn help() {
    let output = vcs().arg("--help").output().expect("run vcs --help");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("utf-8 stdout");
    assert!(stdout.contains("Usage: vcs"));
}
