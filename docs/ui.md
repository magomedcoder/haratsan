# Interactive UI (TUI)

Slash commands, keybinds, and attachments.

```bash
haratsan # project picker (recents + browse / open new)
haratsan /path/to/project
haratsan /path/to/project --dry-run
haratsan /path/to/project --session <id>
haratsan /path/to/project --mode tests
haratsan /path/to/project --plain          # classic chat REPL
```

| Flag        | Description                                 |
| ----------- | ------------------------------------------- |
| `PATH`      | Project root (or any file inside it)        |
| `--dry-run` | Tools do not write / do not run write shell |
| `--session` | Open stored chat by id / prefix             |
| `--mode`    | `coding` \| `tests`                         |
| `--plain`   | REPL instead of TUI                         |
| `--locale`  | `en` \| `ru`                                |

Guides: [coding](coding.md) [testing](testing.md) [modes](modes.md).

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
| Mouse                                   | Select / copy / paste as in the terminal                      |
| `Up` / `Down` / `PgUp` / `PgDn`         | Scroll chat messages                                          |
| `y` / `Enter`                           | Allow tool (confirm)                                          |
| `n` / `Esc`                             | Deny tool                                                     |
| `Ctrl+A` / `Ctrl+E`                     | Line start / end                                              |
| `Ctrl+W` / `Ctrl+U` / `Ctrl+K`          | Delete word / to start / to end                               |
| `Ctrl+Y`                                | Yank                                                          |
| `Ctrl+P` / `Ctrl+N`                     | History                                                       |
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

## Slash palette

Type `/` to open the command palette (`↑↓` `Tab` `Enter`).

For commands with discrete parameters (`mode`, `permissions`, `plan_mode`, `plan`, ...), after you pick the command a second **args** palette appears - choose the value with `↑↓` / `Enter` instead of typing it. Esc returns to the command line.

There is **no** `/theme` - one fixed palette.

### Session & agent

| Command                      | Description                                                               |
| ---------------------------- | ------------------------------------------------------------------------- |
| `/help`                      | Commands and keybinds                                                     |
| `/mode`                      | Agent mode (`coding` \| `tests`)                                          |
| `/plan_mode`                 | Plan mode (`on` \| `off` \| `toggle` \| `approve` \| `reject`)            |
| `/permissions`               | Write approvals (`auto` \| `prompt` \| `readonly` \| `dry-run` \| `show`) |
| `/pending`                   | Queued prompts while busy (`list` \| `clear` \| `delete`)                 |
| `/tab`                       | Open a new session tab on the current project                             |
| `/run <prompt>`              | Run agent with prompt                                                     |
| `/clear`                     | Clear current chat messages                                               |
| `/compact`                   | Compress chat history                                                     |
| `/undo` [`force`]            | Undo last agent edits                                                     |
| `/rewind` [`id`] [`force`]   | List or restore a checkpoint turn                                         |
| `/developer`                 | Force coding mode                                                         |
| `/committer`                 | Committer role hint                                                       |
| `/information`               | Session / project info                                                    |
| `/verbosity`                 | Log level note (`show` \| `info` \| `debug`)                              |
| `/stats`                     | Session statistics                                                        |
| `/usage`                     | Token usage                                                               |
| `/version`                   | Current vs latest release                                                 |
| `/update` [`check`\|`force`] | Install latest release (`check` only reports)                             |
| `/exit`                      | Leave session                                                             |
| `/btw <question>`            | Answer from context without writing to history                            |
| `/find [text]`               | Incremental search over loaded messages                                   |

### Project & analysis

| Command              | Description                                                                     |
| -------------------- | ------------------------------------------------------------------------------- |
| `/scan`              | Language, package, test command                                                 |
| `/plan`              | Build/save test plan (`unit` \| `integration` \| `ui` \| `contract` \| `all`)   |
| `/tests` [`kind`]    | Tests pipeline overlay: scan->plan; `g`/`t`/`f`/`a` drive generate/run/fix/full |
| `/propose_plan`      | Plan overlay before run (same kinds)                                            |
| `/test`              | Run project tests                                                               |
| `/grep`              | Regex search in the repo                                                        |
| `/symbol`            | Symbol definition                                                               |
| `/refs`              | References to a symbol                                                          |
| `/search`            | Hybrid search (lexical + semantic when embeddings on)                           |
| `/index` [`rebuild`] | Unified index status / full rebuild (Merkle, chunks, lexical, graph, ...)       |
| `/map`               | Project structure map                                                           |
| `/list_files`        | List project files                                                              |
| `/graph`             | Code graph                                                                      |
| `/duplicates`        | Find duplicates                                                                 |
| `/audit`             | Capabilities / audit summary                                                    |
| `/tools`             | List agent tools                                                                |
| `/init`              | Seed `.haratsan/` skills, knowledge, agents, tasks                              |
| `/workspace`         | Workspaces (`list` \| `create` \| `delete`)                                     |
| `/skills`            | List skills                                                                     |
| `/knowledge`         | Knowledge base                                                                  |
| `/agents`            | Built-in agents                                                                 |
| `/tasks`             | Tasks                                                                           |
| `/fork`              | Fork session context                                                            |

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

Bins on `PATH`. Converted output under `.haratsan/docs/converted/`.

### Git

| Command         | Description                       |
| --------------- | --------------------------------- |
| `/status`       | `git status`                      |
| `/log`          | `git log`                         |
| `/diff`         | Diff overlay (TUI)                |
| `/branch`       | Switch branch (overlay)           |
| `/add`          | `git add`                         |
| `/commit`       | Create commit                     |
| `/amend`        | Amend last commit                 |
| `/push`         | `git push`                        |
| `/pull`         | `git pull`                        |
| `/stash`        | Stash (`push` \| `pop` \| `list`) |
| `/merge`        | `git merge`                       |
| `/rebase`       | `git rebase`                      |
| `/squash`       | Squash commits                    |
| `/cherry_pick`  | Cherry-pick                       |
| `/revert`       | Revert commit                     |
| `/restore`      | Restore files                     |
| `/show`         | `git show`                        |
| `/init_repo`    | `git init`                        |
| `/bisect`       | `git bisect`                      |
| `/review`       | Code review                       |
| `/auto_review`  | Auto review                       |
| `/create_patch` | Create patch                      |

### Build, shell, web

| Command       | Description         |
| ------------- | ------------------- |
| `/build`      | Build the project   |
| `/shell`      | Run a shell command |
| `/fetch`      | Fetch a URL         |
| `/browse`     | Open / read a page  |
| `/web_search` | Web search          |

### Security, wiki, MCP, workflows, sessions

| Command                    | Description                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------------- |
| `/security` [`deep`]       | Findings -> Enter explain -> `p` draft patch -> `a` apply; `f` cycles fail-on severity            |
| `/wiki` [`ui`]             | Wiki pipeline overlay (sync/analyze/plan/run status); also `sync`/`analyze`/`run`/`status`/`help` |
| `/mcp`                     | MCP servers (if configured)                                                                       |
| `/workflow` / `/workflows` | List / run workflows from `~/.haratsan/workflows`                                                 |
| `/schedule`                | Schedule help / list                                                                              |
| `/manual`                  | Built-in manual overlay                                                                           |
| `/recent`                  | Recent **projects**                                                                               |
| `/session` [`new`\|`<id>`] | Switch chat in the **current** tab (blocked while a job runs - use `/tab`)                        |
| `/prune`                   | Delete stored sessions                                                                            |
| `/model`                   | Select LLM model                                                                                  |
