//! Parse the canonical markdown format into a [`Document`].
//!
//! The parser recognizes exactly three things and ignores everything else:
//!   1. task tables — any markdown table whose header is
//!      `| ID | Task | Depends on | Status |`,
//!   2. a `## Log` section (for appending entries),
//!   3. a tool-owned mermaid region delimited by HTML comment markers.
//!
//! All other bytes are retained verbatim in [`Document::source`].

use crate::model::{Document, GraphRegion, LogSection, Status, Task, TaskId};

pub const GRAPH_OPEN: &str = "<!-- task-dag:graph -->";
pub const GRAPH_CLOSE: &str = "<!-- /task-dag:graph -->";

/// Parse `source` into a [`Document`]. Parsing never fails; structural problems
/// (duplicate ids, unknown deps, cycles) are reported separately by
/// [`crate::dag::Dag::validate`].
pub fn parse(source: &str) -> Document {
    let lines = line_table(source);
    let fenced = fence_mask(&lines);
    let tasks = parse_tasks(&lines, &fenced);
    let log = find_log(&lines, &fenced, source.len());
    let graph = find_graph(source);
    Document {
        source: source.to_string(),
        tasks,
        log,
        graph,
    }
}

/// `(byte_offset_of_line_start, line_text_without_newline)` for each line.
fn line_table(source: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut off = 0usize;
    for raw in source.split_inclusive('\n') {
        let text_len = raw.trim_end_matches('\n').trim_end_matches('\r').len();
        out.push((off, &raw[..text_len]));
        off += raw.len();
    }
    out
}

/// Marks lines that sit inside (or are the delimiters of) a fenced code block,
/// so that table/heading detection ignores fenced examples. Recognizes both
/// ```` ``` ```` and `~~~` fences; a fence closes only on its own delimiter char.
fn fence_mask(lines: &[(usize, &str)]) -> Vec<bool> {
    let mut mask = vec![false; lines.len()];
    let mut open: Option<char> = None;
    for (idx, (_, text)) in lines.iter().enumerate() {
        let t = text.trim_start();
        let fence_char = if t.starts_with("```") {
            Some('`')
        } else if t.starts_with("~~~") {
            Some('~')
        } else {
            None
        };
        match open {
            None => {
                if let Some(c) = fence_char {
                    open = Some(c);
                    mask[idx] = true;
                }
            }
            Some(c) => {
                mask[idx] = true; // inside the fence, including the closing line
                if fence_char == Some(c) {
                    open = None;
                }
            }
        }
    }
    mask
}

/// Byte ranges of the cells between consecutive `|` characters in a table row.
/// Returns `(offset_within_line, cell_text)` pairs.
fn cells_of(line: &str) -> Vec<(usize, &str)> {
    let pipes: Vec<usize> = line.match_indices('|').map(|(p, _)| p).collect();
    pipes
        .windows(2)
        .map(|w| (w[0] + 1, &line[w[0] + 1..w[1]]))
        .collect()
}

fn is_task_header(line: &str) -> bool {
    let cells = cells_of(line);
    let trimmed: Vec<&str> = cells.iter().map(|(_, c)| c.trim()).collect();
    trimmed == ["ID", "Task", "Depends on", "Status"]
}

fn is_separator(line: &str) -> bool {
    let cells = cells_of(line);
    !cells.is_empty()
        && cells.iter().all(|(_, c)| {
            let t = c.trim();
            !t.is_empty() && t.chars().all(|ch| ch == '-' || ch == ':')
        })
}

fn parse_tasks(lines: &[(usize, &str)], fenced: &[bool]) -> Vec<Task> {
    let mut tasks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        if !fenced[i] && is_task_header(lines[i].1) {
            let mut j = i + 1;
            // A real task table has a separator row immediately after the header.
            if j < lines.len() && is_separator(lines[j].1) {
                j += 1;
                while j < lines.len() && lines[j].1.trim_start().starts_with('|') {
                    if let Some(task) = parse_row(lines[j].0, lines[j].1, j) {
                        tasks.push(task);
                    }
                    j += 1;
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    tasks
}

fn parse_row(line_start: usize, line: &str, line_no: usize) -> Option<Task> {
    let cells = cells_of(line);
    if cells.len() < 4 {
        return None;
    }
    let id = cells[0].1.trim();
    if id.is_empty() {
        return None;
    }
    let label = cells[1].1.trim().to_string();
    let deps = parse_deps(cells[2].1);
    let (status_off, status_cell) = cells[3];
    let status = Status::from_cell(status_cell)?;

    // Byte range of the `[..]` token itself (inside any backticks), so the edit
    // targets the 3-byte status token and leaves surrounding markup intact.
    let lb = status_cell.find('[')?;
    let rb = status_cell[lb..].find(']')? + lb;
    let span_start = line_start + status_off + lb;

    Some(Task {
        id: TaskId(id.to_string()),
        label,
        deps,
        status,
        line: line_no,
        status_span: span_start..(span_start + (rb - lb + 1)),
    })
}

fn parse_deps(cell: &str) -> Vec<TaskId> {
    cell.split([',', ';'])
        .flat_map(str::split_whitespace)
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "-" && *t != "\u{2014}" && *t != "\u{2013}")
        .map(|t| TaskId(t.to_string()))
        .collect()
}

fn find_log(lines: &[(usize, &str)], fenced: &[bool], source_len: usize) -> Option<LogSection> {
    let h = (0..lines.len())
        .find(|&k| !fenced[k] && lines[k].1.trim().eq_ignore_ascii_case("## Log"))?;

    // The section runs until the next (non-fenced) heading or EOF.
    let end_line = ((h + 1)..lines.len())
        .find(|&k| !fenced[k] && lines[k].1.trim_start().starts_with('#'))
        .unwrap_or(lines.len());

    // Insert after the last non-blank line in the section (default: the heading).
    let last_content = lines[h + 1..end_line]
        .iter()
        .rposition(|(_, t)| !t.trim().is_empty())
        .map_or(h, |rel| h + 1 + rel);
    let append_at = if last_content + 1 < lines.len() {
        lines[last_content + 1].0
    } else {
        source_len
    };
    Some(LogSection { append_at })
}

fn find_graph(source: &str) -> Option<GraphRegion> {
    let open = source.find(GRAPH_OPEN)?;
    let after_open = open + GRAPH_OPEN.len();
    let close_rel = source[after_open..].find(GRAPH_CLOSE)?;
    let close = after_open + close_rel;
    Some(GraphRegion {
        content: after_open..close,
    })
}
