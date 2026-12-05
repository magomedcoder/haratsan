# Getting started

## Install

### Release binary

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/tester/main/install.sh | sh
```

Installs into `~/.local/bin`. On Linux the installer prefers the **static musl** build so the binary does not depend on the host glibc version.

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/tester/main/install.cmd && install.cmd
```

### Build from source

```bash
cargo build --release -p tester
# binary: target/release/tester
```

### Completions

```bash
tester completions bash|zsh|fish
```

## Configure an LLM

Tester talks to an **OpenAI-compatible** HTTP API only (llama.cpp server, vLLM, OpenRouter, ...). There is no built-in GGUF runtime.

On first run Tester creates `~/.tester/tester.toml`. Minimal setup:

```toml
locale = "en"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""
```

```bash
# example local server
llama-server -m ./model.gguf --port 8080

tester models          # list ids from GET /v1/models
tester --model <id>    # persist to ~/.tester/model
tester providers       # list [[providers]]
```

Active provider id: `~/.tester/provider` (or the only entry in `[[providers]]`).

Full keys: [config.md](config.md).

## First session (TUI)

Interactive work is the TUI - not `tester test ...` / `agent` / `security` one-shots.

```bash
# Coding agent
tester /path/to/project

# Tests mode (write policy + /tests pipeline)
tester /path/to/project --mode tests

# Health (utility CLI)
tester doctor /path/to/project
```

In the TUI: type a prompt, or `/tests`, `/security`, `/wiki`, `/model`, `/help`.  
Slash commands and keys: [ui.md](ui.md).

UI language: `tester --locale ru ...` or `locale = "ru"` in toml / `TESTER_LOCALE`.

## What next

- [Modes](modes.md) - coding vs tests, plan mode
- [Coding](coding.md) - day-to-day agent work
- [Testing](testing.md) - generate and fix tests
- [TUI](ui.md) - slash palette and keys
- [CLI utils](cli.md) - doctor, models, version, init
