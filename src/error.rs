use crate::model::TaskId;

/// Errors surfaced by the engine. Validation problems (`DuplicateId`,
/// `UnknownDep`, `Cycle`) are collected rather than short-circuited so the
/// `check` command can report them all at once.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("no task table found (expected a `| ID | Task | Depends on | Status |` table)")]
    NoTasks,

    #[error("duplicate task id `{0}`")]
    DuplicateId(TaskId),

    #[error("task `{task}` depends on unknown id `{dep}`")]
    UnknownDep { task: TaskId, dep: TaskId },

    #[error("dependency cycle: {0}")]
    Cycle(String),

    #[error("unknown task id `{0}`")]
    UnknownTask(TaskId),

    #[error(
        "unrecognized status `{0}` (use `[ ]`/`[~]`/`[x]`/`[!]` or pending/started/done/blocked)"
    )]
    BadStatus(String),
}
