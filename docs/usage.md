# Usage

Launch, slash commands, keybinds, and attachments. Interactive work lives here.

Guides: [README](../README.md) [agent](agent.md).

## Launch

```bash
haratsan
haratsan -w /path/to/project
haratsan -w /path/to/project --mode tests
haratsan -w /path/to/project --dry-run
haratsan -w /path/to/project --session <id>
haratsan -w /path/to/project --model <ID>
haratsan -w /path/to/project --plain # classic chat REPL
haratsan daemon
haratsan -w /path/to/project --server
haratsan -w /path/to/project --standalone
haratsan acp
```

`-w PATH` is the project root or any file inside it (manifest discovery).  
Without a subcommand, Haratsan opens the TUI. `--plain` needs `-w PATH`.  
If a daemon is already running, TUI and `--plain` connect to it. `--standalone` keeps one process. `--server` starts the daemon if needed; `--server URL` connects to that daemon.

## Global options

| Option                 | Description                                     |
| ---------------------- | ----------------------------------------------- |
| `--debug`              | Verbose log (prompts, HTTP to the model)        |
| `--locale en\|ru`      | UI language                                     |
| `--model <ID>`         | Select model (persisted to `~/.haratsan/model`) |
| `--mode coding\|tests` | Agent write policy ([agent](agent.md))          |
| `-w <PATH>`            | Workspace path                                  |
| `--dry-run`            | No write side effects where supported           |
| `--session <ID>`       | Open named chat session in TUI                  |
| `--plain`              | Plain REPL instead of TUI (escape hatch)        |
| `--server [URL]`       | Connect TUI / `--plain` to the daemon           |
| `--standalone`         | One process: TUI and agent together             |
| `-h`, `--help`         | Help                                            |
| `-V`, `--version`      | Version                                         |

`[[providers]]` and `agent_auto_approve` come from `~/.haratsan/haratsan.toml`.  
Model: `--model` or `/model`. Provider: `/providers` / `~/.haratsan/provider`.  
Locale: `--locale` -> `LANG` -> `locale` in toml -> `en`.  
Config keys: [config.md](config.md).

## Session keys

| Key                                     | Action                                                        |
| --------------------------------------- | ------------------------------------------------------------- |
| `Enter`                                 | Send; while busy - **steer** current agent turn               |
| `Alt+Enter`                             | While busy - queue prompt as **pending** (runs after the job) |
| `Shift+Enter` / `Ctrl+Enter` / `Ctrl+J` | Newline                                                       |
| `Esc` `Esc`                             | Cancel job / close overlay                                    |
| `Ctrl+C` `Ctrl+C`                       | Quit                                                          |
| `Ctrl+O`                                | Project picker                                                |
| `Ctrl+T` / `/tab`                       | New chat session **tab** on the current project               |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`           | Next / previous tab                                           |
| `Ctrl+PgDown` / `Ctrl+PgUp`             | Next / previous tab (also `Alt+.` / `Alt+,`)                  |
| `Alt+Insert`                            | Open project picker (keep tabs)                               |
| `Alt+Delete`                            | Close current tab                                             |
| `Ctrl+R`                                | Search input history                                          |
| `Ctrl+X` `Ctrl+E`                       | External editor                                               |
| `Ctrl+G`                                | Expand or collapse the last folded transcript block           |
| Mouse                                   | Select / copy / paste as in the terminal                      |
| `Up` / `Down` / `PgUp` / `PgDn`         | Scroll chat messages                                          |
| `y` / `Enter`                           | Allow tool once                                               |
| `s` / `p`                               | Allow tool for this session / this project                    |
| `n` / `Esc`                             | Deny tool                                                     |
| `d` / `D`                               | Deny tool for this session / this project                     |
| `Ctrl+P`                                | Command palette (slash commands and keybinds)                 |
| `Ctrl+A` / `Ctrl+E`                     | Line start / end                                              |
| `Ctrl+W` / `Ctrl+U` / `Ctrl+K`          | Delete word / to start / to end                               |
| `Ctrl+Y`                                | Yank                                                          |
| `Ctrl+N`                                | Prompt history                                                |
| `Ctrl+←` / `Ctrl+→`                     | Word move                                                     |
| `Ctrl+V` / `Shift+Insert`               | Paste                                                         |

Composer stays usable while an agent job runs. Pending queue: `/pending list|delete N|clear`.

## Tabs and parallel agents

Each tab is an isolated chat (`session_id`) with its own agent job. Switching tabs parks the screen - background jobs keep running. Same project can have several tabs (`Ctrl+T`).

## Project picker

| Key                                     | Action                                      |
| --------------------------------------- | ------------------------------------------- |
| `Up` / `Down`                           | Navigate                                    |
| `Enter`                                 | Open folder / selected path                 |
| `Right`                                 | Git **worktrees** mode                      |
| `Left` / `Esc`                          | Leave worktrees / cancel                    |
| `Ctrl+Enter` / `Ctrl+S`                 | Open project root                           |
| In worktrees: type name, `+` / `Ctrl+N` | Create worktree (`git worktree add -b ...`) |
| In worktrees: `Del`                     | Remove selected worktree (not the main one) |

## Attachments

| Syntax         | Description             |
| -------------- | ----------------------- |
| `@path`        | File or folder          |
| `@path#L10-40` | Line range              |
| `@Symbol`      | Jump / attach by symbol |

`Tab` - completion in `@` / `/` palette. The `@` list is cached between keystrokes; the palette description shows a one-line preview of the selected file or symbol.

Type `!<command>` to run a shell command; stdout/stderr go to the transcript (not the agent). `/btw <question>` answers from session context without saving to history. `/find [text]` searches loaded messages (Enter / Shift+Enter to step, Esc to close).

Chat messages render Markdown: headings, lists, quotes, tables, fenced code, `code`, **bold**, _italic_, ~~strike~~, links, Mermaid diagrams fitted to the pane width, and math (`$...$`, `$$...$$`).

A one-line tool call such as `-> list_dir({"path":"."})` stays on one line. Diffs and other tool blocks longer than eight lines start folded; `Ctrl+G` opens or closes the last folded block.

## Slash palette

Type `/` to open the command palette (`↑↓` `Tab` `Enter`).

For commands with discrete parameters (`mode`, `permissions`, `plan_mode`, `test_plan`, ...), after you pick the command a second **args** palette appears - choose the value with `↑↓` / `Enter` instead of typing it. Esc returns to the command line.

There is **no** `/theme` - one fixed palette.

### Session & agent

| Command                      | Description                                                                      |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `/help`                      | Commands and keybinds                                                            |
| `/mode` [`coding`\|`tests`]  | Show or switch agent mode; `/mode coding` returns to production edits            |
| `/mic`                       | Microphone status, or `on` \| `off` \| `status` \| `devices`                     |
| `/plan_mode`                 | Plan mode (`on` \| `off` \| `toggle` \| `approve` \| `reject`)                   |
| `/permissions`               | Write approvals (`auto` \| `prompt` \| `readonly` \| `dry-run` \| `show`)        |
| `/pending`                   | Queued prompts while busy (`list` \| `clear` \| `delete`)                        |
| `/tab`                       | Open a new session tab on the current project                                    |
| `/run <prompt>`              | Run agent with prompt                                                            |
| `/clear`                     | Clear current chat messages                                                      |
| `/compact`                   | Compress chat history; footer shows done / remaining                             |
| `/undo` [`force`]            | Undo last agent edits; restored prompt returns to the composer                   |
| `/redo` [`force`]            | Redo the last undone agent edits                                                 |
| `/rewind` [`id`] [`force`]   | Open the checkpoint browser, or restore a turn; the browser previews file deltas |
| `/information`               | Session / project info                                                           |
| `/stats`                     | Session statistics                                                               |
| `/usage`                     | Audit summary and checkpoint count                                               |
| `/version`                   | Current vs latest release                                                        |
| `/update` [`check`\|`force`] | Install latest release (`check` only reports)                                    |
| `/exit`                      | Leave session                                                                    |
| `/btw <question>`            | Answer from context without writing to history                                   |
| `/find [text]`               | Incremental search over loaded messages                                          |

### Project & analysis

| Command                    | Description                                                                              |
| -------------------------- | ---------------------------------------------------------------------------------------- |
| `/test_scan`               | Language, package, test command                                                          |
| `/test_plan`               | Build/save test plan (`unit` \| `integration` \| `ui` \| `contract` \| `all`)            |
| `/test_dashboard` [`kind`] | Failed-test dashboard: stack, reproduce, repair, re-run; flaky quarantine; coverage eval |
| `/test_propose_plan`       | Plan overlay before run (same kinds)                                                     |
| `/test_run`                | Run project tests                                                                        |
| `/grep`                    | Regex search in the repo                                                                 |
| `/symbol`                  | Symbol definition                                                                        |
| `/refs`                    | References to a symbol                                                                   |
| `/search`                  | Hybrid search (lexical + semantic when embeddings on)                                    |
| `/index` [`rebuild`]       | Unified index status / full rebuild (Merkle, chunks, lexical, graph, ...)                |
| `/map`                     | Project structure map                                                                    |
| `/list_files`              | List project files                                                                       |
| `/graph`                   | Code graph                                                                               |
| `/duplicates`              | Find duplicates                                                                          |
| `/audit`                   | Capabilities / audit summary                                                             |
| `/tools`                   | List agent tools                                                                         |
| `/init`                    | Seed `.haratsan/` skills, knowledge, agents, tasks                                       |
| `/doctor`                  | Environment health check                                                                 |
| `/test_ui`                 | Playwright (`init` \| `doctor`)                                                          |
| `/providers`               | List LLM providers                                                                       |
| `/workspace`               | Workspaces (`list` \| `create` \| `delete`)                                              |
| `/skills`                  | List skills                                                                              |
| `/knowledge`               | Knowledge base                                                                           |
| `/agents`                  | Built-in agents                                                                          |
| `/tasks`                   | Tasks                                                                                    |
| `/fork`                    | Run an explore subagent                                                                  |

### Files & documents

| Command             | Description                                  |
| ------------------- | -------------------------------------------- |
| `/show_file`        | Source outline, or PDF / office / image text |
| `/modify_file`      | Edit a file                                  |
| `/convert`          | Convert document (`txt` \| `md` \| `pdf`)    |
| `/move_file`        | Move or rename a file                        |
| `/delete_file`      | Delete a file                                |
| `/create_directory` | Create a directory                           |
| `/move_directory`   | Move a directory                             |
| `/delete_directory` | Delete an empty directory                    |

Bins on `PATH`. Converted output under `~/.haratsan/projects/<hash>/docs/converted/`.

### Git

| Command            | Description                                                                                                                                        |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `/git status`      | `git status`                                                                                                                                       |
| `/git log`         | `git log`                                                                                                                                          |
| `/git diff`        | Diff overlay: scopes `1` turn `2` working `3` branch `4` committed; `u`/`v` unified/split; file tree; Space select; `r` reject; `a` apply selected |
| `/git branch`      | Switch branch (overlay)                                                                                                                            |
| `/git add`         | `git add`                                                                                                                                          |
| `/git commit`      | Create commit                                                                                                                                      |
| `/git amend`       | Amend last commit                                                                                                                                  |
| `/git push`        | `git push`                                                                                                                                         |
| `/git pull`        | `git pull`                                                                                                                                         |
| `/git stash`       | Stash (`push` \| `pop` \| `list`)                                                                                                                  |
| `/git merge`       | `git merge`                                                                                                                                        |
| `/git rebase`      | `git rebase`                                                                                                                                       |
| `/git squash`      | Squash commits                                                                                                                                     |
| `/git cherry_pick` | Cherry-pick                                                                                                                                        |
| `/git revert`      | Revert commit                                                                                                                                      |
| `/git restore`     | Restore files                                                                                                                                      |
| `/git show`        | `git show`                                                                                                                                         |
| `/git init`        | `git init`                                                                                                                                         |
| `/git bisect`      | `git bisect`                                                                                                                                       |
| `/review`          | Code review in the transcript without writing to session history                                                                                   |
| `/auto_review`     | Short review in the transcript without writing to session history                                                                                  |
| `/create_patch`    | Create patch                                                                                                                                       |

### Build, shell, web

| Command       | Description                        |
| ------------- | ---------------------------------- |
| `/build`      | Build the project                  |
| `/shell`      | Run a shell command                |
| `/fetch`      | Fetch a URL, or git fetch a remote |
| `/browse`     | Open / read a page                 |
| `/web_search` | Web search                         |

### Security, wiki, MCP, workflows, sessions

| Command                                 | Description                                                                                                                       |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `/security` [`deep`\|`sarif`\|`github`] | Findings -> explain -> patch -> review; `v` review, `s` SARIF; GitHub annotations via `/security github`                          |
| `/wiki` [`ui`]                          | Wiki overlay; `d` drift vs code, `u` rewrite cache after a refactor; also `sync`/`analyze`/`run`/`status`/`drift`/`update`/`help` |
| `/mcp`                                  | MCP servers (if configured)                                                                                                       |
| `/workflow`                             | List / run workflows from `~/.haratsan/workflows`                                                                                 |
| `/schedule`                             | Schedule help / list                                                                                                              |
| `/manual`                               | Built-in manual overlay                                                                                                           |
| `/recent`                               | Recent **projects**                                                                                                               |
| `/session` [`new`\|`<id>`]              | Switch chat in the **current** tab (blocked while a job runs - use `/tab`)                                                        |
| `/prune`                                | Delete stored sessions                                                                                                            |
| `/model`                                | Select LLM model                                                                                                                  |

## Daemon, HTTP API, ACP

```bash
haratsan daemon
haratsan daemon --status
haratsan daemon --stop
haratsan daemon --foreground
```

The daemon keeps the agent and session without an open TUI. It listens on a local unix socket and `127.0.0.1`. Endpoint files: `~/.haratsan/daemon.json`, `~/.haratsan/daemon.sock`. Chat history lives in `~/.haratsan/haratsan.db`.

`daemon.json` looks like:

```json
{
  "pid": 12345,
  "http": "http://127.0.0.1:35343",
  "socket": "/home/user/.haratsan/daemon.sock"
}
```

Use `http` as the base URL. POST bodies are JSON (`Content-Type: application/json`). Success replies are JSON. Errors are plain text.

```bash
URL=$(python3 -c 'import json,os; print(json.load(open(os.path.expanduser("~/.haratsan/daemon.json")))["http"])')
```

HTTP/JSON on the daemon loopback URL:

| Method         | Path                           | Role                                  |
| -------------- | ------------------------------ | ------------------------------------- |
| `GET` / `POST` | `/v1/sessions`                 | List or open a session                |
| `GET`          | `/v1/sessions/<id>`            | Session messages and busy flag        |
| `GET`          | `/v1/sessions/<id>/events`     | SSE stream of the live turn           |
| `POST`         | `/v1/sessions/<id>/prompt`     | Send a task                           |
| `POST`         | `/v1/sessions/<id>/steer`      | Steer the current turn                |
| `POST`         | `/v1/sessions/<id>/cancel`     | Cancel the current turn               |
| `POST`         | `/v1/sessions/<id>/permission` | Answer a write/shell confirm          |
| `POST`         | `/v1/askpass`                  | Answer a password / passphrase prompt |

### List sessions

`GET /v1/sessions` has no body. Reply: array of session metadata.

```bash
curl -sS "$URL/v1/sessions"
```

```json
[
  {
    "id": "18f5f472f86d360956b34b35a78e617e",
    "workspace": "/path/to/project",
    "branch": "dev",
    "created_at": 1767081600,
    "updated_at": 1767081900,
    "title": "Explain README"
  }
]
```

### Open a session

`POST /v1/sessions`. `workspace` is required. Omit `session_id` to open or create the workspace chat. Pass `session_id` to attach to an existing chat.

```bash
curl -sS -X POST "$URL/v1/sessions" \
  -H 'content-type: application/json' \
  -d '{"workspace":"/path/to/project"}'
```

```json
{ "workspace": "/path/to/project" }
```

Attach to a known id:

```json
{
  "workspace": "/path/to/project",
  "session_id": "18f5f472f86d360956b34b35a78e617e"
}
```

Reply (`200`):

```json
{
  "meta": {
    "id": "18f5f472f86d360956b34b35a78e617e",
    "workspace": "/path/to/project",
    "branch": "dev",
    "created_at": 1767081600,
    "updated_at": 1767081900,
    "title": ""
  },
  "messages": [
    { "role": "user", "content": "Explain README.md" },
    { "role": "assistant", "content": "README describes the coding agent." }
  ],
  "busy": false,
  "seq": 0
}
```

`seq` is the last live-event number. Use it as `after` when you subscribe.

### Read a session

`GET /v1/sessions/<id>` has no body. Reply is the same `SessionView` as open.

```bash
SID=18f5f472f86d360956b34b35a78e617e
curl -sS "$URL/v1/sessions/$SID"
```

### Stream live events

`GET /v1/sessions/<id>/events?after=<seq>` is Server-Sent Events. Each event is one `data:` JSON object. `after` skips events with `seq` less than or equal to that value. Default `after=0`.

```bash
curl -sS -N "$URL/v1/sessions/$SID/events?after=0"
```

```
data: {"type":"started","seq":1,"prompt":"Explain README.md"}

data: {"type":"user","seq":2,"text":"Explain README.md"}

data: {"type":"delta","seq":3,"text":"","reset":true}

data: {"type":"activity","seq":4,"msg":{"kind":"model_turn","label":"turn 1: model call"}}

data: {"type":"delta","seq":5,"text":"README describes","reset":false}

data: {"type":"outcome","seq":6,"outcome":{"final_text":"README describes the coding agent.","usage":{"prompt_tokens":120,"completion_tokens":18},"turns":1,"tool_calls":0,"cancelled":false}}
```

Event `type` values: `started`, `user`, `delta`, `activity`, `permission`, `permission_resolved`, `askpass`, `askpass_resolved`, `outcome`, `error`.

A write/shell confirm arrives as:

```json
{
  "type": "permission",
  "seq": 7,
  "id": "p1",
  "ask": {
    "tool": "run_shell",
    "preview": "cargo test",
    "argv": ["bash", "-lc", "cargo test"],
    "cwd": "/path/to/project",
    "diff": "",
    "unparseable": false
  }
}
```

A password prompt arrives as:

```json
{ "type": "askpass", "seq": 8, "id": "a1", "prompt": "Password:" }
```

### Send a task

`POST /v1/sessions/<id>/prompt`. Only `prompt` is required. Reply is `202` `{"ok":true}`: the turn runs in the daemon. Read progress from `/events`. A busy session returns `409`.

| Field       | Default         | Meaning                                        |
| ----------- | --------------- | ---------------------------------------------- |
| `prompt`    | required        | User task                                      |
| `model`     | current model   | Model id                                       |
| `mode`      | `coding`        | `coding` or `tests`                            |
| `plan_mode` | `false`         | Plan mode for this turn                        |
| `perm_mode` | session default | `auto_yes`, `prompt`, `dry_run`, `deny_writes` |
| `dry_run`   | `false`         | No write side effects where supported          |

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/prompt" \
  -H 'content-type: application/json' \
  -d '{"prompt":"Explain README.md","mode":"coding","perm_mode":"prompt"}'
```

```json
{
  "prompt": "Explain README.md",
  "model": "qwen2.5-coder",
  "mode": "coding",
  "plan_mode": false,
  "perm_mode": "prompt",
  "dry_run": false
}
```

### Steer, cancel, permission, askpass

Steer (`200` `{"ok":true}`). The session must be busy.

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/steer" \
  -H 'content-type: application/json' \
  -d '{"text":"Keep the answer to three sentences."}'
```

```json
{ "text": "Keep the answer to three sentences." }
```

Cancel (`200` `{"ok":true}`):

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/cancel" \
  -H 'content-type: application/json' \
  -d '{}'
```

Permission (`200` `{"ok":true}`). `id` comes from the `permission` event. `reply` is `deny`, `allow_once`, `allow_session`, `allow_project`, `deny_session`, or `deny_project`.

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/permission" \
  -H 'content-type: application/json' \
  -d '{"id":"p1","reply":"allow_once"}'
```

```json
{ "id": "p1", "reply": "allow_once" }
```

Askpass (`200` `{"ok":true}`). `id` comes from the `askpass` event. `answer` is the secret, or `null` to cancel the prompt.

```bash
curl -sS -X POST "$URL/v1/askpass" \
  -H 'content-type: application/json' \
  -d '{"id":"a1","answer":"secret"}'
```

```json
{ "id": "a1", "answer": "secret" }
```

Unix socket (same paths):

```bash
curl -sS --unix-socket "$HOME/.haratsan/daemon.sock" http://localhost/v1/sessions
```

A second TUI, `--plain`, HTTP client, or editor can open the same session id and watch the same turn.

`haratsan acp` speaks Agent Client Protocol on stdin/stdout. Point the editor at that command. ACP starts the daemon if needed, so the editor and TUI can share a session.

## version / update

```bash
haratsan version
haratsan update --check
haratsan update
haratsan update --force
```

`version` and `update --check` compare the running build to the latest GitHub release.  
`update` downloads the matching release asset and replaces the current binary (or installs into `INSTALL_DIR` / `~/.local/bin` when the running path is not writable). Restart after a successful update.  
The same actions are in the TUI: `/version`, `/update`, `/update check`, `/update force`.

## Next

- [Agent](agent.md) [Config](config.md)
