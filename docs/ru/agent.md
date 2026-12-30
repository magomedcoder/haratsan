# Агент

Используйте Haratsan как консольный coding-агент: читает репозиторий, меняет файлы, запускает команды, генерирует и чинит тесты - через OpenAI-compatible модель.

## Запуск

```bash
haratsan -w /путь/к/проекту # TUI (по умолчанию)
haratsan -w /путь/к/проекту --mode coding
haratsan -w /путь/к/проекту --mode tests
haratsan -w /путь/к/проекту --dry-run
haratsan -w /путь/к/проекту --session <id>
haratsan daemon
haratsan -w /путь/к/проекту --server
```

Полный список флагов: [usage.md](usage.md).  
`--plain` открывает классический REPL вместо TUI (запасной режим).  
`haratsan daemon` держит агента в фоне. TUI, HTTP-клиенты и `haratsan acp` могут подключиться к той же сессии.

## Режим агента: `coding` vs `tests`

| Режим                     | Как задать                      | Смысл                                                                       |
| ------------------------- | ------------------------------- | --------------------------------------------------------------------------- |
| **coding** (по умолчанию) | `--mode coding`, `/mode coding` | Агент может править production-исходники (с path escape / denylist)         |
| **tests**                 | `--mode tests`, `/mode tests`   | Запись через тестовые пути адаптера языка (`path_allowed` / `suggest_path`) |

В TUI: `/mode` показывает текущий; `/mode coding|tests` переключает. Для конвейера тестов - `/test_dashboard`.

## Микрофон

`/mic on` включает слух с микрофона в TUI.
`/mic off` выключает его. `/mic` и `/mic status` показывают текущее состояние.
`/mic status` показывает, слышит ли режим, микрофон, `libvosk` и STT-модель.
Подкоманды: `on` / `off` / `status` / `devices`. `/mic devices` открывает TUI-выбор микрофона.

## Цикл агента (write-first)

В `coding` и `tests` агент инструктирован:

1. **Уточнять** неясные цели/пути/ограничения вопросами в чате (без tools в этом ходе).
2. **Исследовать**, затем **писать файлы** через tools (`write_file` / `apply_patch` / `write_test`) - не выкладывать полные исходники в чат.
3. **Проверять** (`run_tests` / `run_argv`), при падении чинить до зелёного или лимита.
4. **Кратко резюмировать** (пути + статус проверок).

На уточняющие вопросы отвечайте следующим сообщением в чате. Лимитов на число ходов/tool calls **нет** (до завершения или cancel). Wall clock и repair-лимиты заданы в коде.

## Типичный поток (TUI)

1. Открыть проект -> при необходимости выбрать модель через `/model`.
2. Контекст: `@src/foo.rs` или `@SymbolName`.
3. Запрос на естественном языке или `/run <prompt>`.
4. Если агент задал уточняющие вопросы - ответьте следующим сообщением (отдельной команды нет).
5. Пока идёт job, можно печатать: `Enter` - steer текущего хода; `Alt+Enter` - в очередь **pending** после прогона (`/pending list|delete N|clear`).
6. Approve Write/Shell, если permissions требуют (`y` / `n`).
7. Агент пишет на диск через tools, гоняет проверки, даёт краткий итог (не простыню кода).
8. Смотрите `/git diff`, `/git branch`, коммит через агент или `/git commit`.

Параллельно: `Ctrl+T` / `/tab` - ещё одна вкладка сессии на том же проекте; `Ctrl+Tab` - переключение. У каждой вкладки свой agent job.

Полные клавиши: [usage.md](usage.md).

## Возможности

| Область   | Примеры                                                                                                                                                                              |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Файлы     | read, grep, write, patch, move, delete (внутри корня проекта)                                                                                                                        |
| Git       | status, diff, commit, push/pull, branch, ... (только стандартный git)                                                                                                                |
| Shell     | whitelist argv tools; Docker только если `run.allow_docker`                                                                                                                          |
| Анализ    | `/map`, `/symbol`, `/refs`, `/search` (hybrid), `/index`; tools `lexical_search`, `prepare_edit_context`, `explore_project`; IndexService в `~/.haratsan/projects/<hash>/workspace/` |
| Документы | `/show_file`, `/convert` (PDF/office/OCR)                                                                                                                                            |
| Security  | `/security` - explain -> патч -> review; SARIF и аннотации GitHub                                                                                                                    |
| Тесты     | `/test_dashboard`, `/mode tests`                                                                                                                                                     |
| Wiki      | `/wiki`                                                                                                                                                                              |
| MCP / SSH | при включении в конфиге                                                                                                                                                              |

Полный список slash: [usage.md](usage.md).

## Тестирование

Haratsan может **генерировать, прогонять и чинить** тесты (unit, integration, UI, contract) из TUI в `--mode tests` (slash `/test_dashboard`, `/test_plan`, agent tools).

Поддерживаемые языки (адаптеры): Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

### Виды тестов

| Kind          | Роль                                                        |
| ------------- | ----------------------------------------------------------- |
| `unit`        | Изолированные проверки функций/методов                      |
| `integration` | IO / границы модулей                                        |
| `contract`    | API surface                                                 |
| `ui`          | E2E (обычно Playwright)                                     |
| `all`         | Раскрыть доступные capabilities (default для многих команд) |

### TUI-конвейер

```bash
haratsan -w /проект --mode tests
```

В TUI:

| Slash / клавиша          | Роль                                                                                |
| ------------------------ | ----------------------------------------------------------------------------------- |
| `/test_dashboard` [kind] | Dashboard: stack, `r` reproduce, `t` повтор, `f` repair, `Q` карантин, `e` coverage |
| `/test_scan`             | Профиль проекта                                                                     |
| `/test_plan` [kind]      | Построить/сохранить coverage-план (`~/.haratsan/projects/<hash>/plan.json`)         |
| `/test_run`              | Запустить test-команду проекта                                                      |
| промпт / `/run`          | Агент с `write_test` / `run_tests` / `repair_test`                                  |

Цепочка внутри:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Write policy адаптера предпочитает тестовые пути вместо production вроде `src/lib.rs`.

### UI e2e

```bash
haratsan -w /web-app --mode tests
# /test_ui init
# /test_ui doctor
# дальше /test_dashboard ui  или попросите агента про Playwright coverage
```

UI target берётся из `playwright.config` `use.baseURL` (обязателен). Если приложение не отвечает, Haratsan может запустить `dev` / `start` из `package.json`.

### Wiki -> UI-сценарии

В TUI: overlay `/wiki` (`status` / `sync` / `analyze` / `run` / `drift` / `update`).  
Кэш в `~/.haratsan/projects/<hash>/wiki/`. См. [usage.md](usage.md).

### Doctor

В TUI: `/doctor`. Проверяет LLM, toolchain, UI, опционально android/docker, security rules, documents, STT, затем host inventory. TUI показывает полный отчёт.

### Артефакты

| Путь                                               | Смысл                 |
| -------------------------------------------------- | --------------------- |
| `~/.haratsan/projects/<hash>/plan.json`            | Сохранённый план      |
| `~/.haratsan/projects/<hash>/last_repair.json`     | Состояние last repair |
| `~/.haratsan/projects/<hash>/traces/`              | Validation traces     |
| `~/.haratsan/projects/<hash>/repair-history.jsonl` | История repair        |

## Plan mode

Временный режим «explore, затем предложи план»:

1. `/plan_mode on` - запись заблокирована; доступны read/analysis/git/web/wiki/docs/MCP/`propose_plan`
2. Агент вызывает `propose_plan`
3. Одобрить: `/plan_mode approve` / отклонить: `/plan_mode reject`

```text
/plan_mode on|off|approve|reject
/plan_mode          # toggle
```

Это отдельно от `/test_plan` / `/test_dashboard` coverage-плана (`~/.haratsan/projects/<hash>/plan.json`).

## Permissions

Управляет подтверждениями для tools **Write** и **Shell**.

| Режим      | Смысл                                                                                                             |
| ---------- | ----------------------------------------------------------------------------------------------------------------- |
| `auto`     | Approve writes/shell (по умолчанию при `run.agent_auto_approve = true`); неразобранный shell всё равно спрашивает |
| `prompt`   | Спрашивать каждый раз; modal показывает argv, cwd и короткий diff                                                 |
| `readonly` | Отказ в запись без confirm (типичный старт TUI, если auto_approve = false)                                        |
| `dry-run`  | Симуляция; без side effects                                                                                       |

```bash
# Запуск TUI в dry-run
haratsan -w /проект --dry-run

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

- [Использование](usage.md) [Конфиг](config.md) [Справка](reference.md)
