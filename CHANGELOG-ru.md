# Changelog

## 0.2.0 - Dev

- Несколько сессий в одном TUI: вкладки с кэшем экрана, переключение `Ctrl+Tab` / `Ctrl+Shift+Tab`, новая вкладка - `Ctrl+T` или `/tab`.
- Параллельные агенты на одном проекте: у каждой вкладки свой `Job` и свой `session_id`; фоновые вкладки продолжают работать.
- Во время работы агента: `Enter` правит текущий ход (steer), `Alt+Enter` ставит prompt в очередь pending.
- Git worktrees в project picker (`->`): открыть, создать (`+` / `Ctrl+N`), удалить (`Del`).
- Graph analysis без heuristic/`graph.json`: query-слой в `code_graph` поверх `GraphStore`.
- Сохранение chat-сессии больше не переключает workspace `active_id` - меньше гонок между вкладками.
- Самообновление: `haratsan version` / `haratsan update` (+ `--check` / `--force`); в TUI `/version` и `/update`; мягкое уведомление, если на GitHub есть более новый релиз.

## v0.1.0 - 06-12-2026

- Первая сборка.
