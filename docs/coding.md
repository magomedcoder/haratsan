# Coding agent

Use Haratsan as a console coding agent: read the repo, change files, run commands, open PRs - with an OpenAI-compatible model.

## Start

```bash
haratsan /path/to/project              # TUI (default)
haratsan /path/to/project --mode coding
haratsan /path/to/project --dry-run
haratsan /path/to/project --session <id>
```

Useful flags: `--model`, `--mode`, `--dry-run`, `--session`, `--locale`.  
`--plain` opens a classic REPL instead of the TUI (escape hatch).

See [modes](modes.md) for `coding` vs `tests` and plan mode.

## Typical workflow (TUI)

1. Open project -> pick model with `/model` if needed.
2. Attach context: `@src/foo.rs` or `@SymbolName`.
3. Ask in natural language, or `/run <prompt>`.
4. If the agent asks clarifying questions, answer in the next message (no special command).
5. While a job is running you can still type: `Enter` steers the current turn; `Alt+Enter` queues a **pending** prompt for after the run (`/pending list|delete N|clear`).
6. Approve Write/Shell if permissions require it (`y` / `n`).
7. Agent writes to disk via tools, runs checks, then gives a short summary (not a code dump).
8. Inspect `/diff`, `/branch`, commit via agent or git slash.

Parallel work: `Ctrl+T` / `/tab` opens another session tab on the same project; `Ctrl+Tab` switches. Each tab has its own agent job.

See [modes.md](modes.md) § Agent loop (write-first). Full keys: [ui.md](ui.md).

## What the agent can do

| Area        | Examples                                                                                                                                                                      |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Files       | read, grep, write, patch, move, delete (under project root)                                                                                                                   |
| Git / forge | status, diff, commit, PR, issues                                                                                                                                              |
| Shell       | whitelisted argv tools; Docker only if `run.allow_docker`                                                                                                                     |
| Analysis    | `/map`, `/symbol`, `/refs`, `/search` (hybrid), `/index`; tools `lexical_search`, `prepare_edit_context`, `explore_project`; IndexService under `.haratsan/workspace/<hash>/` |
| Docs        | `/show_file`, `/convert` (PDF/office/OCR)                                                                                                                                     |
| Security    | `/security` - explain -> review patch -> apply                                                                                                                                |
| Tests       | `/tests`, `/mode tests`                                                                                                                                                       |
| Wiki        | `/wiki`                                                                                                                                                                       |
| MCP / SSH   | when enabled in config                                                                                                                                                        |

Full slash list: [ui.md](ui.md).

## Safe habits

- Prefer `/plan_mode on` for large changes -> review plan -> approve.
- Use `--dry-run` or `/permissions readonly` when exploring.
- Keep `agent_auto_approve = false` if you want every write confirmed.
- Secrets: do not paste keys into chat; security findings are redacted in reports.

## Sessions

Open with `--session <id>`, or in TUI: `/session`, `/session new`, `/tab`, `/prune ...`.  
`/session` switches chat inside the current tab (blocked while a job runs - open `/tab` instead).  
`/recent` lists **projects**, not chats.

## Next

- [Modes](modes.md) [Testing](testing.md) [TUI](ui.md) [CLI utils](cli.md)
