//! Surgical edits on the markdown source.
//!
//! Each function returns a new `String`; the input `Document` is untouched.
//! Edits only rewrite the recognized regions, so everything else is preserved
//! byte-for-byte.

use crate::Error;
use crate::model::{Document, Status};
use crate::parse::{GRAPH_CLOSE, GRAPH_OPEN};

/// Replace a task's status token. Tokens are all 3 bytes, so this is
/// length-preserving and never shifts other byte offsets.
pub fn set_status(doc: &Document, id: &str, status: Status) -> Result<String, Error> {
    let task = doc.task(id).ok_or_else(|| Error::UnknownTask(id.into()))?;
    let mut s = doc.source.clone();
    s.replace_range(task.status_span.clone(), status.token());
    Ok(s)
}

/// Append a `- {entry}` line to the `## Log` section, creating the section at
/// end-of-file if it does not exist.
pub fn append_log(doc: &Document, entry: &str) -> String {
    match &doc.log {
        Some(log) => {
            let at = log.append_at;
            let before = &doc.source[..at];
            let mut s = String::with_capacity(doc.source.len() + entry.len() + 4);
            s.push_str(before);
            if !before.is_empty() && !before.ends_with('\n') {
                s.push('\n');
            }
            s.push_str("- ");
            s.push_str(entry);
            s.push('\n');
            s.push_str(&doc.source[at..]);
            s
        }
        None => {
            let mut s = doc.source.clone();
            if !s.is_empty() && !s.ends_with('\n') {
                s.push('\n');
            }
            s.push_str("\n## Log\n\n- ");
            s.push_str(entry);
            s.push('\n');
            s
        }
    }
}

/// Replace (or insert) the tool-owned mermaid region. `block` is the full
/// fenced ```` ```mermaid ... ``` ```` text (without the comment markers).
pub fn set_graph(doc: &Document, block: &str) -> String {
    match &doc.graph {
        Some(g) => {
            let mut s = String::new();
            s.push_str(&doc.source[..g.content.start]);
            s.push('\n');
            s.push_str(block);
            s.push('\n');
            s.push_str(&doc.source[g.content.end..]);
            s
        }
        None => {
            let region = format!("{GRAPH_OPEN}\n{block}\n{GRAPH_CLOSE}");
            match first_h1_end(&doc.source) {
                Some(pos) => {
                    // Normalize spacing to exactly one blank line on each side.
                    let rest = doc.source[pos..].trim_start_matches('\n');
                    let mut s = String::new();
                    s.push_str(&doc.source[..pos]);
                    s.push_str("\n\n");
                    s.push_str(&region);
                    s.push_str("\n\n");
                    s.push_str(rest);
                    s
                }
                None => {
                    let mut s = String::new();
                    s.push_str(&region);
                    s.push_str("\n\n");
                    s.push_str(&doc.source);
                    s
                }
            }
        }
    }
}

/// Byte offset at the end of the first top-level (`# `) heading line.
fn first_h1_end(source: &str) -> Option<usize> {
    let mut off = 0usize;
    for raw in source.split_inclusive('\n') {
        let text = raw.trim_end_matches('\n').trim_end_matches('\r');
        if text.starts_with("# ") {
            return Some(off + text.len());
        }
        off += raw.len();
    }
    None
}
