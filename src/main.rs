//! `task-dag` command-line interface.
//!
//! This is the only place with side effects: filesystem reads/writes and the
//! system clock. Everything else lives in the pure `task_dag` library.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use task_dag::model::{Document, Status};
use task_dag::{Dag, edit, mermaid, parse};

#[derive(Parser)]
#[command(
    name = "task-dag",
    version,
    about = "Track tasks with interleaving dependencies"
)]
struct Cli {
    /// Path to the task-dag markdown file.
    #[arg(long, short, global = true, default_value = "ROADMAP.md")]
    file: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print all tasks with their status.
    Status,
    /// List tasks available to start now.
    Next,
    /// Validate the DAG (cycles, unknown deps, duplicate ids).
    Check,
    /// Set a task's status (token like `[~]` or word like `started`).
    Set { id: String, status: String },
    /// Mark a task done and append a log note.
    Complete {
        id: String,
        #[arg(short, long)]
        message: Option<String>,
    },
    /// Append a timestamped note to a task's log.
    Log {
        id: String,
        /// The note (remaining words are joined with spaces).
        #[arg(trailing_var_arg = true, required = true)]
        message: Vec<String>,
    },
    /// Generate the Mermaid diagram (use `--embed` to write it into the file).
    Mermaid {
        #[arg(long)]
        embed: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

type AnyError = Box<dyn std::error::Error>;

fn run(cli: &Cli) -> Result<ExitCode, AnyError> {
    let source = std::fs::read_to_string(&cli.file)
        .map_err(|e| format!("cannot read {}: {e}", cli.file.display()))?;
    let doc = parse::parse(&source);

    match &cli.command {
        Command::Status => {
            cmd_status(&doc);
            Ok(ExitCode::SUCCESS)
        }
        Command::Next => {
            cmd_next(&doc);
            Ok(ExitCode::SUCCESS)
        }
        Command::Check => Ok(cmd_check(&doc)),
        Command::Set { id, status } => {
            let st = Status::parse_arg(status)
                .ok_or_else(|| format!("unrecognized status `{status}`"))?;
            let updated = edit::set_status(&doc, id, st)?;
            std::fs::write(&cli.file, updated)?;
            println!("{id} -> {} {}", st.symbol(), st.label());
            Ok(ExitCode::SUCCESS)
        }
        Command::Complete { id, message } => {
            let task = doc
                .task(id)
                .ok_or_else(|| format!("unknown task id `{id}`"))?;
            if task.status == Status::Done {
                println!("{id} is already done");
                return Ok(ExitCode::SUCCESS);
            }
            // Two surgical edits: flip status, then append a log line. Status
            // edits are length-preserving, so we re-parse the intermediate text
            // to get a valid log offset before appending.
            let after_status = edit::set_status(&doc, id, Status::Done)?;
            let doc2 = parse::parse(&after_status);
            let note = message.clone().unwrap_or_else(|| "completed".to_string());
            let entry = format!("{} {id}: {note}", now_timestamp());
            let updated = edit::append_log(&doc2, &entry);
            std::fs::write(&cli.file, updated)?;
            println!("completed {id}");
            Ok(ExitCode::SUCCESS)
        }
        Command::Log { id, message } => {
            if doc.task(id).is_none() {
                return Err(format!("unknown task id `{id}`").into());
            }
            let entry = format!("{} {id}: {}", now_timestamp(), message.join(" "));
            let updated = edit::append_log(&doc, &entry);
            std::fs::write(&cli.file, updated)?;
            println!("logged note for {id}");
            Ok(ExitCode::SUCCESS)
        }
        Command::Mermaid { embed } => {
            let block = mermaid::generate(&doc.tasks);
            if *embed {
                let updated = edit::set_graph(&doc, &block);
                std::fs::write(&cli.file, updated)?;
                eprintln!("embedded mermaid graph ({} tasks)", doc.tasks.len());
            } else {
                println!("{block}");
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn cmd_status(doc: &Document) {
    if doc.tasks.is_empty() {
        println!("no tasks found");
        return;
    }
    let dag = Dag::new(&doc.tasks);
    let (mut p, mut ip, mut dn, mut bl) = (0, 0, 0, 0);
    for t in &doc.tasks {
        match t.status {
            Status::Pending => p += 1,
            Status::InProgress => ip += 1,
            Status::Done => dn += 1,
            Status::Blocked => bl += 1,
        }
        let deps = if t.deps.is_empty() {
            String::new()
        } else {
            let unmet = dag.unmet_deps(t);
            let waiting = if unmet.is_empty() || t.status == Status::Done {
                String::new()
            } else {
                format!(" [waiting on {}]", unmet.join(", "))
            };
            format!(
                "  (deps: {}){waiting}",
                t.deps
                    .iter()
                    .map(|d| d.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        println!("{} {:<8} {}{}", t.status.symbol(), t.id, t.label, deps);
    }
    println!();
    println!(
        "{} tasks: {dn} done, {ip} in progress, {p} pending, {bl} blocked",
        doc.tasks.len()
    );
    let avail = dag.available();
    if !avail.is_empty() {
        println!(
            "available now: {}",
            avail
                .iter()
                .map(|t| t.id.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

fn cmd_next(doc: &Document) {
    let dag = Dag::new(&doc.tasks);
    let avail = dag.available();
    if avail.is_empty() {
        println!("nothing available to start");
        return;
    }
    for t in avail {
        println!("{:<8} {}", t.id, t.label);
    }
}

fn cmd_check(doc: &Document) -> ExitCode {
    if doc.tasks.is_empty() {
        eprintln!("error: no task table found");
        return ExitCode::FAILURE;
    }
    let dag = Dag::new(&doc.tasks);
    let errors = dag.validate();
    if errors.is_empty() {
        println!("ok: {} tasks, no problems", doc.tasks.len());
        ExitCode::SUCCESS
    } else {
        for e in &errors {
            eprintln!("- {e}");
        }
        ExitCode::FAILURE
    }
}

/// Current UTC time formatted as `YYYY-MM-DD HH:MM`. Implemented without a
/// date crate so the binary stays dependency-light.
fn now_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let (h, m) = (tod / 3600, (tod % 3600) / 60);
    let (y, mo, d) = civil_from_days(days);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}")
}

/// Convert days-since-epoch to `(year, month, day)` (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::civil_from_days;

    #[test]
    fn civil_from_days_known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1)); // epoch
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29)); // leap day
        assert_eq!(civil_from_days(20_454), (2026, 1, 1));
    }
}
