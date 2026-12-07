# Config `haratsan.toml`

Single file: **`~/.haratsan/haratsan.toml`** (or `$HARATSAN_HOME/haratsan.toml`).  
Created on first run if missing. **No** per-project overlay (a `haratsan.toml` in the repo is ignored).

Model and active provider are **not** stored in toml:

- `~/.haratsan/model` - last `--model` / `/model`
- `~/.haratsan/provider` - active `[[providers]].id`

Workflows live only in **`~/.haratsan/workflows/`** (no `[workflows]` section).

## Minimal example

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

[agent]
mode = "coding"

[analysis]
embeddings = false

[security]
enabled = true
deep = false
fetch_advisories = false
```

## Full reference (defaults)

```toml
locale = "en" # en | ru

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
# optional binary paths (otherwise PATH)
ocr_lang = "eng+rus"
cache = true

[agent]
mode = "coding" # coding | tests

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
# approval_mode = "once"         # once | always | never

[web]
# search_url = "https://..."

[ssh]
mode = "ask"                     # ask | allow | off

[permissions]
tool_allowlist = []
tool_denylist = []
```

Unknown keys in these sections fail loading (`deny_unknown_fields`).

## Section notes

| Section         | Notes                                                                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `[[providers]]` | OpenAI-compat only today. Switch with `haratsan providers` / `~/.haratsan/provider`                                             |
| `[run]`         | Agent limits + `agent_auto_approve` (Write/Shell without confirm). `max_context_chars` also drives TUI context gauge (~chars/4) |

| `[agent].mode`          | See [modes.md](modes.md)                                                            |
| `[analysis].embeddings` | Opt-in `/search` semantic (needs embeddings API)                                    |
| `[mcp]`                 | Enable + `servers` map; slash `/mcp`                                                |
| `[documents]`           | PDF/office/OCR for `/show_file` / `/convert`                                        |
| `[permissions]`         | Tool allow/deny lists                                                               |

## When LLM is required

**Needed:** TUI / `--plain` agent prompts; `/tests` generate·run·repair; `/wiki` analyze (default); security patch drafts that need LLM.

**Not needed:** `/scan` / `/plan` (coverage plan), `/security` scan without LLM patch, `ui init`, `models`, `providers`, `doctor` toolchain/host parts.
