# CLI commands

External terminal commands (`tester test ...`, `agent`, `security`, ...).  
Guides: [getting started](getting-started.md) [coding](coding.md) [testing](testing.md) [modes](modes.md).  
In-UI slash / keybinds: [ui.md](ui.md).

Most commands take `<PATH>` - project root or any file inside it (manifest discovery).

## Global options

| Option                 | Description                                                    |
| ---------------------- | -------------------------------------------------------------- |
| `--format text\|json`  | Output format (`text` by default)                              |
| `--debug`              | Verbose log (prompts, HTTP to the model)                       |
| `--locale en\|ru`      | UI language                                                    |
| `--model <ID>`         | Select model (persisted to `~/.tester/model`)                  |
| `--mode coding\|tests` | Agent write policy ([modes](modes.md))                         |
| `-w <PATH>`            | Workspace path                                                 |
| `-c` / `--config`      | Sets `TESTER_CONFIG` (load still uses `~/.tester/tester.toml`) |
| `--dry-run`            | No write side effects where supported                          |
| `--session <ID>`       | Named chat session                                             |
| `--plain`              | REPL instead of TUI (default entry)                            |
| `-h`, `--help`         | Help                                                           |
| `-V`, `--version`      | Version                                                        |

`[[providers]]` and `agent_auto_approve` come from `~/.tester/tester.toml`.  
Model: `--model`, `tester models`, or TUI `/model`. Provider: `tester providers` / `~/.tester/provider`.  
Locale: `--locale` -> `TESTER_LOCALE` -> `LANG` -> `locale` in toml -> `en`.

## Test pipeline (`tester test ...`)

Subcommands: `scan` / `plan` / `generate` / `run` / `repair` / `eval`.

### `test scan`

Project profile without calling the model: language, package, test command, frameworks, capabilities, notes.

```bash
tester test scan /path/to/project
tester test scan /path/to/project --format json
```

### `test plan`

List of coverage targets. Does not call the model.

```bash
tester test plan /path/to/project --kind unit
tester test plan /path/to/project --kind all --base main
tester test plan /path/to/project --kind unit --bug "panic in multiply"
tester test plan /path/to/project --kind unit --max-items 10 --coverage lcov.info
tester test plan /path/to/project --show
tester test plan /path/to/project --apply
```

| Flag                | Description                                              |
| ------------------- | -------------------------------------------------------- |
| `--kind <KIND>`     | `all` (default), `unit`, `integration`, `ui`, `contract` |
| `--base <REF>`      | Only symbols from `git diff REF...HEAD`                  |
| `--bug <TEXT>`      | Prioritize symbols from traceback / bug text             |
| `--bug-file <PATH>` | Same, but text from a file                               |
| `--append`          | Plan appending to existing test files                    |
| `--package <NAME>`  | Package filter (Cargo workspace and similar)             |
| `--show`            | Print saved plan from `.tester/plan.json`                |
| `--apply`           | Generate/write from the saved plan                       |

### `test generate`

Generate drafts via LLM. By default files are not written - a diff is printed. Use `--write` to persist.

```bash
tester test generate /path/to/project --kind unit
tester test generate /path/to/project --kind unit --write
tester test generate /path/to/project --kind unit --write --update
tester test generate /path/to/project --kind unit --append --write
```

| Flag                                                               | Description                                                                      |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------- |
| `--kind`, `--base`, `--bug`, `--bug-file`, `--append`, `--package` | Same as `test plan`                                                              |
| `--write`                                                          | Write files to disk                                                              |
| `--update`                                                         | Allow overwriting existing test files (without the flag - reject, exit code `5`) |

### `test run`

Full cycle: plan -> generate -> write -> run -> repair on failure (up to `repair_attempts`).

```bash
tester test run /path/to/project
tester test run /path/to/project --kind ui
tester test run /path/to/project --dry-run
```

Flags match `test generate`, but writing is on by default; `--dry-run` - diff only, no write and no test run.

### `test repair`

Continue fixing the last failed draft (state in the project's `.tester/`).

```bash
tester test repair /path/to/project
```

### `test eval`

Mutations of covered symbols (arithmetic / boolean / off-by-one / branch / null). No model required.

```bash
tester test eval /path/to/project --max-symbols 5
tester test eval /path/to/projects --suite
tester test eval /path/to/project --json
```

## `debug`

From traceback -> minimal reproducing test -> validate/repair.

```bash
tester debug /project --bug "panic in multiply at src/lib.rs:10"
tester debug /project --bug-file ./fail.log --reproduce-only
echo "$TRACE" | tester debug /project --stdin --reproduce-only
```

## `doctor` / `ui doctor`

Check LLM, toolchain, UI runner, android/docker.

```bash
tester doctor /project
tester ui doctor /web-app
```

## `models` / `providers`

```bash
tester models
tester models /path/to/project
tester providers
```

`models` - ids from `GET {base_url}/models` (`*` = current).  
`providers` - `[[providers]]` from config.

## `version`

Show the installed version and check GitHub Releases for a newer tag.

```bash
tester version
tester version --format json
```

## `init` / `completions` / `workflow`

```bash
tester init /path/to/project
tester completions bash|zsh|fish
tester workflow /path/to/project smoke.yml
tester workflow /path/to/project smoke --dry-run
```

Workflows are resolved from **`~/.tester/workflows/`** (or an absolute file path).

## `agent` / `chat`

Console agent with a tool-calling loop (scan/plan/write_test/run_tests/repair + fs/git/analysis).

```bash
tester agent /path/to/project "add unit tests for multiply"
tester agent /path/to/project "fix failing tests" --resume --dry-run
tester chat /path/to/project
```

| Flag          | Description                                          |
| ------------- | ---------------------------------------------------- |
| `--dry-run`   | Do not write files / do not run write shell cmds     |
| `--resume`    | Continue the active chat under `~/.tester/sessions/` |
| `--stream`    | Token streaming (on by default)                      |
| `--no-stream` | Disable streaming                                    |

In `chat`: `/scan`, `/plan [kind]`, `/run <prompt>`, `/clear`, `/audit`, `/grep`, `/symbol`, `/refs`, `/search`, `/index`, `/map`, `/list_files`, `/show_file`, `/convert`, `/exit`.

### Documents (`/show_file`, `/convert`)

- `/show_file <path>` - source outline for code; extracted text for PDF/office; OCR for images/scanned PDFs (cache: `.tester/docs/cache/`).
- `/convert <path> [txt|md|pdf]` - convert via LibreOffice/`pandoc`; default output under `.tester/docs/converted/`.

Needs system tools on `PATH` (or paths in `~/.tester/tester.toml` `[documents]`): `pdftotext`, `pdftoppm`, `tesseract`, `soffice`/`libreoffice`, optional `pandoc`. Agent tools: `show_file`, `convert_document`.

In-UI slash commands and keybinds: [ui.md](ui.md).

## `sessions`

List / prune multi-chat sessions under `~/.tester/sessions/<id>/` (meta + transcript; workspace pointer `.tester/session_id`).

```bash
tester sessions list
tester sessions list --workspace /path/to/project
tester sessions prune <id>
tester sessions prune --workspace /path/to/project
tester sessions prune --older-than 30
tester sessions prune --all
```

In TUI: `/session` picker, `/session new`, `/session <id>`, `/prune ...`. `/recent` is **projects**, not chat sessions.

## `security`

Defensive only: detect -> explain -> harden. No exploit generation.

```bash
tester security scan /path/to/project
tester security scan /path/to/project --deep --format json
tester security scan /path/to/project --md --fail-on high
tester security explain /path/to/project F-0001
tester security patch /path/to/project --finding F-0001          # dry-run
tester security patch /path/to/project --finding F-0001 --apply
tester security patch /path/to/project --finding F-0001 --llm --apply
```

Exit code `2` if findings meet `--fail-on` (default `high`).

### Config (`[security]` in `tester.toml`)

```toml
[security]
enabled = true
deep = false
fetch_advisories = false
severities = ["critical", "high", "medium", "low", "info"]
auto_patch = false
disabled_rules = []
max_files = 4000
```

All keys: [config.md](config.md).

### Agent / TUI

| Channel     | How                                                                       |
| ----------- | ------------------------------------------------------------------------- |
| Agent tools | `security_scan` (read-only), `security_explain`, `security_patch` (write) |
| TUI         | `/security` - report overlay; `/security deep` - taint                    |

### What is scanned

- Secrets / high-entropy / `.env`
- Dangerous sinks (exec, eval, pickle, yaml.load, SQL concat, ...)
- CI/Docker (`curl|sh`, privileged, docker.sock)
- Optional OSV (`--fetch-advisories`)
- Deep: intra-file source->sink

## `ui init`

Minimal Playwright setup: `playwright.config.ts`, `e2e/` directory, `npm install` + chromium when possible. UI settings (`[tests.ui]`) live in `~/.tester/tester.toml`.

```bash
tester ui init /path/to/web-app
tester test run /path/to/web-app --kind ui
```

## Wiki -> UI tests (`tester wiki ...`)

Pass a URL or local markdown path:

```bash
tester wiki run /path/to/project --url https://wiki.example.org/ --write
tester wiki run /path/to/project --wiki-path ./docs/wiki --write

tester wiki sync /project --url https://wiki.example.org/
tester wiki analyze /project # LLM batches by default
tester wiki analyze /project --no-llm # heuristics only
tester wiki plan /project [--version 1.2]
```

See also [testing.md](testing.md#wiki--ui-scenarios).
