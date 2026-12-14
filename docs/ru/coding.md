# Coding-агент

Используйте Haratsan как консольный coding-агент: читает репозиторий, меняет файлы, запускает команды - через OpenAI-compatible модель.

## Запуск

```bash
haratsan /путь/к/проекту              # TUI (по умолчанию)
haratsan /путь/к/проекту --mode coding
haratsan /путь/к/проекту --dry-run
haratsan /путь/к/проекту --session <id>
```

Полезные флаги: `--model`, `--mode`, `--dry-run`, `--session`, `--locale`.  
`--plain` открывает классический REPL вместо TUI (запасной режим).

См. [режимы](modes.md) для `coding` vs `tests` и plan mode.

## Типичный поток (TUI)

1. Открыть проект -> при необходимости выбрать модель через `/model`.
2. Контекст: `@src/foo.rs` или `@SymbolName`.
3. Запрос на естественном языке или `/run <prompt>`.
4. Если агент задал уточняющие вопросы - ответьте следующим сообщением (отдельной команды нет).
5. Пока идёт job, можно печатать: `Enter` - steer текущего хода; `Alt+Enter` - в очередь **pending** после прогона (`/pending list|delete N|clear`).
6. Approve Write/Shell, если permissions требуют (`y` / `n`).
7. Агент пишет на диск через tools, гоняет проверки, даёт краткий итог (не простыню кода).
8. Смотрите `/diff`, `/branch`, коммит через агент или git slash.

Параллельно: `Ctrl+T` / `/tab` - ещё одна вкладка сессии на том же проекте; `Ctrl+Tab` - переключение. У каждой вкладки свой agent job.

См. [modes.md](modes.md) § Цикл агента (write-first). Полные клавиши: [ui.md](ui.md).

## Возможности

| Область   | Примеры                                                                                                                                                                   |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Файлы     | read, grep, write, patch, move, delete (внутри корня проекта)                                                                                                             |
| Git       | status, diff, commit, push/pull, branch, ... (только стандартный git)                                                                                                     |
| Shell     | whitelist argv tools; Docker только если `run.allow_docker`                                                                                                               |
| Анализ    | `/map`, `/symbol`, `/refs`, `/search` (hybrid), `/index`; tools `lexical_search`, `prepare_edit_context`, `explore_project`; IndexService в `.haratsan/workspace/<hash>/` |
| Документы | `/show_file`, `/convert` (PDF/office/OCR)                                                                                                                                 |
| Security  | `/security` - explain -> review patch -> apply                                                                                                                            |
| Тесты     | `/tests`, `/mode tests`                                                                                                                                                   |
| Wiki      | `/wiki`                                                                                                                                                                   |
| MCP / SSH | при включении в конфиге                                                                                                                                                   |

Полный список slash: [ui.md](ui.md).

## Безопасные привычки

- Для крупных изменений: `/plan_mode on` -> review плана -> approve.
- Используйте `--dry-run` или `/permissions readonly` при исследовании.
- Держите `agent_auto_approve = false`, если нужен confirm на каждую запись.
- Секреты: не вставляйте ключи в чат; findings в security-отчётах редактируются.

## Сессии

Открытие: `--session <id>` или в TUI: `/session`, `/session new`, `/tab`, `/prune ...`.  
`/session` переключает чат внутри текущей вкладки (во время job заблокировано - откройте `/tab`).  
`/recent` - список **проектов**, не чатов.

## Дальше

- [Режимы](modes.md) [Тестирование](testing.md) [TUI](ui.md) [CLI-утилиты](cli.md)
