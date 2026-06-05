# task-dag Roadmap

<!-- task-dag:graph -->
```mermaid
graph LR
  P1_1["P1.1 Define ROADMAP.md format spec (tasks, deps, sta…"]:::done
  P1_2["P1.2 Write parser / serializer for the format"]:::done
  P1_3["P1.3 DAG engine: build graph, cycle detection, topol…"]:::done
  P1_4["P1.4 Status tracker: mark tasks pending / in-progres…"]:::done
  P1_5["P1.5 Next-task resolver: return all tasks whose depe…"]:::done
  P2_1["P2.1 `task-dag init` — scaffold a new ROADMAP.md"]:::pending
  P2_2["P2.2 `task-dag status` — pretty-print the DAG with c…"]:::done
  P2_3["P2.3 `task-dag next` — list tasks available to start…"]:::done
  P2_4["P2.4 `task-dag complete <id>` — mark a task done, pr…"]:::done
  P2_5["P2.5 `task-dag log <id> <message>` — append a timest…"]:::done
  P2_6["P2.6 `task-dag add` / `task-dag link` — add tasks an…"]:::pending
  P2_7["P2.7 `task-dag details <id>` - show details for a ta…"]:::pending
  P3_1["P3.1 Mermaid diagram generator from DAG data model"]:::done
  P3_2["P3.2 Node styling by status (colors / shapes for don…"]:::done
  P3_3["P3.3 Auto-embed generated diagrams into ROADMAP.md s…"]:::inprogress
  P4_1["P4.1 GitHub auth (token / OAuth) and API client setup"]:::pending
  P4_2["P4.2 Read ROADMAP.md directly from a remote GitHub r…"]:::pending
  P4_3["P4.3 Push status changes back to GitHub (commit or P…"]:::pending
  P4_4["P4.4 Link tasks to GitHub Issues: open issue on `sta…"]:::pending
  P4_5["P4.5 Link tasks to Pull Requests: reference task ID …"]:::pending
  P5_1["P5.1 BYOK config: store and resolve API key (env var…"]:::pending
  P5_2["P5.2 `task-dag suggest` — AI proposes new tasks and …"]:::pending
  P5_3["P5.3 `task-dag summarize <id>` — AI summarizes log e…"]:::pending
  P5_4["P5.4 `task-dag analyze` — AI flags potential missing…"]:::pending
  P5_5["P5.5 `task-dag changelog` — AI generates a human-rea…"]:::pending
  P1_1 --> P1_2
  P1_2 --> P1_3
  P1_3 --> P1_4
  P1_3 --> P1_5
  P1_4 --> P2_1
  P1_5 --> P2_1
  P2_1 --> P2_2
  P2_1 --> P2_3
  P2_1 --> P2_4
  P2_1 --> P2_5
  P2_1 --> P2_6
  P1_3 --> P3_1
  P3_1 --> P3_2
  P3_2 --> P3_3
  P2_4 --> P4_1
  P4_1 --> P4_2
  P4_1 --> P4_3
  P4_1 --> P4_4
  P4_4 --> P4_5
  P2_5 --> P5_1
  P5_1 --> P5_2
  P5_1 --> P5_3
  P5_1 --> P5_4
  P5_3 --> P5_5
  classDef pending fill:#3a3a3a,stroke:#666,color:#ddd;
  classDef inprogress fill:#b8860b,stroke:#daa520,color:#fff;
  classDef done fill:#1f7a3f,stroke:#2ea043,color:#fff;
  classDef blocked fill:#8b1a1a,stroke:#da3633,color:#fff;
```
<!-- /task-dag:graph -->

> **task-dag** is a tool for tracking work as a collection of directed acyclic graphs (DAGs). Each node is a task; edges encode dependencies. The tool tracks which tasks are done, derives what's available next, and lets you log progress notes before and after completion.
>
> This roadmap is itself a task-dag — each item has an id, status, and dependency list.

---

## Status Legend

| Symbol | Status |
|--------|--------|
| `[ ]` | Pending |
| `[~]` | In progress |
| `[x]` | Done |
| `[!]` | Blocked |

---

## Phase 1 — Core Data Model & Format

> Goal: define the on-disk format and the engine that powers everything else.

```mermaid
graph LR
  P1.1[Format Spec] --> P1.2[Parser]
  P1.2 --> P1.3[DAG Engine]
  P1.3 --> P1.4[Status Tracker]
  P1.3 --> P1.5[Next-task Resolver]
```

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| P1.1 | Define ROADMAP.md format spec (tasks, deps, status, log entries) | — | `[x]` |
| P1.2 | Write parser / serializer for the format | P1.1 | `[x]` |
| P1.3 | DAG engine: build graph, cycle detection, topological sort | P1.2 | `[x]` |
| P1.4 | Status tracker: mark tasks pending / in-progress / done / blocked | P1.3 | `[x]` |
| P1.5 | Next-task resolver: return all tasks whose dependencies are satisfied | P1.3 | `[x]` |

---

## Phase 2 — CLI

> Goal: a usable command-line interface for all core operations.

```mermaid
graph LR
  P1.4 & P1.5 --> P2.1[init]
  P2.1 --> P2.2[status]
  P2.1 --> P2.3[next]
  P2.1 --> P2.4[complete]
  P2.1 --> P2.5[log]
  P2.1 --> P2.6[add / link]
```

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| P2.1 | `task-dag init` — scaffold a new ROADMAP.md | P1.4, P1.5 | `[ ]` |
| P2.2 | `task-dag status` — pretty-print the DAG with current statuses | P2.1 | `[x]` |
| P2.3 | `task-dag next` — list tasks available to start right now | P2.1 | `[x]` |
| P2.4 | `task-dag complete <id>` — mark a task done, prompt for a closing note | P2.1 | `[x]` |
| P2.5 | `task-dag log <id> <message>` — append a timestamped progress note | P2.1 | `[x]` |
| P2.6 | `task-dag add` / `task-dag link` — add tasks and dependency edges interactively | P2.1 | `[ ]` |
| P2.7 | `task-dag details <id>` - show details for a task (including a separate longer description block) | | `[ ]` |

### P2.7 | Details Command
Would show all the details for a particular id - dependencies, count of transitive unresolved dependencies, children, count of descendants, along with current status, task, short name,
and, if a details section like this is around, its contents.

This is still part of P2.7 details. Where does short name come from? Maybe the table, or it could be in the heading (e.g. Details Command). If it could be in both (which makes sense
since you might want a short name without a description), I guess they must be required to match to avoid confusion.

---

## Phase 3 — Mermaid Visualization

> Goal: render any DAG as a Mermaid diagram that GitHub renders natively.

```mermaid
graph LR
  P1.3 --> P3.1[Mermaid Generator]
  P3.1 --> P3.2[Status Styling]
  P3.2 --> P3.3[Embed in ROADMAP.md]
```

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| P3.1 | Mermaid diagram generator from DAG data model | P1.3 | `[x]` |
| P3.2 | Node styling by status (colors / shapes for done / in-progress / blocked) | P3.1 | `[x]` |
| P3.3 | Auto-embed generated diagrams into ROADMAP.md sections on `status` / `complete` | P3.2 | `[~]` |

---

## Phase 4 — GitHub Integration

> Goal: read roadmaps from repos, link tasks to issues/PRs, and write back status updates.

```mermaid
graph LR
  P2.4 --> P4.1[GitHub Auth]
  P4.1 --> P4.2[Read Remote Roadmap]
  P4.1 --> P4.3[Push Status Updates]
  P4.1 --> P4.4[Issue Linking]
  P4.4 --> P4.5[PR Linking]
```

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| P4.1 | GitHub auth (token / OAuth) and API client setup | P2.4 | `[ ]` |
| P4.2 | Read ROADMAP.md directly from a remote GitHub repo | P4.1 | `[ ]` |
| P4.3 | Push status changes back to GitHub (commit or PR) | P4.1 | `[ ]` |
| P4.4 | Link tasks to GitHub Issues: open issue on `start`, close on `complete` | P4.1 | `[ ]` |
| P4.5 | Link tasks to Pull Requests: reference task ID in PR body / comments | P4.4 | `[ ]` |

---

## Phase 5 — BYOK AI Integration

> Goal: bring-your-own-key AI assistance for planning, summarizing, and suggesting work.

```mermaid
graph LR
  P2.5 --> P5.1[Key Config]
  P5.1 --> P5.2[Task Suggestion]
  P5.1 --> P5.3[Progress Summary]
  P5.1 --> P5.4[Dep Analysis]
  P5.3 --> P5.5[Changelog Gen]
```

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| P5.1 | BYOK config: store and resolve API key (env var / config file) | P2.5 | `[ ]` |
| P5.2 | `task-dag suggest` — AI proposes new tasks and dependency edges given current DAG | P5.1 | `[ ]` |
| P5.3 | `task-dag summarize <id>` — AI summarizes log entries for a task into a concise update | P5.1 | `[ ]` |
| P5.4 | `task-dag analyze` — AI flags potential missing dependencies or unreachable tasks | P5.1 | `[ ]` |
| P5.5 | `task-dag changelog` — AI generates a human-readable changelog from completed tasks and their logs | P5.3 | `[ ]` |

---

## Milestone Summary

```mermaid
graph LR
  M1[Phase 1\nData Model] --> M2[Phase 2\nCLI]
  M1 --> M3[Phase 3\nMermaid]
  M2 --> M4[Phase 4\nGitHub]
  M2 --> M5[Phase 5\nAI]
```

| Milestone | Description | Status |
|-----------|-------------|--------|
| Phase 1 | Core data model, parser, DAG engine | `[ ]` |
| Phase 2 | CLI — init, status, next, complete, log, add | `[ ]` |
| Phase 3 | Mermaid visualization | `[ ]` |
| Phase 4 | GitHub integration | `[ ]` |
| Phase 5 | BYOK AI assistance | `[ ]` |

---

## Log

_Progress notes will be appended here as work proceeds._
- 2026-05-31 03:00 P1.1: MVP: markdown-canonical format + parser/serializer, DAG engine, CLI (status/next/check/set/complete/log), mermaid generation+embed
