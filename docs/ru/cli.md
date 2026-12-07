# CLI

Интерактив (тесты, security, wiki, чат, сессии, документы) - только в **TUI**: [ui.md](ui.md).  
Здесь - запуск и служебные команды.

Гайды: [быстрый старт](getting-started.md) [coding](coding.md) [тестирование](testing.md) [режимы](modes.md).

## Запуск TUI

```bash
haratsan /путь-проекту
haratsan /путь-проекту --mode tests
haratsan /путь-проекту --dry-run
haratsan /путь-проекту --session <id>
haratsan /путь-проекту --model <ID>
```

`<PATH>` - корень проекта или любой файл внутри (discover по манифесту).  
Без subcommand открывается TUI. Slash и клавиши: [ui.md](ui.md).

| В TUI                    | Вместо CLI-пайплайнов                  |
| ------------------------ | -------------------------------------- |
| `/tests`                 | test scan / plan / generate / run      |
| `/security`              | security scan / explain / patch        |
| `/wiki`                  | wiki sync / analyze / plan / run       |
| промпт / `/run`          | agent / chat one-shot                  |
| `/session`, `/tab`       | sessions list / switch / новая вкладка |
| `/show_file`, `/convert` | документы                              |

## Глобальные опции

| Опция                  | Описание                                                                 |
| ---------------------- | ------------------------------------------------------------------------ |
| `--format text\|json`  | Формат вывода служебных команд (`text` по умолчанию)                     |
| `--debug`              | Подробный лог                                                            |
| `--locale en\|ru`      | Язык UI                                                                  |
| `--model <ID>`         | Модель (persist в `~/.haratsan/model`)                                   |
| `--mode coding\|tests` | Политика записи ([режимы](modes.md))                                     |
| `-w <PATH>`            | Workspace                                                                |
| `-c` / `--config`      | Ставит `HARATSAN_CONFIG` (load всё равно из `~/.haratsan/haratsan.toml`) |
| `--dry-run`            | Без записи где поддерживается                                            |
| `--session <ID>`       | Открыть named chat в TUI                                                 |
| `--plain`              | Plain REPL вместо TUI (запасной режим)                                   |
| `-h`, `--help`         | Справка                                                                  |
| `-V`, `--version`      | Версия                                                                   |

`[[providers]]` и `agent_auto_approve` - в `~/.haratsan/haratsan.toml`.  
Model: `--model` / `haratsan models` / `/model`. Provider: `haratsan providers` / `~/.haratsan/provider`.  
Локаль: `--locale` -> `HARATSAN_LOCALE` -> `LANG` -> `locale` в toml -> `en`.

## Утилиты

### `doctor` / `ui doctor`

```bash
haratsan doctor /путь-проекту
haratsan ui doctor /web-app
```

### `models` / `providers`

```bash
haratsan models
haratsan providers
```

### `version` / `update`

```bash
haratsan version
haratsan version --format json
haratsan update --check
haratsan update
haratsan update --force
```

`version` и `update --check` сравнивают текущую сборку с последним релизом на GitHub.  
`update` скачивает подходящий asset и заменяет текущий бинарник (или ставит в `INSTALL_DIR` / `~/.local/bin`, если путь запуска нельзя перезаписать). После успешного обновления перезапустите Haratsan.

### `init` / `completions` / `workflow`

```bash
haratsan init /путь-проекту
haratsan completions bash|zsh|fish
haratsan workflow /путь-проекту smoke.yml
haratsan workflow /путь-проекту smoke --dry-run
```

Workflows из **`~/.haratsan/workflows/`** (или абсолютный путь к файлу).

### `ui init`

Минимальный Playwright (`playwright.config.ts`, `e2e/`). В конфиге нужно указать `use.baseURL` на URL приложения; если оно не отвечает - запуск `dev`/`start` из `package.json`. Дальше TUI и `/tests` / `/mode tests`.

```bash
haratsan ui init /path/to/web-app
haratsan /path/to/web-app --mode tests
```

Конфиг: [config.md](config.md). Тесты: [testing.md](testing.md).
