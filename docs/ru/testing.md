# Тестирование

Генерация, прогон и починка тестов (unit / integration / UI / contract) - пайплайном или агентом в `--mode tests`.

Языки: Go, C++, Rust, JS/TS, Dart/Flutter, Kotlin, Python, PHP.

## Kinds

| Kind          | Роль                                   |
| ------------- | -------------------------------------- |
| `unit`        | Изолированные проверки                 |
| `integration` | IO / границы модулей                   |
| `contract`    | API surface                            |
| `ui`          | E2E (обычно Playwright)                |
| `all`         | Доступные capabilities (часто default) |

## Пайплайн (`tester test ...`)

```
discover -> plan -> generate -> apply -> validate -> repair -> report
```

| Команда         | LLM? | Пишет файлы?           |
| --------------- | ---- | ---------------------- |
| `test scan`     | нет  | нет                    |
| `test plan`     | нет  | plan.json              |
| `test generate` | да   | только с `--write`     |
| `test run`      | да   | да (кроме `--dry-run`) |
| `test repair`   | да   | да                     |
| `test eval`     | нет  | только eval-мутации    |

```bash
tester test scan /проект
tester test plan /проект --kind unit --base main
tester test generate /проект --kind unit
tester test run /проект --kind unit
tester test repair /проект
tester test eval /проект --max-symbols 5
```

Флаги: `--kind`, `--base`, `--bug`, `--bug-file`, `--append`, `--package`, `--update`.  
Подробнее: [cli.md](cli.md).

## Debug по traceback

```bash
tester debug /проект --bug-file /tmp/panic.txt --reproduce-only
```

## Агент в режиме tests

```bash
tester --mode tests /проект
tester agent /проект "покрой multiply unit-тестами" --mode tests
```

`/plan unit`, tools `write_test` / `run_tests` / `repair_test`.

Тот же цикл **write-first**, что и в coding: при необходимости уточнения в чате -> тесты на диск -> `run_tests` / repair -> краткий итог (см. [modes.md](modes.md)).

## UI e2e

```bash
tester ui init /web-app
tester ui doctor /web-app
tester test run /web-app --kind ui
```

```toml
[tests.ui]
framework = "playwright"
base_url = "http://127.0.0.1:3000"
```

## Wiki -> UI

```bash
tester wiki run /проект --url https://wiki.example.org/ --write
```

Кэш: `.tester/wiki/`.

## Doctor и артефакты

`tester doctor /проект` - LLM, toolchain, host, build.  
`.tester/plan.json`, `last_repair.json`, `traces/`, ...

См. [modes.md](modes.md) [coding.md](coding.md) [reference.md](reference.md).
