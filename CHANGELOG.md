# Changelog

## 0.4.0.dev

- Storage rewritten from JSON/JSONL to SQLite: chats, recents, permissions, audit, pipeline, SSH, and checkpoint metadata.
- Local `/mic` speech-to-text moved from `vosk` to `tinyasr`. `/mic on` and `/mic status` download `en-ru-uk.tzf` and `silero_vad.onnx` into `~/.haratsan/stt` when they are missing. On first launch the TUI shows download progress. `/doctor` checks the microphone and the STT model.

## v0.3.0 - 30 December 2026

- Test slash commands are `/test_scan`, `/test_plan`, `/test_propose_plan`, `/test_dashboard`, `/test_run`, and `/test_ui`.
- Git slash commands are `/git status`, `/git diff`, `/git commit`, and the other `/git ...` forms.
- A one-line tool call in the chat stays one line. Longer tool blocks fold after eight lines; `Ctrl+G` expands or collapses the last folded block.
- `/test_dashboard` is a failed-test dashboard: stack, reproduce, repair, and re-run. Contract and UI kinds use the same generate/run/repair flow as unit tests. Mixed pass/fail marks a test flaky; `Q` quarantines it so later runs skip it. Generate prefers symbols with uncovered lines when coverage data is present.
- After a write, matching security findings appear next to the diff in the timeline. `/security` walks explain -> patch -> review. `/security sarif` writes SARIF; `/security github` prints GitHub annotations.
- `/wiki drift` lists wiki tokens missing from code. `/wiki update` rewrites cached wiki pages that mention the current diff.
- Checkpoints close after each batch of writes, so `/undo` can revert that batch. `/rewind` opens a checkpoint browser with delta preview. Auto-compact puts done / remaining in the footer. `/review` and `/auto_review` print in the transcript without writing to session history.
- Each write or patch now shows its diff in the chat timeline. `/git diff` opens an overlay with scopes turn / working / branch / committed, a file tree, unified or split view, and line-level reject or partial apply.
- Confirm for write and shell shows argv, cwd, and a short diff. `s`/`p` remember allow for the session or project; `d`/`D` remember deny. Unparseable shell always asks.
- `/undo` puts the restored prompt back in the composer; `/redo` reapplies the last undone edits.
- `Ctrl+P` opens the command palette with slash commands and keybinds. History is `Ctrl+N`. Keybinds can be overridden in `[keybinds]`.
- Chat Markdown draws Mermaid fitted to the pane and renders math.
- Piping output into `head` stops cleanly.
- Local microphone in the TUI: speech-to-text in the same `haratsan` process.
- `/mic on` and `/mic status` download `libvosk` into `~/.haratsan/lib` and the STT model into `~/.cache/vosk` when they are missing. On first launch the TUI shows download progress.
- `/mic` listens for the same `coding` / `tests` agent: speech and typing share one loop (slash, `!shell`, tools, session history). The agent reply stays in the chat.
- While the agent is busy, a spoken phrase steers the current turn, like `Enter`.
- Writes and shell still use the TUI `y` / `n` prompt.
- `/mic on` starts listening, `/mic off` stops it; `/mic` and `/mic status` show hearing, the microphone, and the STT model.
- `/mic devices` picks the microphone.
- `/doctor` checks the microphone, `libvosk`, and the STT model.
- Project cache and run state live in `~/.haratsan/projects/<hash>/`: index, session pointer, checkpoints, audit, tests, docs, wiki, and SSH sessions.
- `haratsan daemon` keeps the agent and session in the background on a local unix socket and loopback HTTP.
- `--server` connects TUI or `--plain` to the daemon; `--standalone` keeps one process. If the daemon is already running, launch attaches to it.
- HTTP/JSON API on the daemon: open a session, send a prompt, stream events, steer, cancel, and answer permissions.
- Several clients can open one session and watch the same agent turn.
- `haratsan acp` lets an editor run Haratsan as an external agent over Agent Client Protocol.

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
