# CLI

Интерактив (тесты, security, wiki, чат, сессии, документы) - только в **TUI**: [ui.md](ui.md).  
Здесь - запуск и служебные команды.

Гайды: [быстрый старт](getting-started.md) [coding](coding.md) [тестирование](testing.md) [режимы](modes.md).

## Запуск TUI

```bash
tester /путь-проекту
tester /путь-проекту --mode tests
tester /путь-проекту --dry-run
tester /путь-проекту --session <id>
tester /путь-проекту --model <ID>
```

`<PATH>` - корень проекта или любой файл внутри (discover по манифесту).  
Без subcommand открывается TUI. Slash и клавиши: [ui.md](ui.md).

| В TUI                    | Вместо CLI-пайплайнов             |
| ------------------------ | --------------------------------- |
| `/tests`                 | test scan / plan / generate / run |
| `/security`              | security scan / explain / patch   |
| `/wiki`                  | wiki sync / analyze / plan / run  |
| промпт / `/run`          | agent / chat one-shot             |
| `/session`               | sessions list / switch            |
| `/show_file`, `/convert` | документы                         |

## Глобальные опции

| Опция                  | Описание                                                           |
| ---------------------- | ------------------------------------------------------------------ |
| `--format text\|json`  | Формат вывода служебных команд (`text` по умолчанию)               |
| `--debug`              | Подробный лог                                                      |
| `--locale en\|ru`      | Язык UI                                                            |
| `--model <ID>`         | Модель (persist в `~/.tester/model`)                               |
| `--mode coding\|tests` | Политика записи ([режимы](modes.md))                               |
| `-w <PATH>`            | Workspace                                                          |
| `-c` / `--config`      | Ставит `TESTER_CONFIG` (load всё равно из `~/.tester/tester.toml`) |
| `--dry-run`            | Без записи где поддерживается                                      |
| `--session <ID>`       | Открыть named chat в TUI                                           |
| `--plain`              | Plain REPL вместо TUI (запасной режим)                             |
| `-h`, `--help`         | Справка                                                            |
| `-V`, `--version`      | Версия                                                             |

`[[providers]]` и `agent_auto_approve` - в `~/.tester/tester.toml`.  
Model: `--model` / `tester models` / `/model`. Provider: `tester providers` / `~/.tester/provider`.  
Локаль: `--locale` -> `TESTER_LOCALE` -> `LANG` -> `locale` в toml -> `en`.

## Утилиты

### `doctor` / `ui doctor`

```bash
tester doctor /путь-проекту
tester ui doctor /web-app
```

### `models` / `providers`

```bash
tester models
tester providers
```

### `version`

```bash
tester version
tester version --format json
```

### `init` / `completions` / `workflow`

```bash
tester init /путь-проекту
tester completions bash|zsh|fish
tester workflow /путь-проекту smoke.yml
tester workflow /путь-проекту smoke --dry-run
```

Workflows из **`~/.tester/workflows/`** (или абсолютный путь к файлу).

### `ui init`

Минимальный Playwright (`playwright.config.ts`, `e2e/`). UI: `[tests.ui]` в `~/.tester/tester.toml`. Дальше TUI и `/tests` / `/mode tests`.

```bash
tester ui init /path/to/web-app
tester /path/to/web-app --mode tests
```

Конфиг: [config.md](config.md). Тесты: [testing.md](testing.md).
