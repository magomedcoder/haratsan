# Режимы

## Agent mode: `coding` vs `tests`

| Режим                     | Как задать                      | Смысл                                                                       |
| ------------------------- | ------------------------------- | --------------------------------------------------------------------------- |
| **coding** (по умолчанию) | `--mode coding`, `/mode coding` | Агент может править production-исходники (с path escape / denylist)         |
| **tests**                 | `--mode tests`, `/mode tests`   | Запись через тестовые пути адаптера языка (`path_allowed` / `suggest_path`) |

```bash
haratsan --mode coding /проект
haratsan --mode tests /проект
```

В TUI: `/mode` показывает текущий; `/mode coding|tests` переключает. Для конвейера тестов - `/tests`.

## Цикл агента (write-first)

В `coding` и `tests` агент инструктирован:

1. **Уточнять** неясные цели/пути/ограничения вопросами в чате (без tools в этом ходе).
2. **Исследовать**, затем **писать файлы** через tools (`write_file` / `apply_patch` / `write_test`) - не выкладывать полные исходники в чат.
3. **Проверять** (`run_tests` / `run_argv`), при падении чинить до зелёного или лимита.
4. **Кратко резюмировать** (пути + статус проверок).

На уточняющие вопросы отвечайте следующим сообщением в чате. Лимитов на число ходов/tool calls **нет** (до завершения или cancel). Wall clock и repair-лимиты заданы в коде.

## Plan mode

Временный режим «explore, затем предложи план»:

1. `/plan_mode on` - запись заблокирована; доступны read/analysis/git/web/wiki/docs/MCP/`propose_plan`
2. Агент вызывает `propose_plan` (или вы - `/propose_plan`)
3. Одобрить: `/plan_mode approve` (или overlay **a**) / отклонить: `/plan_mode reject`

```text
/plan_mode on|off|approve|reject
/plan_mode          # toggle
```

Не путать с `/plan` / `/tests` coverage-планом (`.haratsan/plan.json`).

## Permissions

Управляет подтверждениями для tools **Write** и **Shell**.

| Режим      | Смысл                                                                      |
| ---------- | -------------------------------------------------------------------------- |
| `auto`     | Approve writes/shell (по умолчанию при `run.agent_auto_approve = true`)    |
| `prompt`   | Спрашивать каждый раз (CLI)                                                |
| `readonly` | Отказ в запись без confirm (типичный старт TUI, если auto_approve = false) |
| `dry-run`  | Симуляция; без side effects                                                |

```bash
# Запуск TUI в dry-run
haratsan /проект --dry-run

# TUI
/permissions
/permissions auto|prompt|readonly
/permissions show
```

Также в конфиге:

```toml
[run]
agent_auto_approve = true

[permissions]
tool_allowlist = []   # пусто = все tools не из denylist разрешены
tool_denylist = []
```

Выход за корень проекта всегда падает (exit `5`), независимо от approve.

## Связанное

- [Coding](coding.md) [Тестирование](testing.md) [Конфиг](config.md) [Справка](reference.md)
