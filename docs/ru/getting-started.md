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

Только **OpenAI-compatible** HTTP API (llama.cpp server, vLLM, OpenRouter, ...). Встроенного GGUF runtime нет.

При первом запуске создаётся `~/.haratsan/haratsan.toml`:

```toml
locale = "ru"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
```

```bash
haratsan models
haratsan --model <id>
haratsan providers
```

Полный конфиг: [config.md](config.md).

## Первая сессия (TUI)

Интерактив - через TUI, не через `haratsan test ...` / `agent` / `security`.

```bash
haratsan /путь/к/проекту
haratsan /путь/к/проекту --mode tests
haratsan doctor /путь/к/проекту
```

В TUI: промпт или `/tests`, `/security`, `/wiki`, `/model`, `/help`.  
Вкладки: `Ctrl+T` - новая сессия, `Ctrl+Tab` - переключение; во время работы `Enter` - steer, `Alt+Enter` - очередь.  
Slash и клавиши: [ui.md](ui.md).

Язык UI: `--locale ru` / `locale = "ru"` / `HARATSAN_LOCALE`.

## Дальше

- [Режимы](modes.md) [Coding](coding.md) [Тестирование](testing.md) [TUI](ui.md) [CLI-утилиты](cli.md)
