//! Core data types: task identifiers, statuses, tasks, and the parsed document.

use std::fmt;
use std::ops::Range;

/// A task identifier such as `P1.2`. Unique across the whole document.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(pub String);

impl TaskId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for TaskId {
    fn from(s: &str) -> Self {
        TaskId(s.to_string())
    }
}

/// Task status, mirroring the markdown checkbox tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,    // [ ]
    InProgress, // [~]
    Done,       // [x]
    Blocked,    // [!]
}

impl Status {
    /// Parse a full status cell, e.g. `"[ ]"`, `" [x] "`, or backtick-wrapped
    /// `` "`[ ]`" `` as the canonical `ROADMAP.md` uses.
    pub fn from_cell(s: &str) -> Option<Status> {
        match s.trim().trim_matches('`').trim() {
            "[ ]" => Some(Status::Pending),
            "[~]" => Some(Status::InProgress),
            "[x]" | "[X]" => Some(Status::Done),
            "[!]" => Some(Status::Blocked),
            _ => None,
        }
    }

    /// Parse a CLI argument: either a token (`[~]`) or a word (`started`).
    pub fn parse_arg(s: &str) -> Option<Status> {
        if let Some(st) = Self::from_cell(s) {
            return Some(st);
        }
        match s.trim().to_ascii_lowercase().as_str() {
            "pending" | "todo" | "p" => Some(Status::Pending),
            "in-progress" | "in_progress" | "inprogress" | "started" | "start" | "wip"
            | "doing" => Some(Status::InProgress),
            "done" | "complete" | "completed" | "x" => Some(Status::Done),
            "blocked" | "block" | "b" => Some(Status::Blocked),
            _ => None,
        }
    }

    /// The 3-byte markdown token. All tokens are exactly 3 bytes, which makes
    /// status edits length-preserving (no byte offsets shift).
    pub fn token(self) -> &'static str {
        match self {
            Status::Pending => "[ ]",
            Status::InProgress => "[~]",
            Status::Done => "[x]",
            Status::Blocked => "[!]",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Pending => "pending",
            Status::InProgress => "in progress",
            Status::Done => "done",
            Status::Blocked => "blocked",
        }
    }

    /// A single-character glyph for terminal output.
    pub fn symbol(self) -> &'static str {
        match self {
            Status::Pending => "○",
            Status::InProgress => "◐",
            Status::Done => "●",
            Status::Blocked => "✗",
        }
    }
}

/// One task, parsed from a table row, with enough span info to edit it in place.
#[derive(Debug, Clone)]
pub struct Task {
    pub id: TaskId,
    pub label: String,
    pub deps: Vec<TaskId>,
    pub status: Status,
    /// 0-based line number of this task's row in the source.
    pub line: usize,
    /// Byte range of the status token (e.g. `[ ]`) within the source.
    pub status_span: Range<usize>,
}

/// Location of the `## Log` section, used to append entries.
#[derive(Debug, Clone)]
pub struct LogSection {
    /// Byte offset at which a new log line should be inserted (end of section).
    pub append_at: usize,
}

/// The tool-owned mermaid region, delimited by
/// `<!-- task-dag:graph -->` ... `<!-- /task-dag:graph -->`.
#[derive(Debug, Clone)]
pub struct GraphRegion {
    /// Byte range of the content between the markers (the part the tool owns).
    pub content: Range<usize>,
}

/// A parsed task-dag document. `source` is retained verbatim so that all edits
/// are surgical and everything outside the recognized regions round-trips
/// byte-for-byte.
#[derive(Debug, Clone)]
pub struct Document {
    pub source: String,
    pub tasks: Vec<Task>,
    pub log: Option<LogSection>,
    pub graph: Option<GraphRegion>,
}

impl Document {
    pub fn task(&self, id: &str) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id.as_str() == id)
    }
}
