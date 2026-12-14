# Конфиг `haratsan.toml`

Один файл: **`~/.haratsan/haratsan.toml`** (или `$HARATSAN_HOME/haratsan.toml`).  
Создаётся при первом запуске, если отсутствует. **Нет** per-project overlay.

Model и активный provider выбираются в TUI (`/model`) или CLI (`--model`, `haratsan models` / `providers`).

Workflows: только **`~/.haratsan/workflows/`**.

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
# Stdio-альтернатива:
# command = "npx"
# args = ["-y", "@modelcontextprotocol/server-filesystem", "."]

# optional
# [permissions]
# tool_allowlist = []
# tool_denylist = []
```

Неизвестные ключи ломают загрузку (`deny_unknown_fields`).

## Что остаётся настраиваемым

| Ключ                       | Смысл                                                                                                  |
| -------------------------- | ------------------------------------------------------------------------------------------------------ |
| `locale`                   | `en` \| `ru` (при первом TUI спрашивает, если не задан; также `--locale` / `HARATSAN_LOCALE` / `LANG`) |
| `[[providers]]`            | OpenAI-compat LLM endpoints (failover = список после active)                                           |
| `[run].agent_auto_approve` | Авто-approve Write/Shell (TUI `/permissions` всё ещё может менять сессию)                              |
| `[run].allow_docker`       | Docker tools                                                                                           |
| `[run].android_opt_in`     | Android instrumented tests                                                                             |
| `[mcp]`                    | MCP-серверы (HTTP `url` или stdio `command`/`args`)                                                    |
| `[permissions]`            | Опциональные allow/deny списки tools                                                                   |

## Built-in (не в toml)

- LLM: `max_tokens`, connect/idle/request timeouts, stream reconnect + failover провайдеров
- Лимиты run: repair-попытки, timeout команд, размер контекста, deadline агента, plan `max_items`
- Analysis: index + graph включены; IndexService (Merkle + AST chunks + sparse lexical + opt-in embeddings); embeddings выключены, пока не включите
- Defaults security scan; deep/advisories через `/security` tools
- Documents: бинарники из PATH, OCR `eng+rus`, кэш включён
- Git: без auto-stage / auto-rebase
- SSH: `ask`; web search: встроенный engine по умолчанию
- Tool packs по режиму (`coding` vs `tests`)

## Когда нужен LLM

**Нужен:** TUI / `--plain` промпты; `/tests` generate·run·repair; `/wiki` analyze; LLM security-патчи.  
**Не нужен:** `/scan` / `/plan`, `/security` scan без LLM-патча, `ui init`, `models`, `providers`, части `doctor`.

См. [modes.md](modes.md) [getting-started.md](getting-started.md).
