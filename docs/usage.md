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
```

`-w PATH` is the project root or any file inside it (manifest discovery).  
Without a subcommand, Haratsan opens the TUI. `--plain` needs `-w PATH`.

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
| `-h`, `--help`         | Help                                            |
| `-V`, `--version`      | Version                                         |

`[[providers]]` and `agent_auto_approve` come from `~/.haratsan/haratsan.toml`.  
Model: `--model` or `/model` / `/models`. Provider: `/providers` / `~/.haratsan/provider`.  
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

For commands with discrete parameters (`mode`, `permissions`, `plan_mode`, `plan`, ...), after you pick the command a second **args** palette appears - choose the value with `↑↓` / `Enter` instead of typing it. Esc returns to the command line.

There is **no** `/theme` - one fixed palette.

### Session & agent

| Command                      | Description                                                                      |
| ---------------------------- | -------------------------------------------------------------------------------- |
| `/help`                      | Commands and keybinds                                                            |
| `/mode`                      | Agent mode (`coding` \| `tests`)                                                 |
| `/voice`                     | Listening status, or `on` \| `off` \| `status` \| `devices`                      |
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
| `/developer`                 | Force coding mode                                                                |
| `/committer`                 | Committer role hint                                                              |
| `/information`               | Session / project info                                                           |
| `/verbosity`                 | Log level note (`show` \| `info` \| `debug`)                                     |
| `/stats`                     | Session statistics                                                               |
| `/usage`                     | Audit summary and checkpoint count                                               |
| `/version`                   | Current vs latest release                                                        |
| `/update` [`check`\|`force`] | Install latest release (`check` only reports)                                    |
| `/exit`                      | Leave session                                                                    |
| `/btw <question>`            | Answer from context without writing to history                                   |
| `/find [text]`               | Incremental search over loaded messages                                          |

### Project & analysis

| Command              | Description                                                                              |
| -------------------- | ---------------------------------------------------------------------------------------- |
| `/scan`              | Language, package, test command                                                          |
| `/plan`              | Build/save test plan (`unit` \| `integration` \| `ui` \| `contract` \| `all`)            |
| `/tests` [`kind`]    | Failed-test dashboard: stack, reproduce, repair, re-run; flaky quarantine; coverage eval |
| `/propose_plan`      | Plan overlay before run (same kinds)                                                     |
| `/test`              | Run project tests                                                                        |
| `/grep`              | Regex search in the repo                                                                 |
| `/symbol`            | Symbol definition                                                                        |
| `/refs`              | References to a symbol                                                                   |
| `/search`            | Hybrid search (lexical + semantic when embeddings on)                                    |
| `/index` [`rebuild`] | Unified index status / full rebuild (Merkle, chunks, lexical, graph, ...)                |
| `/map`               | Project structure map                                                                    |
| `/list_files`        | List project files                                                                       |
| `/graph`             | Code graph                                                                               |
| `/duplicates`        | Find duplicates                                                                          |
| `/audit`             | Capabilities / audit summary                                                             |
| `/tools`             | List agent tools                                                                         |
| `/init`              | Seed `.haratsan/` skills, knowledge, agents, tasks                                       |
| `/doctor`            | Environment health check                                                                 |
| `/ui`                | Playwright (`init` \| `doctor`)                                                          |
| `/models`            | List LLM models                                                                          |
| `/providers`         | List LLM providers                                                                       |
| `/workspace`         | Workspaces (`list` \| `create` \| `delete`)                                              |
| `/skills`            | List skills                                                                              |
| `/knowledge`         | Knowledge base                                                                           |
| `/agents`            | Built-in agents                                                                          |
| `/tasks`             | Tasks                                                                                    |
| `/fork`              | Run an explore subagent                                                                  |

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

| Command         | Description                                                                                                                                        |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| `/status`       | `git status`                                                                                                                                       |
| `/log`          | `git log`                                                                                                                                          |
| `/diff`         | Diff overlay: scopes `1` turn `2` working `3` branch `4` committed; `u`/`v` unified/split; file tree; Space select; `r` reject; `a` apply selected |
| `/branch`       | Switch branch (overlay)                                                                                                                            |
| `/add`          | `git add`                                                                                                                                          |
| `/commit`       | Create commit                                                                                                                                      |
| `/amend`        | Amend last commit                                                                                                                                  |
| `/push`         | `git push`                                                                                                                                         |
| `/pull`         | `git pull`                                                                                                                                         |
| `/stash`        | Stash (`push` \| `pop` \| `list`)                                                                                                                  |
| `/merge`        | `git merge`                                                                                                                                        |
| `/rebase`       | `git rebase`                                                                                                                                       |
| `/squash`       | Squash commits                                                                                                                                     |
| `/cherry_pick`  | Cherry-pick                                                                                                                                        |
| `/revert`       | Revert commit                                                                                                                                      |
| `/restore`      | Restore files                                                                                                                                      |
| `/show`         | `git show`                                                                                                                                         |
| `/init_repo`    | `git init`                                                                                                                                         |
| `/bisect`       | `git bisect`                                                                                                                                       |
| `/review`       | Code review in the transcript without writing to session history                                                                                   |
| `/auto_review`  | Short review in the transcript without writing to session history                                                                                  |
| `/create_patch` | Create patch                                                                                                                                       |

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
| `/workflow` / `/workflows`              | List / run workflows from `~/.haratsan/workflows`                                                                                 |
| `/schedule`                             | Schedule help / list                                                                                                              |
| `/manual`                               | Built-in manual overlay                                                                                                           |
| `/recent`                               | Recent **projects**                                                                                                               |
| `/session` [`new`\|`<id>`]              | Switch chat in the **current** tab (blocked while a job runs - use `/tab`)                                                        |
| `/prune`                                | Delete stored sessions                                                                                                            |
| `/model`                                | Select LLM model                                                                                                                  |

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
