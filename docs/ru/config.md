# Конфиг `tester.toml`

Один файл: **`~/.tester/tester.toml`** (или `$TESTER_HOME/tester.toml`).  
Создаётся при первом запуске. **Нет** per-project overlay.

Model / active provider **не** в toml:

- `~/.tester/model`
- `~/.tester/provider`

Workflows только в **`~/.tester/workflows/`** (секции `[workflows]` нет).

## Минимальный пример

```toml
locale = "ru"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"

[run]
agent_auto_approve = true
allow_docker = false

[agent]
mode = "coding"

[analysis]
embeddings = false

[security]
enabled = true
deep = false
fetch_advisories = false
```

## Полный справочник (дефолты)

```toml
locale = "en"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""

[llm]
max_tokens = 4096
timeout_secs = 120

[tests.ui]
framework = "playwright"
base_url = "http://127.0.0.1:3000"
# start = "npm run dev"

[run]
repair_attempts = 3
timeout_secs = 120
allow_docker = false
max_context_chars = 24000
android_opt_in = false
agent_deadline_secs = 600
concurrency = 1
max_items = 50
agent_auto_approve = true

[analysis]
index = true
graph = true
embeddings = false
embeddings_model = ""
max_map_tokens = 2000
semantic_top_k = 8
grep_max_hits = 50

[security]
enabled = true
deep = false
fetch_advisories = false
severities = ["critical", "high", "medium", "low", "info"]
auto_patch = false
disabled_rules = []
max_files = 4000

[documents]
ocr_lang = "eng+rus"
cache = true

[agent]
mode = "coding"                  # coding | tests

[git]
platform = "github"
auto_stage = false
auto_rebase = false
squash_prefs = false

[mcp]
enabled = false
required = []
disabled = []
# [mcp.servers.example]
# url = "http://127.0.0.1:3000/mcp"
# approval_mode = "once"

[web]
# search_url = "https://..."

[ssh]
mode = "ask"

[permissions]
tool_allowlist = []
tool_denylist = []
```

Неизвестные ключи в секциях -> ошибка загрузки.

## Когда нужен LLM

**Нужен:** TUI / `--plain` промпты; `/tests` generate·run·repair; `/wiki` analyze (по умолчанию); security-патчи с LLM.

**Не нужен:** `/scan` / `/plan`, `/security` scan без LLM-патча, `ui init`, `models`, `providers`, части `doctor`.

См. [modes.md](modes.md) [getting-started.md](getting-started.md).
