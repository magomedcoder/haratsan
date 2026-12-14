# Тестирование

Haratsan может **генерировать, прогонять и чинить** тесты (unit, integration, UI, contract) из **TUI** в `--mode tests` (slash `/tests`, `/plan`, agent tools).

Поддерживаемые языки (адаптеры): Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

## Виды тестов

| Kind          | Роль                                                        |
| ------------- | ----------------------------------------------------------- |
| `unit`        | Изолированные проверки функций/методов                      |
| `integration` | IO / границы модулей                                        |
| `contract`    | API surface                                                 |
| `ui`          | E2E (обычно Playwright)                                     |
| `all`         | Раскрыть доступные capabilities (default для многих команд) |

## TUI-конвейер

```bash
haratsan /проект --mode tests
```

В TUI:

| Slash / клавиша | Роль                                                                   |
| --------------- | ---------------------------------------------------------------------- |
| `/tests` [kind] | Overlay: scan -> plan; `g` generate, `t` run, `f` fix failed, `a` full |
| `/scan`         | Профиль проекта                                                        |
| `/plan` [kind]  | Построить/сохранить coverage-план (`.haratsan/plan.json`)              |
| `/test`         | Запустить test-команду проекта                                         |
| промпт / `/run` | Агент с `write_test` / `run_tests` / `repair_test`                     |

Цепочка внутри:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Write policy адаптера предпочитает тестовые пути вместо production вроде `src/lib.rs`.  
Тот же **write-first**, что в coding: уточнения -> тесты на диск -> run/repair -> краткий итог ([modes.md](modes.md)).

Полный slash: [ui.md](ui.md).

## UI e2e

```bash
haratsan ui init /web-app
haratsan ui doctor /web-app
haratsan /web-app --mode tests
# дальше /tests ui  или попросите агента про Playwright coverage
```

UI target берётся из `playwright.config` `use.baseURL` (обязателен). Если приложение не отвечает, Haratsan может запустить `dev` / `start` из `package.json`.

## Wiki -> UI-сценарии

В TUI: overlay `/wiki` (`status` / `sync` / `analyze` / `run`).  
Кэш в `.haratsan/wiki/`. См. [ui.md](ui.md).

## Doctor

```bash
haratsan doctor /проект
```

Проверяет LLM, toolchain, UI, опционально android/docker, security rules, documents, затем host/build info.

## Артефакты

| Путь                             | Смысл                 |
| -------------------------------- | --------------------- |
| `.haratsan/plan.json`            | Сохранённый план      |
| `.haratsan/last_repair.json`     | Состояние last repair |
| `.haratsan/traces/`              | Validation traces     |
| `.haratsan/repair-history.jsonl` | История repair        |

## Дальше

- [Режимы](modes.md) [TUI](ui.md) [CLI-утилиты](cli.md) [Coding](coding.md) [Справка](reference.md)
