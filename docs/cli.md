# CLI

Interactive work (tests, security, wiki, agent chat, sessions, documents) lives in the **TUI** - see [ui.md](ui.md).  
This page is only launch flags and small utility commands.

Guides: [getting started](getting-started.md) [coding](coding.md) [testing](testing.md) [modes](modes.md).

## Launch TUI

```bash
tester /path/to/project
tester /path/to/project --mode tests
tester /path/to/project --dry-run
tester /path/to/project --session <id>
tester /path/to/project --model <ID>
```

`<PATH>` is the project root or any file inside it (manifest discovery).  
Without a subcommand, Tester opens the TUI. Slash commands and keybinds: [ui.md](ui.md).

| In TUI                   | Instead of CLI-style pipelines    |
| ------------------------ | --------------------------------- |
| `/tests`                 | test scan / plan / generate / run |
| `/security`              | security scan / explain / patch   |
| `/wiki`                  | wiki sync / analyze / plan / run  |
| prompt / `/run`          | agent / chat one-shots            |
| `/session`               | sessions list / switch            |
| `/show_file`, `/convert` | documents                         |

## Global options

| Option                 | Description                                                    |
| ---------------------- | -------------------------------------------------------------- |
| `--format text\|json`  | Output format for utility commands (`text` by default)         |
| `--debug`              | Verbose log (prompts, HTTP to the model)                       |
| `--locale en\|ru`      | UI language                                                    |
| `--model <ID>`         | Select model (persisted to `~/.tester/model`)                  |
| `--mode coding\|tests` | Agent write policy ([modes](modes.md))                         |
| `-w <PATH>`            | Workspace path                                                 |
| `-c` / `--config`      | Sets `TESTER_CONFIG` (load still uses `~/.tester/tester.toml`) |
| `--dry-run`            | No write side effects where supported                          |
| `--session <ID>`       | Open named chat session in TUI                                 |
| `--plain`              | Plain REPL instead of TUI (escape hatch)                       |
| `-h`, `--help`         | Help                                                           |
| `-V`, `--version`      | Version                                                        |

`[[providers]]` and `agent_auto_approve` come from `~/.tester/tester.toml`.  
Model: `--model`, `tester models`, or TUI `/model`. Provider: `tester providers` / `~/.tester/provider`.  
Locale: `--locale` -> `TESTER_LOCALE` -> `LANG` -> `locale` in toml -> `en`.

## Utilities

### `doctor` / `ui doctor`

```bash
tester doctor /path/to/project
tester ui doctor /path/to/web-app
```

### `models` / `providers`

```bash
tester models
tester providers
```

### `version`

```bash
tester version
tester version --format json
```

### `init` / `completions` / `workflow`

```bash
tester init /path/to/project
tester completions bash|zsh|fish
tester workflow /path/to/project smoke.yml
tester workflow /path/to/project smoke --dry-run
```

Workflows resolve from **`~/.tester/workflows/`** (or an absolute file path).

### `ui init`

Minimal Playwright scaffold (`playwright.config.ts`, `e2e/`). UI settings: `[tests.ui]` in `~/.tester/tester.toml`. Then open the TUI and use `/tests` / `/mode tests`.

```bash
tester ui init /path/to/web-app
tester /path/to/web-app --mode tests
```

Config keys: [config.md](config.md). Testing guide: [testing.md](testing.md).
