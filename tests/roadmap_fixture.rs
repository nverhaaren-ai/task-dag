//! Integration tests.
//!
//! - Against the repo's own `ROADMAP.md` we assert only *stable* structural
//!   properties (counts, dependency wiring, validity, round-trip), since its
//!   task statuses change as work proceeds.
//! - Status-dependent *behavior* is tested against `fixtures/sample.md`, a small
//!   fixture with fixed statuses.

use task_dag::model::Status;
use task_dag::{Dag, edit, parse};

const ROADMAP: &str = include_str!("../ROADMAP.md");
const SAMPLE: &str = include_str!("fixtures/sample.md");

// ---- live ROADMAP.md: stable structural properties -------------------------

#[test]
fn roadmap_parses_all_phase_tasks_and_ignores_other_tables() {
    let doc = parse::parse(ROADMAP);
    // Phases: 5 + 6 + 3 + 5 + 5 = 24 task rows. The Status Legend and Milestone
    // Summary tables have different headers and are ignored.
    assert_eq!(doc.tasks.len(), 24, "unexpected task count");

    let p21 = doc.task("P2.1").expect("P2.1 present");
    let deps: Vec<&str> = p21.deps.iter().map(|d| d.as_str()).collect();
    assert_eq!(deps, ["P1.4", "P1.5"]);
}

#[test]
fn roadmap_no_op_serialize_is_byte_identical() {
    let doc = parse::parse(ROADMAP);
    assert_eq!(doc.source, ROADMAP);
}

#[test]
fn roadmap_validates_cleanly() {
    let doc = parse::parse(ROADMAP);
    assert_eq!(Dag::new(&doc.tasks).validate(), vec![]);
}

#[test]
fn roadmap_available_tasks_are_pending_with_satisfied_deps() {
    // Robust to status changes: whatever is "available" must be pending and have
    // every dependency done.
    let doc = parse::parse(ROADMAP);
    let dag = Dag::new(&doc.tasks);
    for t in dag.available() {
        assert_eq!(t.status, Status::Pending);
        assert!(dag.unmet_deps(t).is_empty());
    }
}

// ---- sample fixture: status-dependent behavior -----------------------------

#[test]
fn sample_parses_with_expected_deps() {
    let doc = parse::parse(SAMPLE);
    assert_eq!(doc.tasks.len(), 4);
    assert_eq!(doc.task("a").unwrap().status, Status::Done);
    let b_deps: Vec<&str> = doc
        .task("b")
        .unwrap()
        .deps
        .iter()
        .map(|d| d.as_str())
        .collect();
    assert_eq!(b_deps, ["a"]);
}

#[test]
fn sample_available_resolves_through_done_deps() {
    let doc = parse::parse(SAMPLE);
    let dag = Dag::new(&doc.tasks);
    // `a` is done, so `b` and `d` (both depend only on `a`) are available; `c`
    // waits on `b`.
    let avail: Vec<&str> = dag.available().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(avail, ["b", "d"]);
}

#[test]
fn sample_set_status_is_a_surgical_one_byte_edit() {
    let doc = parse::parse(SAMPLE);
    let updated = edit::set_status(&doc, "b", Status::Done).unwrap();

    assert_eq!(updated.len(), SAMPLE.len(), "edit changed length");
    let diffs = SAMPLE
        .bytes()
        .zip(updated.bytes())
        .filter(|(x, y)| x != y)
        .count();
    assert_eq!(diffs, 1, "expected exactly one byte to differ ([ ] -> [x])");

    let doc2 = parse::parse(&updated);
    assert_eq!(doc2.task("b").unwrap().status, Status::Done);
}

#[test]
fn sample_append_log_adds_one_line() {
    let doc = parse::parse(SAMPLE);
    let updated = edit::append_log(&doc, "2026-01-01 00:00 b: started");
    assert!(updated.contains("- 2026-01-01 00:00 b: started\n"));
    // Only an insertion: original content is preserved.
    assert!(updated.len() > SAMPLE.len());
    assert_eq!(parse::parse(&updated).tasks.len(), 4);
}
