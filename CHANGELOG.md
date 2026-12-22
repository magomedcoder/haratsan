# Changelog

## v0.2.2 - 23 December 2026

- `@file` / `@Symbol` palette caches the project index between keystrokes and shows a one-line preview.
- `!<command>` runs a shell command and writes output to the transcript.
- `/btw <question>` answers from session context without saving to history.
- External editor prefers `VISUAL` then `EDITOR`, round-trips multiline prompts, and the composer grows with line count.
- `/find` incremental search over loaded chat messages.
- Interactive utilities moved fully into TUI slash: `/doctor`, `/ui init|doctor`, `/models`, `/providers`; CLI keeps `version` and `update`.
- Chat transcript renders Markdown (headings, lists, quotes, tables, code, emphasis, links).

## v0.2.1 - 14 December 2026

- First TUI launch asks for UI language (English / Русский) when `locale` is unset; choice is saved to `~/.haratsan/haratsan.toml` (`--locale` still skips the prompt).
- Launch without a path opens the project picker (recent projects + browse / open a new one) instead of auto-opening the last root; `Esc` quits when no project is selected.
- Linux release asset names drop `-unknown-` (`x86_64-linux-gnu` / `x86_64-linux-musl`); `install.sh` and `haratsan update` prefer **gnu** on typical Linux (musl fallback); musl builds aim for fully static binaries.
- While a request runs, the TUI shows live activity (model turn / tool name + spinner), **Thinking** vs **Working** badges, and compact `-> tool(args)` lines in the transcript.
- Status bar `ctx` shows only used tokens (no default `/6000` limit).
- `/web_search` no longer panics on Cyrillic HTML; HTTP `User-Agent` uses the real package version (`haratsan/<version>`).

## v0.2.0 - 09 December 2026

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

## v0.1.0 - 06 December 2026

- Initial release.
