# Coding agent

Use Tester as a console coding agent: read the repo, change files, run commands, open PRs - with an OpenAI-compatible model.

## Start

```bash
tester /path/to/project              # TUI
tester chat /path/to/project         # REPL (or --plain)
tester agent /path/to/project "refactor X and add a short commit message"
```

Useful flags: `--model`, `--mode coding`, `--dry-run`, `--session <id>`, `--locale`.

See [modes](modes.md) for `coding` vs `tests` and plan mode.

## Typical workflow (TUI)

1. Open project -> pick model with `/model` if needed.
2. Attach context: `@src/foo.rs` or `@SymbolName`.
3. Ask in natural language, or `/run <prompt>`.
4. If the agent asks clarifying questions, answer in the next message (no special command).
5. Approve Write/Shell if permissions require it (`y` / `n`).
6. Agent writes to disk via tools, runs checks, then gives a short summary (not a code dump).
7. Inspect `/diff`, `/branch`, commit via agent or git slash.

Pending prompts while a job runs: queued as pending; `/pending list|delete N|clear`.

See [modes.md](modes.md) § Agent loop (write-first).

## What the agent can do

| Area        | Examples                                                    |
| ----------- | ----------------------------------------------------------- |
| Files       | read, grep, write, patch, move, delete (under project root) |
| Git / forge | status, diff, commit, PR, issues                            |
| Shell       | whitelisted argv tools; Docker only if `run.allow_docker`   |
| Analysis    | `/map`, `/symbol`, `/refs`, `/search` (embeddings opt-in)   |
| Docs        | `/show_file`, `/convert` (PDF/office/OCR)                   |
| Security    | `/security` scan overlay; harden via CLI/tools              |
| MCP / SSH   | when enabled in config                                      |

Full slash list: [ui.md](ui.md).

## Safe habits

- Prefer `/plan_mode on` for large changes -> review plan -> approve.
- Use `--dry-run` or `/permissions readonly` when exploring.
- Keep `agent_auto_approve = false` if you want every write confirmed.
- Secrets: do not paste keys into chat; security findings are redacted in reports.

## One-shot / CI-ish

```bash
tester agent /project "fix the failing unit tests" --mode tests --json
tester agent /project "summarize recent changes" --dry-run --no-stream
```

`--resume` continues the active session under `~/.tester/sessions/`.

## Sessions

```bash
tester sessions list
tester /project --session <id>
```

TUI: `/session`, `/session new`, `/prune ...`. `/recent` lists **projects**, not chats.

## Next

- [Testing](testing.md) when the goal is coverage / repair
- [CLI](cli.md) [Config](config.md)
