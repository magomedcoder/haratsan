# Changelog

## v0.2.0 - 2026-12-09

- Multi-session TUI tabs with parked screen state; switch via `Ctrl+Tab` / `Ctrl+Shift+Tab`; new tab with `Ctrl+T` or `/tab`.
- Parallel agents on one project: isolated `Job` + `session_id` per tab; background tabs keep running.
- While the agent is busy: `Enter` steers the current turn, `Alt+Enter` queues a pending prompt.
- Git worktrees in the project picker (`->`): open, create (`+` / `Ctrl+N`), remove (`Del`).
- Analysis graph no longer uses heuristic/`graph.json`; query helpers live in `code_graph` over `GraphStore`.
- Saving a chat session no longer flips the workspace `active_id`, reducing races across tabs.
- Self-update: `haratsan version` / `haratsan update` (+ `--check` / `--force`); TUI `/version` and `/update`; soft notice when a newer GitHub release is available.
- LLM streaming no longer dies on the total HTTP timeout; connect/idle limits + automatic reconnect on transient network/stream errors.
- Mode-scoped tool packs (`coding` vs `tests`); system prompt lists only registered tools; parallel read-only tool batches.
- Shared tests run state (`.haratsan/tests_run.json`) between `/tests` overlay and domain tools; failed `run_tests` seeds `last_repair.json`.
- MCP stdio transport (`command`/`args`) with durable sessions; LLM provider failover on transient errors; structured memory in session compaction.
- AST chunking (`haratsan-analysis::chunking`): tree-sitter spans (function/method/class/module/block), boundary overlap (docs/attrs + context lines), lexical `fallback` windows; shared `AstChunk` / `ChunkStore` for embeddings and later lexical/retrieval.
- Unified `IndexService`: Merkle sync, sparse n-gram lexical index, hybrid search, `prepare_edit_context`, template module summaries, `explore_project`; `/index` rebuilds all layers; writes call `touch`.
- Tool descriptions, TUI index status, prompt Index/summaries blocks, and `prepare_edit_context` headers go through `haratsan-core::i18n` (en/ru).

## v0.1.0 - 2026-12-06

- Initial release.
