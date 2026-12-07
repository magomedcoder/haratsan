# Тестирование

Генерация, прогон и починка тестов (unit / integration / UI / contract) - из **TUI** в `--mode tests` (`/tests`, `/plan`, agent tools).

Языки: Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

## Kinds

| Kind          | Роль                                   |
| ------------- | -------------------------------------- |
| `unit`        | Изолированные проверки                 |
| `integration` | IO / границы модулей                   |
| `contract`    | API surface                            |
| `ui`          | E2E (обычно Playwright)                |
| `all`         | Доступные capabilities (часто default) |

## TUI-конвейер

```bash
haratsan /проект --mode tests
```

| Slash / клавиша | Роль                                                                   |
| --------------- | ---------------------------------------------------------------------- |
| `/tests` [kind] | Overlay: scan -> plan; `g` generate, `t` run, `f` fix failed, `a` full |
| `/scan`         | Профиль проекта                                                        |
| `/plan` [kind]  | Coverage-план (`.haratsan/plan.json`)                                  |
| `/test`         | Команда тестов проекта                                                 |
| промпт / `/run` | Агент с `write_test` / `run_tests` / `repair_test`                     |

Цепочка внутри:

```
discover -> plan -> generate -> apply -> validate -> repair
```

Write policy адаптера предпочитает тестовые пути.  
Тот же **write-first**, что в coding: уточнения -> тесты на диск -> run/repair -> краткий итог ([modes.md](modes.md)).

Slash: [ui.md](ui.md).

## UI e2e

```bash
haratsan ui init /web-app
haratsan ui doctor /web-app
haratsan /web-app --mode tests
# дальше /tests ui  или промпт агенту
```

UI target: обязательный `use.baseURL` в `playwright.config`. Если приложение не отвечает - скрипт `dev`/`start` из `package.json`.

## Wiki -> UI

В TUI: `/wiki` (`status` / `sync` / `analyze` / `run`). Кэш: `.haratsan/wiki/`.

## Doctor и артефакты

`haratsan doctor /проект` - LLM, toolchain, host, build.  
`.haratsan/plan.json`, `last_repair.json`, `traces/`, ...

См. [modes.md](modes.md) [coding.md](coding.md) [ui.md](ui.md) [cli.md](cli.md).
