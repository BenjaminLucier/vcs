//! Tests for the `vcs` command line.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

/// A temporary directory that removes itself when dropped.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("vcs-cli-test-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create tempdir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn vcs() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vcs"))
}

fn vcs_in(dir: &TempDir, args: &[&str]) -> Output {
    vcs()
        .current_dir(dir.path())
        .args(args)
        .output()
        .expect("run vcs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("utf-8 stdout")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("utf-8 stderr")
}

fn json(output: &Output) -> Value {
    serde_json::from_str(&stdout(output)).expect("JSON stdout")
}

fn init(dir: &TempDir) {
    let output = vcs_in(dir, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn prints_tagline() {
    let output = vcs().output().expect("run vcs");
    assert!(output.status.success());
    assert_eq!(stdout(&output).trim(), "Version control for the agent era.");
}

#[test]
fn version() {
    let output = vcs().arg("--version").output().expect("run vcs --version");
    assert!(output.status.success());
    let stdout = stdout(&output);
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn help() {
    let output = vcs().arg("--help").output().expect("run vcs --help");
    assert!(output.status.success());
    let stdout = stdout(&output);
    assert!(stdout.contains("Usage: vcs"));
    assert!(stdout.contains("commit"));
    assert!(stdout.contains("init"));
    assert!(stdout.contains("log"));
    assert!(stdout.contains("status"));
}

#[test]
fn init_creates_repository() {
    let dir = TempDir::new();
    let output = vcs_in(&dir, &["init"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Initialized empty vcs repository"));
    assert!(dir.path().join(".vcs/objects").is_dir());
}

#[test]
fn status_is_clean_in_an_empty_repository() {
    let dir = TempDir::new();
    init(&dir);
    let output = vcs_in(&dir, &["status"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).trim(), "✓ clean");
}

#[test]
fn commit_status_and_log_round_trip() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path().join("src")).expect("src");
    fs::write(dir.path().join("src/main.rs"), b"fn main() {}").expect("main");
    fs::write(
        dir.path().join("src/lib.rs"),
        b"pub fn answer() -> u32 { 42 }",
    )
    .expect("lib");
    init(&dir);

    let output = vcs_in(&dir, &["commit", "-m", "add the first files"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let commit_stdout = stdout(&output);
    assert!(commit_stdout.contains("✓"));
    assert!(commit_stdout.contains("add the first files"));
    assert!(commit_stdout.contains("2 files"));

    let output = vcs_in(&dir, &["status"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).trim(), "✓ clean");

    fs::write(dir.path().join("src/main.rs"), b"fn main() { println!(); }").expect("edit main");
    fs::write(dir.path().join("README.md"), b"# vcs").expect("readme");
    fs::remove_file(dir.path().join("src/lib.rs")).expect("remove lib");

    let output = vcs_in(&dir, &["status"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let status_stdout = stdout(&output);
    assert!(status_stdout.contains("A README.md"));
    assert!(status_stdout.contains("D src/lib.rs"));
    assert!(status_stdout.contains("M src/main.rs"));

    let output = vcs_in(&dir, &["status", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let changes = json(&output);
    let changes = changes.as_array().expect("JSON array");
    assert_eq!(changes.len(), 3);
    assert_eq!(changes[0]["change"], "added");
    assert_eq!(changes[0]["path"], "README.md");
    assert_eq!(changes[1]["change"], "removed");
    assert_eq!(changes[1]["path"], "src/lib.rs");
    assert_eq!(changes[2]["change"], "modified");
    assert_eq!(changes[2]["path"], "src/main.rs");

    let output = vcs_in(
        &dir,
        &[
            "commit",
            "-m",
            "second change",
            "--intent",
            "task-42",
            "--json",
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let revision = json(&output);
    assert_eq!(revision["trace"]["summary"], "second change");
    assert_eq!(revision["trace"]["intent"], "task-42");
    assert_eq!(revision["change_id"].as_str().map(str::len), Some(26));
    assert_eq!(revision["hash"].as_str().map(str::len), Some(64));
    assert_eq!(revision["manifest"].as_str().map(str::len), Some(64));
    assert!(revision["parent"].is_string());

    let output = vcs_in(&dir, &["log"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let log = stdout(&output);
    let head = revision["hash"].as_str().expect("hash");
    assert!(log.contains(&head[..12]), "log shows short hashes");
    let second = log.find("second change").expect("second in log");
    let first = log.find("add the first files").expect("first in log");
    assert!(second < first);

    let output = vcs_in(&dir, &["log", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let revisions = json(&output);
    let revisions = revisions.as_array().expect("JSON array");
    assert_eq!(revisions.len(), 2);
    assert_eq!(revisions[0]["trace"]["intent"], "task-42");
    assert_eq!(revisions[1]["parent"], Value::Null);
    assert_eq!(revisions[0]["hash"], revision["hash"]);
    assert_eq!(revisions[0]["parent"], revisions[1]["hash"]);
    assert_ne!(revisions[0]["change_id"], revisions[1]["change_id"]);
}

#[test]
fn log_is_empty_before_the_first_commit() {
    let dir = TempDir::new();
    init(&dir);
    let output = vcs_in(&dir, &["log"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output).trim(), "no revisions yet");

    let output = vcs_in(&dir, &["log", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(json(&output), Value::Array(Vec::new()));
}

#[test]
fn commands_run_from_a_nested_directory() {
    let dir = TempDir::new();
    fs::write(dir.path().join("a.txt"), b"a").expect("write");
    init(&dir);
    let nested = dir.path().join("one/two");
    fs::create_dir_all(&nested).expect("nested");
    let output = vcs()
        .current_dir(&nested)
        .args(["commit", "-m", "from nested"])
        .output()
        .expect("run vcs");
    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn commands_report_missing_repository() {
    let dir = TempDir::new();
    let output = vcs_in(&dir, &["status"]);
    assert!(!output.status.success());
    let stderr = stderr(&output);
    assert!(stderr.contains("error:"));
    assert!(stderr.contains("not a vcs repository"));
    assert_eq!(stdout(&output), "");
}

#[test]
fn path_argument_is_used_for_init() {
    let dir = TempDir::new();
    let root = dir.path().join("project");
    let output = vcs_in(&dir, &["init", "project"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(is_repository(&root));
}

fn is_repository(root: &Path) -> bool {
    root.join(".vcs/objects").is_dir()
}
