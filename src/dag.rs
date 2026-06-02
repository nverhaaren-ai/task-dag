//! Dependency-graph queries over a slice of parsed [`Task`]s.

use std::collections::{HashMap, HashSet};

use crate::Error;
use crate::model::{Status, Task};

// DFS coloring for cycle detection.
const WHITE: u8 = 0;
const GRAY: u8 = 1;
const BLACK: u8 = 2;

/// A read-only view over tasks with an id index for graph queries.
pub struct Dag<'a> {
    tasks: &'a [Task],
    index: HashMap<&'a str, usize>,
}

impl<'a> Dag<'a> {
    pub fn new(tasks: &'a [Task]) -> Self {
        let mut index = HashMap::new();
        for (i, t) in tasks.iter().enumerate() {
            // First occurrence wins; duplicates are reported by `validate`.
            index.entry(t.id.as_str()).or_insert(i);
        }
        Dag { tasks, index }
    }

    pub fn tasks(&self) -> &[Task] {
        self.tasks
    }

    /// All structural problems, in a stable order: duplicate ids, unknown
    /// dependencies, then a cycle (if any).
    pub fn validate(&self) -> Vec<Error> {
        let mut errors = Vec::new();

        let mut seen = HashSet::new();
        for t in self.tasks {
            if !seen.insert(t.id.as_str()) {
                errors.push(Error::DuplicateId(t.id.clone()));
            }
        }

        for t in self.tasks {
            for d in &t.deps {
                if !self.index.contains_key(d.as_str()) {
                    errors.push(Error::UnknownDep {
                        task: t.id.clone(),
                        dep: d.clone(),
                    });
                }
            }
        }

        if let Some(cycle) = self.find_cycle() {
            errors.push(Error::Cycle(cycle.join(" -> ")));
        }

        errors
    }

    /// Tasks that can be started now: pending, with every known dependency done.
    /// A task with an unknown dependency is treated as not available.
    pub fn available(&self) -> Vec<&'a Task> {
        self.tasks
            .iter()
            .filter(|t| t.status == Status::Pending && self.deps_satisfied(t))
            .collect()
    }

    /// Dependencies of `task` that are not yet done (or are unknown).
    pub fn unmet_deps<'t>(&self, task: &'t Task) -> Vec<&'t str> {
        task.deps
            .iter()
            .filter(|d| match self.index.get(d.as_str()) {
                Some(&i) => self.tasks[i].status != Status::Done,
                None => true,
            })
            .map(|d| d.as_str())
            .collect()
    }

    /// Topological order of task ids (dependencies first). `Err` if a cycle
    /// makes a total order impossible.
    pub fn topo_order(&self) -> Result<Vec<&'a str>, Error> {
        let n = self.tasks.len();
        let mut indegree = vec![0usize; n];
        let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, t) in self.tasks.iter().enumerate() {
            for d in &t.deps {
                if let Some(&j) = self.index.get(d.as_str()) {
                    dependents[j].push(i);
                    indegree[i] += 1;
                }
            }
        }
        let mut queue: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        let mut head = 0;
        while head < queue.len() {
            let u = queue[head];
            head += 1;
            order.push(self.tasks[u].id.as_str());
            for &v in &dependents[u] {
                indegree[v] -= 1;
                if indegree[v] == 0 {
                    queue.push(v);
                }
            }
        }
        if order.len() == n {
            Ok(order)
        } else {
            Err(Error::Cycle(
                self.find_cycle().unwrap_or_default().join(" -> "),
            ))
        }
    }

    fn deps_satisfied(&self, task: &Task) -> bool {
        task.deps.iter().all(|d| {
            self.index
                .get(d.as_str())
                .is_some_and(|&i| self.tasks[i].status == Status::Done)
        })
    }

    /// Returns one cycle as a list of ids if the dependency graph has one.
    ///
    /// Iterative DFS (explicit stack) so it cannot overflow the call stack on a
    /// long dependency chain. Each stack frame is `(node, next_dep_index)`.
    fn find_cycle(&self) -> Option<Vec<String>> {
        let n = self.tasks.len();
        let mut color = vec![WHITE; n];
        for start in 0..n {
            if color[start] != WHITE {
                continue;
            }
            let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
            let mut path: Vec<usize> = vec![start];
            color[start] = GRAY;
            while let Some(&(u, k)) = stack.last() {
                // Advance to the next dependency of `u` that names a known task.
                let deps = &self.tasks[u].deps;
                let mut next = None;
                let mut ki = k;
                while ki < deps.len() {
                    let edge = self.index.get(deps[ki].as_str()).copied();
                    ki += 1;
                    if let Some(v) = edge {
                        next = Some(v);
                        break;
                    }
                }
                stack.last_mut().unwrap().1 = ki;

                match next {
                    Some(v) => match color[v] {
                        GRAY => {
                            // Back edge: extract the cycle from the current path.
                            let pos = path.iter().position(|&x| x == v).unwrap();
                            let mut cyc = path[pos..].to_vec();
                            cyc.push(v);
                            return Some(
                                cyc.iter().map(|&i| self.tasks[i].id.to_string()).collect(),
                            );
                        }
                        WHITE => {
                            color[v] = GRAY;
                            path.push(v);
                            stack.push((v, 0));
                        }
                        _ => {}
                    },
                    None => {
                        color[u] = BLACK;
                        path.pop();
                        stack.pop();
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Status, Task, TaskId};

    fn task(id: &str, status: Status, deps: &[&str]) -> Task {
        Task {
            id: TaskId(id.to_string()),
            label: id.to_string(),
            deps: deps.iter().map(|d| TaskId(d.to_string())).collect(),
            status,
            line: 0,
            status_span: 0..0,
        }
    }

    #[test]
    fn available_respects_deps() {
        let tasks = vec![
            task("a", Status::Done, &[]),
            task("b", Status::Pending, &["a"]),
            task("c", Status::Pending, &["b"]),
        ];
        let dag = Dag::new(&tasks);
        let avail: Vec<_> = dag.available().iter().map(|t| t.id.as_str()).collect();
        assert_eq!(avail, ["b"]);
    }

    #[test]
    fn detects_cycle() {
        let tasks = vec![
            task("a", Status::Pending, &["b"]),
            task("b", Status::Pending, &["a"]),
        ];
        let dag = Dag::new(&tasks);
        assert!(dag.validate().iter().any(|e| matches!(e, Error::Cycle(_))));
        assert!(dag.topo_order().is_err());
    }

    #[test]
    fn reports_unknown_and_duplicate() {
        let tasks = vec![
            task("a", Status::Pending, &["z"]),
            task("a", Status::Pending, &[]),
        ];
        let dag = Dag::new(&tasks);
        let errs = dag.validate();
        assert!(errs.iter().any(|e| matches!(e, Error::DuplicateId(_))));
        assert!(errs.iter().any(|e| matches!(e, Error::UnknownDep { .. })));
    }

    #[test]
    fn topo_orders_dependencies_first() {
        let tasks = vec![
            task("c", Status::Pending, &["a", "b"]),
            task("a", Status::Pending, &[]),
            task("b", Status::Pending, &["a"]),
        ];
        let dag = Dag::new(&tasks);
        let order = dag.topo_order().unwrap();
        let pos = |id: &str| order.iter().position(|x| *x == id).unwrap();
        assert!(pos("a") < pos("b"));
        assert!(pos("b") < pos("c"));
    }

    #[test]
    fn deep_chain_does_not_overflow() {
        // A long linear chain would overflow a recursive cycle check; the
        // iterative one must handle it (and report no cycle).
        let n = 100_000;
        let tasks: Vec<Task> = (0..n)
            .map(|i| Task {
                id: TaskId(format!("t{i}")),
                label: String::new(),
                deps: if i == 0 {
                    vec![]
                } else {
                    vec![TaskId(format!("t{}", i - 1))]
                },
                status: Status::Pending,
                line: 0,
                status_span: 0..0,
            })
            .collect();
        let dag = Dag::new(&tasks);
        assert!(dag.validate().is_empty());
        assert!(dag.topo_order().is_ok());
    }
}
