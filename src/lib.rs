//! task-dag core engine.
//!
//! This library is intentionally **pure**: no filesystem, no clock, no CLI. The
//! markdown document is the source of truth, and every operation here takes and
//! returns `&str`/`String`. That keeps the engine portable — the same code can
//! later be compiled to WebAssembly for an in-browser viewer with no rewrite.
//!
//! All IO and time-of-day handling lives in the `task-dag` binary (`main.rs`).

pub mod dag;
pub mod edit;
pub mod error;
pub mod mermaid;
pub mod model;
pub mod parse;

pub use dag::Dag;
pub use error::Error;
pub use model::{Document, Status, Task, TaskId};
