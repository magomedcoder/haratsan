# Config `haratsan.toml`

Single file: **`~/.haratsan/haratsan.toml`**.  
Created on first run if missing. **No** per-project overlay.

Model is chosen in the TUI (`/model`) or CLI (`--model`). `/providers` lists configured providers.

Workflows: **`~/.haratsan/workflows/`** only.

## Example

```toml
locale = "en"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""

[run]
agent_auto_approve = true
allow_docker = false
# android_opt_in = false

[mcp]
enabled = false
# [mcp.servers.example]
# url = "http://127.0.0.1:3000/mcp"
# approval_mode = "once"         # once | always | never
# Stdio alternative:
# command = "npx"
# args = ["-y", "@modelcontextprotocol/server-filesystem", "."]

# optional
# [permissions]
# tool_allowlist = []
# tool_denylist = []

# [keybinds]
# command_palette = "ctrl+p"
# history_prev = "ctrl+n"
```

Unknown keys fail loading (`deny_unknown_fields`).

## What stays configurable

| Key                        | Meaning                                                                 |
| -------------------------- | ----------------------------------------------------------------------- |
| `locale`                   | `en` \| `ru` (first TUI launch asks if unset; also `--locale` / `LANG`) |
| `[[providers]]`            | OpenAI-compat LLM endpoints (failover order = list after active)        |
| `[run].agent_auto_approve` | Auto-approve Write/Shell (TUI `/permissions` can still change session)  |
| `[run].allow_docker`       | Docker tools                                                            |
| `[run].android_opt_in`     | Android instrumented tests                                              |
| `[mcp]`                    | MCP servers (HTTP `url` or stdio `command`/`args`)                      |
| `[permissions]`            | Optional tool allow/deny lists                                          |
| `[keybinds]`               | TUI key overrides, e.g. `command_palette = "ctrl+p"`                    |

## Built-in (not in toml)

- LLM: `max_tokens`, connect/idle/request timeouts, stream reconnect + provider failover
- Run limits: repair attempts, command timeout, context size, agent deadline, plan `max_items`
- Analysis: index + graph on; IndexService (Merkle + AST chunks + sparse lexical + opt-in embeddings); embeddings off until enabled
- Security scan defaults; deep/advisories via `/security` tools
- Documents: PATH binaries, `eng+rus` OCR, cache on
- Git: no auto-stage / auto-rebase
- SSH: `ask`; web search: built-in default engine
- Tool packs by mode (`coding` vs `tests`)

## When LLM is required

**Needed:** TUI / `--plain` prompts; `/test_dashboard` generate·run·repair; `/wiki` analyze; LLM security patches; `/voice` spoken answers.  
**Not needed:** `/test_scan` / `/test_plan`, `/security` scan without LLM patch, `/test_ui init`, `/model`, `/providers`, parts of `/doctor`.

See [agent.md](agent.md) [README](../README.md).
