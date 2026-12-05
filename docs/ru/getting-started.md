# Быстрый старт

## Установка

### Релизный бинарник

```bash
curl -fsSL https://raw.githubusercontent.com/magomedcoder/tester/main/install.sh | sh
```

Ставит в `~/.local/bin`. На Linux предпочитает **static musl**, чтобы не зависеть от версии glibc хоста.

Windows (cmd):

```bat
curl -fsSL -o install.cmd https://raw.githubusercontent.com/magomedcoder/tester/main/install.cmd && install.cmd
```

### Сборка из исходников

```bash
cargo build --release -p tester
# бинарник: target/release/tester
```

### Completions

```bash
tester completions bash|zsh|fish
```

## Настройка LLM

Только **OpenAI-compatible** HTTP API (llama.cpp server, vLLM, OpenRouter, ...). Встроенного GGUF runtime нет.

При первом запуске создаётся `~/.tester/tester.toml`:

```toml
locale = "ru"

[[providers]]
id = "llamacpp"
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
```

```bash
llama-server -m ./model.gguf --port 8080
tester models
tester --model <id>
tester providers
```

Полный конфиг: [config.md](config.md).

## Первая сессия (TUI)

Интерактив - через TUI, не через `tester test ...` / `agent` / `security`.

```bash
tester /путь/к/проекту
tester /путь/к/проекту --mode tests
tester doctor /путь/к/проекту
```

В TUI: промпт или `/tests`, `/security`, `/wiki`, `/model`, `/help`.  
Slash и клавиши: [ui.md](ui.md).

Язык UI: `--locale ru` / `locale = "ru"` / `TESTER_LOCALE`.

## Дальше

- [Режимы](modes.md) [Coding](coding.md) [Тестирование](testing.md) [TUI](ui.md) [CLI-утилиты](cli.md)
