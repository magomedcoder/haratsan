# Agent

Use Haratsan as a console coding agent: read the repo, change files, run commands, and generate or repair tests - with an OpenAI-compatible model.

## Start

```bash
haratsan -w /path/to/project # TUI (default)
haratsan -w /path/to/project --mode coding
haratsan -w /path/to/project --mode tests
haratsan -w /path/to/project --dry-run
haratsan -w /path/to/project --session <id>
```

Full launch flags: [usage.md](usage.md).  
`--plain` opens a classic REPL instead of the TUI (escape hatch).

## Agent mode: `coding` vs `tests`

| Mode                 | How to set                      | What it means                                                                   |
| -------------------- | ------------------------------- | ------------------------------------------------------------------------------- |
| **coding** (default) | `--mode coding`, `/mode coding` | Agent may edit production sources (still blocked by path escape / denylist)     |
| **tests**            | `--mode tests`, `/mode tests`   | Writes go through language-adapter test paths (`path_allowed` / `suggest_path`) |

In TUI: `/mode` shows current; `/mode coding|tests` switches. For the tests pipeline use `/tests`.

## Voice

`/voice on` starts listening and speaking in the TUI. `/voice off` stops it. `/voice` and `/voice status` show the current state. Speech and typed lines go to the same `coding` / `tests` agent: slash commands, `!shell`, tools, permissions, and session history. `/voice on` and `/voice status` download `libvosk` into `~/.haratsan/lib` and the STT/TTS models into `~/.cache/vosk` when they are missing. On first launch the TUI shows download and extract progress. STT downloads the accurate model: `vosk-model-ru-0.42` for Russian and `vosk-model-en-us-0.22` for English. The chat keeps the full agent reply. Speech plays a plain version of that final text. While a reply is playing, STT waits for that turn to finish. While an agent job is running, a spoken phrase steers the current turn, like Enter. Writes and shell still use the TUI `y` / `n` prompt. The right side of the status bar shows the voice phase. Live STT text appears above the composer. `/voice status` reports hearing, microphone, speakers, `libvosk`, and STT/TTS models. Subcommands: `on` / `off` / `status` / `devices`. `/voice devices` opens the TUI picker for the microphone and speakers. While the TUI is open, `~/.haratsan/logs/tui.log` keeps error lines only.

## Agent loop (write-first)

In both `coding` and `tests` the agent is instructed to:

1. **Clarify** unclear goals/paths/constraints with questions in chat (no tools that turn).
2. **Explore**, then **write files** via tools (`write_file` / `apply_patch` / `write_test`) - not dump full sources into chat.
3. **Verify** (`run_tests` / `run_argv`), repair on failure until green or limits.
4. **Summarize** briefly (paths + check status).

Reply to clarifying questions with the next chat message. The agent loop has **no** turn/tool-call cap (runs until done or cancel). Built-in wall clock and test repair limits apply in code.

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

Full keys: [usage.md](usage.md).

## What the agent can do

| Area      | Examples                                                                                                                                                                                 |
| --------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Files     | read, grep, write, patch, move, delete (under project root)                                                                                                                              |
| Git       | status, diff, commit, push/pull, branch, ... (standard git only)                                                                                                                         |
| Shell     | whitelisted argv tools; Docker only if `run.allow_docker`                                                                                                                                |
| Analysis  | `/map`, `/symbol`, `/refs`, `/search` (hybrid), `/index`; tools `lexical_search`, `prepare_edit_context`, `explore_project`; IndexService under `~/.haratsan/projects/<hash>/workspace/` |
| Docs      | `/show_file`, `/convert` (PDF/office/OCR)                                                                                                                                                |
| Security  | `/security` - explain -> review patch -> apply                                                                                                                                           |
| Tests     | `/tests`, `/mode tests`                                                                                                                                                                  |
| Wiki      | `/wiki`                                                                                                                                                                                  |
| MCP / SSH | when enabled in config                                                                                                                                                                   |

Full slash list: [usage.md](usage.md).

## Testing

Haratsan can **generate, run, and repair** tests (unit, integration, UI, contract) from the TUI in `--mode tests` (slash `/tests`, `/plan`, agent tools).

Supported languages (adapters): Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

### Test kinds

| Kind          | Role                                                         |
| ------------- | ------------------------------------------------------------ |
| `unit`        | Isolated function/method checks                              |
| `integration` | IO / module boundaries                                       |
| `contract`    | API surface                                                  |
| `ui`          | E2E (usually Playwright)                                     |
| `all`         | Expand to available capabilities (default for many commands) |

### TUI pipeline

```bash
haratsan -w /project --mode tests
```

In the TUI:

| Slash / key     | Role                                                                   |
| --------------- | ---------------------------------------------------------------------- |
| `/tests` [kind] | Overlay: scan -> plan; `g` generate, `t` run, `f` fix failed, `a` full |
| `/scan`         | Project profile                                                        |
| `/plan` [kind]  | Build/save coverage plan (`~/.haratsan/projects/<hash>/plan.json`)     |
| `/test`         | Run project test command                                               |
| prompt / `/run` | Agent with `write_test` / `run_tests` / `repair_test`                  |

Chain under the hood:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Adapter write policy prefers test paths over `src/lib.rs`-style production files.

### UI e2e

```bash
haratsan -w /web-app --mode tests
# /ui init
# /ui doctor
# then /tests ui  or ask the agent for Playwright coverage
```

UI target comes from `playwright.config` `use.baseURL` (required). If the app is down, Haratsan may start `dev` / `start` from `package.json`.

### Wiki -> UI scenarios

In TUI: `/wiki` overlay (`status` / `sync` / `analyze` / `run`).  
Cache under `~/.haratsan/projects/<hash>/wiki/`. See [usage.md](usage.md).

### Doctor

In TUI: `/doctor`. Checks LLM, toolchain, UI, optional android/docker, security rules, documents, STT/TTS, then host inventory. The TUI prints the full report.

### Artifacts

| Path                                               | Meaning             |
| -------------------------------------------------- | ------------------- |
| `~/.haratsan/projects/<hash>/plan.json`            | Saved coverage plan |
| `~/.haratsan/projects/<hash>/last_repair.json`     | Last repair state   |
| `~/.haratsan/projects/<hash>/traces/`              | Validation traces   |
| `~/.haratsan/projects/<hash>/repair-history.jsonl` | Repair history      |

## Plan mode

Temporary “explore then propose” mode for the agent:

1. `/plan_mode on` - writes blocked; read/analysis/git/web/wiki/docs/MCP/`propose_plan` only
2. Agent calls `propose_plan` (or you use `/propose_plan`)
3. Approve: `/plan_mode approve` (or overlay **a**) / reject: `/plan_mode reject`

```text
/plan_mode on|off|approve|reject
/plan_mode          # toggle
```

This is separate from the `/plan` / `/tests` coverage plan (`~/.haratsan/projects/<hash>/plan.json`).

## Permissions

Controls confirmations for **Write** and **Shell** tools.

| Mode       | Meaning                                                                     |
| ---------- | --------------------------------------------------------------------------- |
| `auto`     | Approve writes/shell (default when `run.agent_auto_approve = true`)         |
| `prompt`   | Ask each time                                                               |
| `readonly` | Deny writes unless confirmed (typical TUI start when auto_approve is false) |
| `dry-run`  | Simulate; no side effects                                                   |

```bash
# Launch dry-run TUI
haratsan -w /project --dry-run

# TUI
/permissions
/permissions auto|prompt|readonly
/permissions show
```

Also in config:

```toml
[run]
agent_auto_approve = true

[permissions]
tool_allowlist = []   # empty = all non-denylisted tools allowed
tool_denylist = []
```

Path escape outside the project root always fails (exit `5`), regardless of approve.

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

- [Usage](usage.md) [Config](config.md) [Reference](reference.md)
