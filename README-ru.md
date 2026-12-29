# Haratsan

Консольный **coding-агент** с отдельным режимом **тестов** - генерация, прогон и починка тестов или правки проекта в чате.

## Установка

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.sh | sh
```

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.cmd && install.cmd
```

## Настройка LLM

Haratsan говорит только с **OpenAI-compatible** HTTP API (llama.cpp server, vLLM, OpenRouter, ...).

При первом запуске создаётся `~/.haratsan/haratsan.toml`. Минимальная настройка:

```toml
locale = "ru"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
# api_key = ""
```

```bash
haratsan --model <id>
# или в TUI: /model, /providers
```

Id активного провайдера: `~/.haratsan/provider` (или единственная запись в `[[providers]]`).

Полные ключи: [docs/ru/config.md](docs/ru/config.md).

## Первая сессия

Интерактивная работа - через TUI, не через `haratsan test ...` / `agent` / `security` one-shot.

```bash
# Picker проектов (недавние + обзор / открыть новый)
haratsan

# Или сразу путь
haratsan -w /путь/к/проекту

# Режим tests (write policy + конвейер /test_dashboard)
haratsan -w /путь/к/проекту --mode tests

# Health (в сессии)
# /doctor
```

При первом запуске (нет `locale` в `~/.haratsan/haratsan.toml` и нет `--locale`) Haratsan спрашивает язык интерфейса (English / Русский) и сохраняет выбор.

Без пути затем открывается picker проектов: сверху недавние (`*`), ниже папки - выбрать и открыть новый (`Enter` / `Ctrl+Enter`).  
В сессии: промпт или `/test_dashboard`, `/security`, `/wiki`, `/model`, `/help`.

Вкладки: `Ctrl+T` - новая сессия, `Ctrl+Tab` - переключение; во время работы `Enter` - steer, `Alt+Enter` - очередь.  
Slash и клавиши: [docs/ru/usage.md](docs/ru/usage.md).

Язык UI также: `haratsan --locale ru ...` или `locale = "ru"` в toml.

## Документация

- [Использование](docs/ru/usage.md) - флаги запуска, slash-палитра, клавиши, version, update
- [Агент](docs/ru/agent.md) - coding vs tests, повседневная работа, plan mode, генерация и починка тестов
- [Конфиг](docs/ru/config.md)
- [Справка](docs/ru/reference.md)
- [Contributing](CONTRIBUTING.md)

[English](README.md)
