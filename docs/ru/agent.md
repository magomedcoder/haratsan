# Агент

Используйте Haratsan как консольный coding-агент: читает репозиторий, меняет файлы, запускает команды, генерирует и чинит тесты - через OpenAI-compatible модель.

## Запуск

```bash
haratsan -w /путь/к/проекту # TUI (по умолчанию)
haratsan -w /путь/к/проекту --mode coding
haratsan -w /путь/к/проекту --mode tests
haratsan -w /путь/к/проекту --dry-run
haratsan -w /путь/к/проекту --session <id>
```

Полный список флагов: [usage.md](usage.md).  
`--plain` открывает классический REPL вместо TUI (запасной режим).

## Режим агента: `coding` vs `tests`

| Режим                     | Как задать                      | Смысл                                                                       |
| ------------------------- | ------------------------------- | --------------------------------------------------------------------------- |
| **coding** (по умолчанию) | `--mode coding`, `/mode coding` | Агент может править production-исходники (с path escape / denylist)         |
| **tests**                 | `--mode tests`, `/mode tests`   | Запись через тестовые пути адаптера языка (`path_allowed` / `suggest_path`) |

В TUI: `/mode` показывает текущий; `/mode coding|tests` переключает. Для конвейера тестов - `/tests`.

## Голос

`/voice on` включает слух и озвучку в TUI. `/voice off` выключает их. `/voice` и `/voice status` показывают текущее состояние. Речь и набор идут в того же агента `coding` / `tests`: slash, `!shell`, tools, permissions и история сессии. `/voice on` и `/voice status` скачивают `libvosk` в `~/.haratsan/lib` и модели STT/TTS в `~/.cache/vosk`, если их ещё нет. При первом запуске TUI показывает ход скачивания и распаковки. STT скачивает точную модель: `vosk-model-ru-0.42` для русского и `vosk-model-en-us-0.22` для английского. В чате остаётся полный ответ агента. Вслух звучит простая версия финального текста. Пока звучит ответ, STT ждёт окончания реплики. Пока идёт agent job, сказанная фраза направляет текущий ход, как Enter. Запись и shell подтверждаются обычным TUI `y` / `n`. Справа в статус-баре видна фаза голоса. Живой текст STT показывается над composer. `/voice status` показывает, слышит ли режим, микрофон, динамики, `libvosk` и модели STT/TTS. Подкоманды: `on` / `off` / `status` / `devices`. `/voice devices` открывает TUI-выбор микрофона и динамиков. Пока открыт TUI, в `~/.haratsan/logs/tui.log` пишутся только ошибки.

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
8. Смотрите `/diff`, `/branch`, коммит через агент или git slash.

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
| Security  | `/security` - explain -> review patch -> apply                                                                                                                                       |
| Тесты     | `/tests`, `/mode tests`                                                                                                                                                              |
| Wiki      | `/wiki`                                                                                                                                                                              |
| MCP / SSH | при включении в конфиге                                                                                                                                                              |

Полный список slash: [usage.md](usage.md).

## Тестирование

Haratsan может **генерировать, прогонять и чинить** тесты (unit, integration, UI, contract) из TUI в `--mode tests` (slash `/tests`, `/plan`, agent tools).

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

| Slash / клавиша | Роль                                                                        |
| --------------- | --------------------------------------------------------------------------- |
| `/tests` [kind] | Overlay: scan -> plan; `g` generate, `t` run, `f` fix failed, `a` full      |
| `/scan`         | Профиль проекта                                                             |
| `/plan` [kind]  | Построить/сохранить coverage-план (`~/.haratsan/projects/<hash>/plan.json`) |
| `/test`         | Запустить test-команду проекта                                              |
| промпт / `/run` | Агент с `write_test` / `run_tests` / `repair_test`                          |

Цепочка внутри:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Write policy адаптера предпочитает тестовые пути вместо production вроде `src/lib.rs`.

### UI e2e

```bash
haratsan -w /web-app --mode tests
# /ui init
# /ui doctor
# дальше /tests ui  или попросите агента про Playwright coverage
```

UI target берётся из `playwright.config` `use.baseURL` (обязателен). Если приложение не отвечает, Haratsan может запустить `dev` / `start` из `package.json`.

### Wiki -> UI-сценарии

В TUI: overlay `/wiki` (`status` / `sync` / `analyze` / `run`).  
Кэш в `~/.haratsan/projects/<hash>/wiki/`. См. [usage.md](usage.md).

### Doctor

В TUI: `/doctor`. Проверяет LLM, toolchain, UI, опционально android/docker, security rules, documents, STT/TTS, затем host inventory. TUI показывает полный отчёт.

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
2. Агент вызывает `propose_plan` (или вы - `/propose_plan`)
3. Одобрить: `/plan_mode approve` (или overlay **a**) / отклонить: `/plan_mode reject`

```text
/plan_mode on|off|approve|reject
/plan_mode          # toggle
```

Это отдельно от `/plan` / `/tests` coverage-плана (`~/.haratsan/projects/<hash>/plan.json`).

## Permissions

Управляет подтверждениями для tools **Write** и **Shell**.

| Режим      | Смысл                                                                      |
| ---------- | -------------------------------------------------------------------------- |
| `auto`     | Approve writes/shell (по умолчанию при `run.agent_auto_approve = true`)    |
| `prompt`   | Спрашивать каждый раз                                                      |
| `readonly` | Отказ в запись без confirm (типичный старт TUI, если auto_approve = false) |
| `dry-run`  | Симуляция; без side effects                                                |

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
