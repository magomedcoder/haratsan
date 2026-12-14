# Быстрый старт

## Установка

### Релизный бинарник

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.sh | sh
```

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/haratsan/main/install.cmd && install.cmd
```

### Сборка из исходников

```bash
cargo build --release -p haratsan
# бинарник: target/release/haratsan
```

### Completions

```bash
haratsan completions bash|zsh|fish
```

## Настройка LLM

Haratsan говорит только с **OpenAI-compatible** HTTP API (llama.cpp server, vLLM, OpenRouter, ...). Встроенного GGUF runtime нет.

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
haratsan models
haratsan --model <id>
haratsan providers
```

Id активного провайдера: `~/.haratsan/provider` (или единственная запись в `[[providers]]`).

Полные ключи: [config.md](config.md).

## Первая сессия (TUI)

Интерактивная работа - через TUI, не через `haratsan test ...` / `agent` / `security` one-shot.

```bash
# Picker проектов (недавние + обзор / открыть новый)
haratsan

# Или сразу путь
haratsan /путь/к/проекту

# Режим tests (write policy + конвейер /tests)
haratsan /путь/к/проекту --mode tests

# Health (служебный CLI)
haratsan doctor /путь/к/проекту
```

При первом запуске TUI (нет `locale` в `~/.haratsan/haratsan.toml` и нет `--locale` / `HARATSAN_LOCALE`) Haratsan спрашивает язык интерфейса (English / Русский) и сохраняет выбор.  
Без пути затем открывается **picker проектов**: сверху недавние (`*`), ниже папки - выбрать и открыть новый (`Enter` / `Ctrl+Enter`).  
В сессии: промпт или `/tests`, `/security`, `/wiki`, `/model`, `/help`.  
Вкладки: `Ctrl+T` - новая сессия, `Ctrl+Tab` - переключение; во время работы `Enter` - steer, `Alt+Enter` - очередь.  
Slash и клавиши: [ui.md](ui.md).

Язык UI также: `haratsan --locale ru ...` или `locale = "ru"` в toml / `HARATSAN_LOCALE`.

## Дальше

- [Режимы](modes.md) - coding vs tests, plan mode
- [Coding](coding.md) - повседневная работа агента
- [Тестирование](testing.md) - генерация и починка тестов
- [TUI](ui.md) - slash-палитра и клавиши
- [CLI-утилиты](cli.md) - doctor, models, version, update, init
