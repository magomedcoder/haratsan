# Coding-агент

Консольный агент: читает репозиторий, меняет файлы, запускает команды, открывает PR - через OpenAI-compatible модель.

## Запуск

```bash
haratsan /путь/к/проекту              # TUI (по умолчанию)
haratsan /путь/к/проекту --mode coding
haratsan /путь/к/проекту --dry-run
haratsan /путь/к/проекту --session <id>
```

Флаги: `--model`, `--mode`, `--dry-run`, `--session`, `--locale`.  
`--plain` - classic REPL вместо TUI (запасной режим).

Режимы: [modes.md](modes.md).

## Типичный поток (TUI)

1. Открыть проект -> `/model` при необходимости.
2. Контекст: `@src/foo.rs`, `@SymbolName`.
3. Промпт или `/run ...`.
4. Если агент задал уточняющие вопросы - ответьте следующим сообщением.
5. Пока идёт job: `Enter` - steer текущего хода; `Alt+Enter` - в очередь **pending** (`/pending list|delete N|clear`).
6. Approve Write/Shell (`y`/`n`), если нужно.
7. Агент пишет на диск tools’ами, гоняет проверки, даёт краткий итог.
8. `/diff`, `/branch`, коммит через агент/git.

Параллельно: `Ctrl+T` / `/tab` - ещё одна вкладка на том же проекте; `Ctrl+Tab` - переключение. У каждой вкладки свой job.

См. [modes.md](modes.md) § Цикл агента (write-first). Клавиши: [ui.md](ui.md).

## Возможности

Файлы, git/forge, shell (whitelist), анализ (`/map`, `/symbol`, `/search` hybrid, `/index`; tools `lexical_search`, `prepare_edit_context`, `explore_project`), документы (`/show_file`, `/convert`), `/security`, `/tests`, `/wiki`, MCP/SSH при конфиге.  
Полный slash: [ui.md](ui.md).

## Безопасные привычки

- Крупные изменения: `/plan_mode on` -> review -> approve.
- `--dry-run` или `/permissions readonly` при исследовании.
- `agent_auto_approve = false`, если нужен confirm на каждую запись.

## Сессии

`--session <id>` или в TUI: `/session`, `/session new`, `/tab`, `/prune ...`.  
`/session` меняет чат в текущей вкладке (во время job - откройте `/tab`).  
`/recent` - **проекты**, не чаты.

Дальше: [testing.md](testing.md) [ui.md](ui.md) [cli.md](cli.md).
