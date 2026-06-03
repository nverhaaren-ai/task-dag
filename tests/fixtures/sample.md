# Sample task-dag

A small fixture with known, stable statuses for behavioral tests.

| ID | Task | Depends on | Status |
|----|------|-----------|--------|
| a | first thing | — | `[x]` |
| b | second thing | a | `[ ]` |
| c | third thing | b | `[ ]` |
| d | parallel thing | a | `[ ]` |

## Log

_notes go here_
