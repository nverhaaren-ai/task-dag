//! End-to-end CLI tests: run the built binary and check exit codes + file writes.

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_task-dag");

const GOOD: &str = "# T\n\n| ID | Task | Depends on | Status |\n|--|--|--|--|\n| a | first | \u{2014} | `[x]` |\n| b | second | a | `[ ]` |\n\n## Log\n\n_notes_\n";

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_file(contents: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("task-dag-cli-{}-{}.md", std::process::id(), n));
    std::fs::write(&path, contents).unwrap();
    path
}

fn run(file: &PathBuf, args: &[&str]) -> Output {
    Command::new(BIN)
        .arg("--file")
        .arg(file)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn check_ok_exits_zero() {
    let f = temp_file(GOOD);
    let out = run(&f, &["check"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("ok:"));
    std::fs::remove_file(&f).ok();
}

#[test]
fn check_cycle_exits_nonzero() {
    let f = temp_file(
        "# T\n\n| ID | Task | Depends on | Status |\n|--|--|--|--|\n| a | x | b | `[ ]` |\n| b | y | a | `[ ]` |\n",
    );
    let out = run(&f, &["check"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("cycle"));
    std::fs::remove_file(&f).ok();
}

#[test]
fn check_no_task_table_exits_nonzero() {
    let f = temp_file("# just prose\n\nnothing here\n");
    let out = run(&f, &["check"]);
    assert!(!out.status.success());
    std::fs::remove_file(&f).ok();
}

#[test]
fn set_writes_status_to_file() {
    let f = temp_file(GOOD);
    let out = run(&f, &["set", "b", "started"]);
    assert!(out.status.success());
    let after = std::fs::read_to_string(&f).unwrap();
    assert!(after.contains("| b | second | a | `[~]` |"));
    std::fs::remove_file(&f).ok();
}

#[test]
fn complete_already_done_does_not_edit_the_file() {
    let f = temp_file(GOOD);
    let before = std::fs::read_to_string(&f).unwrap();
    let out = run(&f, &["complete", "a"]); // `a` is already `[x]`
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("already done"));
    let after = std::fs::read_to_string(&f).unwrap();
    assert_eq!(before, after);
    std::fs::remove_file(&f).ok();
}

#[test]
fn unknown_task_exits_nonzero() {
    let f = temp_file(GOOD);
    let out = run(&f, &["set", "zzz", "done"]);
    assert!(!out.status.success());
    std::fs::remove_file(&f).ok();
}
