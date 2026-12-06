# Режимы

## Agent mode: `coding` vs `tests`

| Режим                     | Как задать                                      | Смысл                                    |
| ------------------------- | ----------------------------------------------- | ---------------------------------------- |
| **coding** (по умолчанию) | `--mode coding`, `[agent] mode`, `/mode coding` | Можно править production (с path policy) |
| **tests**                 | `--mode tests`, `mode = "tests"`, `/mode tests` | Запись через пути тестов адаптера        |

```bash
haratsan --mode coding /проект
haratsan --mode tests /проект
```

В TUI/REPL: `/mode`, `/mode coding|tests`.

```toml
[agent]
mode = "coding"
```

## Цикл агента (write-first)

В `coding` и `tests` агент:

1. **Уточняет** неясную цель/пути/ограничения вопросами в чате (без tools в этом ходе).
2. **Исследует**, затем **пишет в файлы** tools’ами (`write_file` / `apply_patch` / `write_test`) - не выкладывает полные исходники в чат.
3. **Проверяет** (`run_tests` / `run_argv`), при падении чинит до зелёного или лимита.
4. **Кратко резюмирует** (пути + статус проверок).

На вопросы отвечайте следующим сообщением в чате. Лимитов на число ходов/tool calls **нет** (до завершения или cancel). Опционально wall clock: `[run] agent_deadline_secs`. У пайплайна тестов по-прежнему `repair_attempts`.

## Plan mode

1. `/plan_mode on` - запись заблокирована
2. Агент вызывает `propose_plan` (или `/propose_plan`)
3. `/plan_mode approve` или `reject`

Не путать с `/plan` / `/tests` (coverage-план `.haratsan/plan.json`).

## Permissions

| Режим      | Смысл                                                  |
| ---------- | ------------------------------------------------------ |
| `auto`     | Авто-approve Write/Shell (`agent_auto_approve = true`) |
| `prompt`   | Спрашивать каждый раз                                  |
| `readonly` | Отказ в запись без confirm                             |
| `dry-run`  | Без side effects                                       |

```text
/permissions
/permissions auto|prompt|readonly
```

```toml
[run]
agent_auto_approve = true
```

Выход за корень проекта всегда -> код `5`.

См. [coding.md](coding.md) [testing.md](testing.md) [config.md](config.md).
