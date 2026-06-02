//! Generate a Mermaid `graph LR` projection of the DAG.
//!
//! The output is a fenced ```` ```mermaid ... ``` ```` block. GitHub renders it
//! inline, so embedding it in the markdown file gives a visualization for free.

use std::collections::{HashMap, HashSet};

use crate::model::{Status, Task};

/// Produce the fenced mermaid block for `tasks`.
pub fn generate(tasks: &[Task]) -> String {
    let ids = node_ids(tasks);
    let mut out = String::from("```mermaid\ngraph LR\n");

    let mut emitted: HashSet<&str> = HashSet::new();
    for t in tasks {
        // A duplicate original id is a validation error; emit its node once.
        if !emitted.insert(t.id.as_str()) {
            continue;
        }
        let node = &ids[t.id.as_str()];
        let label = escape_label(&format!("{} {}", t.id, truncate(&t.label, 48)));
        out.push_str(&format!("  {node}[\"{label}\"]:::{}\n", class_of(t.status)));
    }

    for t in tasks {
        for d in &t.deps {
            if let (Some(from), Some(to)) = (ids.get(d.as_str()), ids.get(t.id.as_str())) {
                out.push_str(&format!("  {from} --> {to}\n"));
            }
        }
    }

    out.push_str("  classDef pending fill:#3a3a3a,stroke:#666,color:#ddd;\n");
    out.push_str("  classDef inprogress fill:#b8860b,stroke:#daa520,color:#fff;\n");
    out.push_str("  classDef done fill:#1f7a3f,stroke:#2ea043,color:#fff;\n");
    out.push_str("  classDef blocked fill:#8b1a1a,stroke:#da3633,color:#fff;\n");
    out.push_str("```");
    out
}

fn class_of(s: Status) -> &'static str {
    match s {
        Status::Pending => "pending",
        Status::InProgress => "inprogress",
        Status::Done => "done",
        Status::Blocked => "blocked",
    }
}

/// Build an injective map from each distinct task id to a unique Mermaid node
/// id. Sanitizing alone is not injective (`P1.1` and `P1-1` both → `P1_1`), so
/// collisions are disambiguated with a numeric suffix. The same map is used for
/// both node declarations and edges, keeping them consistent.
fn node_ids(tasks: &[Task]) -> HashMap<&str, String> {
    let mut map: HashMap<&str, String> = HashMap::new();
    let mut used: HashSet<String> = HashSet::new();
    for t in tasks {
        let id = t.id.as_str();
        if map.contains_key(id) {
            continue;
        }
        let base = {
            let s = sanitize(id);
            if s.is_empty() { "n".to_string() } else { s }
        };
        let mut candidate = base.clone();
        let mut k = 2;
        while used.contains(&candidate) {
            candidate = format!("{base}_{k}");
            k += 1;
        }
        used.insert(candidate.clone());
        map.insert(id, candidate);
    }
    map
}

/// Mermaid node ids must be simple identifiers, so map anything non-alphanumeric
/// (e.g. the `.` in `P1.1`) to `_`. Not injective on its own — see [`node_ids`].
fn sanitize(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

fn escape_label(s: &str) -> String {
    s.replace('"', "'").replace(['[', ']'], "")
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n.saturating_sub(1)).collect();
        t.push('\u{2026}');
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Status, Task, TaskId};

    fn task(id: &str, status: Status, deps: &[&str]) -> Task {
        Task {
            id: TaskId(id.to_string()),
            label: format!("do {id}"),
            deps: deps.iter().map(|d| TaskId(d.to_string())).collect(),
            status,
            line: 0,
            status_span: 0..0,
        }
    }

    #[test]
    fn renders_nodes_edges_and_classes() {
        let tasks = vec![
            task("P1.1", Status::Done, &[]),
            task("P1.2", Status::Pending, &["P1.1"]),
        ];
        let g = generate(&tasks);
        assert!(g.starts_with("```mermaid\ngraph LR\n"));
        assert!(g.contains("P1_1[\"P1.1 do P1.1\"]:::done"));
        assert!(g.contains("P1_1 --> P1_2"));
        assert!(g.contains("classDef done"));
        assert!(g.ends_with("```"));
    }

    #[test]
    fn distinct_ids_that_sanitize_alike_get_distinct_nodes() {
        // `x.1` and `x-1` both sanitize to `x_1`; they must not collide.
        let tasks = vec![
            task("x.1", Status::Pending, &[]),
            task("x-1", Status::Pending, &["x.1"]),
        ];
        let g = generate(&tasks);
        assert!(g.contains("x_1[\""), "first node present");
        assert!(g.contains("x_1_2[\""), "second node disambiguated");
        // Edge goes between the two distinct nodes, not a self-loop.
        assert!(g.contains("x_1 --> x_1_2"));
        assert!(!g.contains("x_1 --> x_1\n"));
    }
}
