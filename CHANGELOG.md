# Changelog

## 0.2.0 - Dev

- Multi-session TUI tabs with parked screen state; switch via `Ctrl+Tab` / `Ctrl+Shift+Tab`; new tab with `Ctrl+T` or `/tab`.
- Parallel agents on one project: isolated `Job` + `session_id` per tab; background tabs keep running.
- While the agent is busy: `Enter` steers the current turn, `Alt+Enter` queues a pending prompt.
- Git worktrees in the project picker (`->`): open, create (`+` / `Ctrl+N`), remove (`Del`).
- Analysis graph no longer uses heuristic/`graph.json`; query helpers live in `code_graph` over `GraphStore`.
- Saving a chat session no longer flips the workspace `active_id`, reducing races across tabs.
- Self-update: `haratsan version` / `haratsan update` (+ `--check` / `--force`); TUI `/version` and `/update`; soft notice when a newer GitHub release is available.

## v0.1.0 - 2026-12-06

- Initial release.
