# Haratsan

Console **coding agent** with a dedicated **tests** mode - generate, run, and fix tests, or edit the project in chat.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.sh | sh
```

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.cmd && install.cmd
```

## Configure an LLM

Haratsan talks to an **OpenAI-compatible** HTTP API only (llama.cpp server, vLLM, OpenRouter, ...).

On first run Haratsan creates `~/.haratsan/haratsan.toml`. Minimal setup:

```toml
locale = "en"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""
```

```bash
haratsan --model <id>
# or in TUI: /model, /providers
```

Active provider id: `~/.haratsan/provider` (or the only entry in `[[providers]]`).

Full keys: [docs/config.md](docs/config.md).

## First session

Interactive work is the TUI - not `haratsan test ...` / `agent` / `security` one-shots.

```bash
# Project picker (recent list + browse to open a new project)
haratsan

# Or open a path directly
haratsan -w /path/to/project

# Tests mode (write policy + /test_dashboard pipeline)
haratsan -w /path/to/project --mode tests

# Health (in the session)
# /doctor
```

On first launch (no `locale` in `~/.haratsan/haratsan.toml`, and no `--locale`), Haratsan asks for the UI language (English / Русский) and saves it.  
Without a path, the TUI then opens the project picker: recent projects at the top (`*`), folders below to navigate and open a new one (`Enter` / `Ctrl+Enter`).

In a session: type a prompt, or `/test_dashboard`, `/security`, `/wiki`, `/model`, `/help`.

Tabs: `Ctrl+T` new session, `Ctrl+Tab` switch; while busy `Enter` steers, `Alt+Enter` queues.  
Slash commands and keys: [docs/usage.md](docs/usage.md).

UI language: `haratsan --locale ru ...` or `locale = "ru"` in toml.

## Docs

- [Usage](docs/usage.md) - launch flags, slash palette, keys, version, update
- [Agent](docs/agent.md) - coding vs tests, day-to-day work, plan mode, generate and fix tests
- [Config](docs/config.md)
- [Reference](docs/reference.md)
- [Contributing](CONTRIBUTING.md).

[Русский](README-ru.md)
