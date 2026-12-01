# Coding-агент

Консольный агент: читает репозиторий, меняет файлы, запускает команды, открывает PR - через OpenAI-compatible модель.

## Запуск

```bash
tester /путь/к/проекту
tester chat /путь/к/проекту
tester agent /путь/к/проекту "отрефактори X и предложи commit message"
```

Флаги: `--model`, `--mode coding`, `--dry-run`, `--session`, `--locale`.  
Режимы: [modes.md](modes.md).

## Типичный поток (TUI)

1. Открыть проект -> `/model` при необходимости.
2. Контекст: `@src/foo.rs`, `@SymbolName`.
3. Промпт или `/run ...`.
4. Если агент задал уточняющие вопросы - ответьте следующим сообщением (отдельная команда не нужна).
5. Approve Write/Shell (`y`/`n`), если нужно.
6. Агент пишет на диск tools’ами, гоняет проверки, даёт краткий итог (не простыню кода).
7. `/diff`, `/branch`, коммит через агент/git.

Очередь пока идёт job: `/pending ...`.

См. [modes.md](modes.md) § Цикл агента (write-first).

## Возможности

Файлы, git/forge, shell (whitelist), анализ (`/map`, `/symbol`, `/search`), документы, security, MCP/SSH при конфиге.  
Полный slash: [ui.md](ui.md).

## Безопасные привычки

- Крупные изменения: `/plan_mode on` -> review -> approve.
- `--dry-run` или `/permissions readonly` при исследовании.
- `agent_auto_approve = false`, если нужен confirm на каждую запись.

## One-shot

```bash
tester agent /проект "почини падающие unit" --mode tests --json
tester agent /проект "кратко что изменилось" --dry-run
```

Сессии: `tester sessions list`, `/session`, `/recent` - это **проекты**.

Дальше: [testing.md](testing.md) [cli.md](cli.md).
