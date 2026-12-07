# Конфиг `haratsan.toml`

Один файл: **`~/.haratsan/haratsan.toml`** (или `$HARATSAN_HOME/haratsan.toml`).  
Создаётся при первом запуске. **Нет** per-project overlay.

Model и активный provider выбираются в TUI (`/model`) или CLI (`--model`, `haratsan models` / `providers`).

Workflows только в **`~/.haratsan/workflows/`**.

## Пример

```toml
locale = "ru"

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
# Stdio:
# command = "npx"
# args = ["-y", "@modelcontextprotocol/server-filesystem", "."]

# optional
# [permissions]
# tool_allowlist = []
# tool_denylist = []
```

Неизвестные ключи ломают загрузку (`deny_unknown_fields`).

## Что остаётся в toml

| Ключ                       | Смысл                                                            |
| -------------------------- | ---------------------------------------------------------------- |
| `locale`                   | `en` \| `ru`                                                     |
| `[[providers]]`            | OpenAI-compat LLM (failover = остальные провайдеры после active) |
| `[run].agent_auto_approve` | Авто-approve Write/Shell                                         |
| `[run].allow_docker`       | Docker tools                                                     |
| `[run].android_opt_in`     | Android instrumented tests                                       |
| `[mcp]`                    | MCP (HTTP `url` или stdio `command`/`args`)                      |
| `[permissions]`            | allow/deny списки tools                                          |

## Built-in (не в toml)

- LLM: `max_tokens`, таймауты, reconnect + failover провайдеров
- Лимиты run: repair, timeout, context, deadline, `max_items`
- Analysis: index + graph; AST chunking (tree-sitter + `fallback`) как общий вход индекса; embeddings opt-in
- Security / documents / git / SSH / web - код
- Tool packs по режиму (`coding` / `tests`)

См. [modes.md](modes.md), [getting-started.md](getting-started.md).
