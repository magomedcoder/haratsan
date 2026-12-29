# Использование

Запуск, slash-команды, клавиши и вложения. Интерактив - здесь.

Гайды: [README](../../README-ru.md) [агент](agent.md).

## Запуск

```bash
haratsan
haratsan -w /путь/к/проекту
haratsan -w /путь/к/проекту --mode tests
haratsan -w /путь/к/проекту --dry-run
haratsan -w /путь/к/проекту --session <id>
haratsan -w /путь/к/проекту --model <ID>
haratsan -w /путь/к/проекту --plain # классический chat REPL
```

`-w PATH` - корень проекта или любой файл внутри (discover по манифесту).  
Без subcommand открывается TUI. `--plain` требует `-w PATH`.

## Глобальные опции

| Опция                  | Описание                               |
| ---------------------- | -------------------------------------- |
| `--debug`              | Подробный лог                          |
| `--locale en\|ru`      | Язык UI                                |
| `--model <ID>`         | Модель (persist в `~/.haratsan/model`) |
| `--mode coding\|tests` | Политика записи ([агент](agent.md))    |
| `-w <PATH>`            | Workspace                              |
| `--dry-run`            | Без записи где поддерживается          |
| `--session <ID>`       | Открыть named chat в TUI               |
| `--plain`              | Plain REPL вместо TUI (запасной режим) |
| `-h`, `--help`         | Справка                                |
| `-V`, `--version`      | Версия                                 |

`[[providers]]` и `agent_auto_approve` - в `~/.haratsan/haratsan.toml`.  
Model: `--model` или `/model` / `/models`. Provider: `/providers` / `~/.haratsan/provider`.  
Локаль: `--locale` -> `LANG` -> `locale` в toml -> `en`.  
Конфиг: [config.md](config.md).

## Клавиши сессии

| Клавиша                                 | Действие                                                    |
| --------------------------------------- | ----------------------------------------------------------- |
| `Enter`                                 | Отправить; во время работы - **steer** текущего хода агента |
| `Alt+Enter`                             | Во время работы - в очередь **pending** (запуск после job)  |
| `Shift+Enter` / `Ctrl+Enter` / `Ctrl+J` | Новая строка                                                |
| `Esc` `Esc`                             | Отмена job / закрыть overlay                                |
| `Ctrl+C` `Ctrl+C`                       | Выход                                                       |
| `Ctrl+O`                                | Picker проектов                                             |
| `Ctrl+T` / `/tab`                       | Новая **вкладка** чата на текущем проекте                   |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`           | Следующая / предыдущая вкладка                              |
| `Ctrl+PgDown` / `Ctrl+PgUp`             | Следующая / предыдущая вкладка (также `Alt+.` / `Alt+,`)    |
| `Alt+Insert`                            | Picker проектов (вкладки сохраняются)                       |
| `Alt+Delete`                            | Закрыть текущую вкладку                                     |
| `Ctrl+R`                                | Поиск по истории ввода                                      |
| `Ctrl+X` `Ctrl+E`                       | Внешний редактор                                            |
| `Ctrl+G`                                | Развернуть или свернуть последний свёрнутый блок в чате     |
| `y` / `Enter`                           | Разрешить tool один раз                                     |
| `s` / `p`                               | Разрешить tool для сессии / проекта                         |
| `n` / `Esc`                             | Отклонить tool                                              |
| `d` / `D`                               | Запретить tool для сессии / проекта                         |
| `Ctrl+P`                                | Палитра команд (slash и клавиши)                            |
| Мышь                                    | Выделение / копирование / вставка как в терминале           |
| `Up` / `Down` / `PgUp` / `PgDn`         | Прокрутка сообщений чата                                    |
| `Ctrl+A` / `Ctrl+E`                     | Начало / конец строки                                       |
| `Ctrl+W` / `Ctrl+U` / `Ctrl+K`          | Удалить слово / до начала / до конца                        |
| `Ctrl+Y`                                | Yank                                                        |
| `Ctrl+N`                                | История ввода                                               |
| `Ctrl+←` / `Ctrl+→`                     | По словам                                                   |
| `Ctrl+V` / `Shift+Insert`               | Вставка                                                     |

Composer доступен, пока идёт job. Очередь: `/pending list|delete N|clear`.

## Вкладки и параллельные агенты

Каждая вкладка - отдельный чат (`session_id`) со своим job. Переключение паркует экран: фоновые агенты продолжают работать. На одном проекте можно открыть несколько вкладок (`Ctrl+T`).

## Project picker

| Клавиша                                   | Действие                                     |
| ----------------------------------------- | -------------------------------------------- |
| `Up` / `Down`                             | Навигация                                    |
| `Enter`                                   | Открыть папку / путь                         |
| `Right`                                   | Режим git **worktrees**                      |
| `Left` / `Esc`                            | Выйти из worktrees / отмена                  |
| `Ctrl+Enter` / `Ctrl+S`                   | Открыть корень проекта                       |
| В worktrees: имя в filter, `+` / `Ctrl+N` | Создать worktree (`git worktree add -b ...`) |
| В worktrees: `Del`                        | Удалить выбранный worktree (не main)         |

## Вложения

| Синтаксис      | Описание                      |
| -------------- | ----------------------------- |
| `@path`        | Файл или папка                |
| `@path#L10-40` | Диапазон строк                |
| `@Symbol`      | Переход / вложение по символу |

`Tab` - completion в палитре `@` / `/`. Список `@` кэшируется между нажатиями; в описании палитры - однострочный preview выбранного файла или символа.

`!<команда>` запускает shell, stdout/stderr идут в transcript (не агенту). `/btw <вопрос>` отвечает по контексту сессии без записи в историю. `/find [текст]` ищет по загруженным сообщениям (Enter / Shift+Enter - шаг, Esc - закрыть).

Сообщения чата показывают Markdown: заголовки, списки, цитаты, таблицы, блоки кода, `code`, **bold**, _italic_, ~~strike~~, ссылки, диаграммы Mermaid по ширине панели и формулы (`$...$`, `$$...$$`).

Однострочный вызов tool, например `-> list_dir({"path":"."})`, остаётся одной строкой. Diff и другие tool-блоки длиннее восьми строк сначала свёрнуты; `Ctrl+G` открывает или закрывает последний свёрнутый блок.

## Slash-палитра

Ввод `/` открывает палитру команд (`↑↓` `Tab` `Enter`).

У команд с дискретными параметрами (`mode`, `permissions`, `plan_mode`, `plan`, ...) после выбора команды открывается вторая палитра **параметров** - значение выбирается стрелками / `Enter`, без ручного ввода. Esc возвращает к строке команды.

Переключения темы UI нет - одна палитра.

### Сессия и агент

| Команда                      | Описание                                                                   |
| ---------------------------- | -------------------------------------------------------------------------- |
| `/help`                      | Команды и клавиши                                                          |
| `/mode`                      | Режим агента (`coding` \| `tests`)                                         |
| `/voice`                     | Состояние слуха или `on` \| `off` \| `status` \| `devices`                 |
| `/plan_mode`                 | Plan mode (`on` \| `off` \| `toggle` \| `approve` \| `reject`)             |
| `/permissions`               | Approvals записи (`auto` \| `prompt` \| `readonly` \| `dry-run` \| `show`) |
| `/pending`                   | Очередь промптов (`list` \| `clear` \| `delete`)                           |
| `/tab`                       | Новая вкладка сессии на текущем проекте                                    |
| `/run <prompt>`              | Запуск агента с промптом                                                   |
| `/clear`                     | Очистить сообщения текущего чата                                           |
| `/compact`                   | Сжать историю чата; footer показывает сделано / осталось                   |
| `/undo` [`force`]            | Отменить последние правки агента; prompt возвращается в composer           |
| `/redo` [`force`]            | Вернуть последние отменённые правки                                        |
| `/rewind` [`id`] [`force`]   | Браузер checkpoint с preview дельт или восстановление хода                 |
| `/developer`                 | Форс режима coding                                                         |
| `/committer`                 | Подсказка роли committer                                                   |
| `/information`               | Инфо о сессии / проекте                                                    |
| `/verbosity`                 | Уровень логов (`show` \| `info` \| `debug`)                                |
| `/stats`                     | Статистика сессии                                                          |
| `/version`                   | Текущая / последняя версия                                                 |
| `/update` [`check`\|`force`] | Установить последний релиз (`check` - только проверка)                     |
| `/usage`                     | Сводка аудита и число checkpoint                                           |
| `/exit`                      | Выйти из сессии                                                            |
| `/btw <вопрос>`              | Ответ по контексту без записи в историю                                    |
| `/find [текст]`              | Поиск по загруженным сообщениям                                            |

### Проект и анализ

| Команда              | Описание                                                                                  |
| -------------------- | ----------------------------------------------------------------------------------------- |
| `/scan`              | Язык, пакет, test command                                                                 |
| `/plan`              | План тестов (`unit` \| `integration` \| `ui` \| `contract` \| `all`)                      |
| `/tests` [`kind`]    | Dashboard упавших тестов: stack, reproduce, repair, повтор; карантин flaky; eval покрытия |
| `/propose_plan`      | Overlay плана перед run (те же kinds)                                                     |
| `/test`              | Запуск тестов проекта                                                                     |
| `/grep`              | Regex-поиск по репо                                                                       |
| `/symbol`            | Определение символа                                                                       |
| `/refs`              | Ссылки на символ                                                                          |
| `/search`            | Hybrid-поиск (lexical + semantic при embeddings)                                          |
| `/index` [`rebuild`] | Единый статус / полный rebuild (Merkle, chunks, lexical, graph, ...)                      |
| `/map`               | Карта структуры проекта                                                                   |
| `/list_files`        | Список файлов                                                                             |
| `/graph`             | Граф кода                                                                                 |
| `/duplicates`        | Поиск дубликатов                                                                          |
| `/audit`             | Сводка возможностей                                                                       |
| `/tools`             | Список tool агента                                                                        |
| `/init`              | Seed `.haratsan/` skills, knowledge, agents, tasks                                        |
| `/doctor`            | Проверка окружения                                                                        |
| `/ui`                | Playwright (`init` \| `doctor`)                                                           |
| `/models`            | Список LLM models                                                                         |
| `/providers`         | Список LLM providers                                                                      |
| `/workspace`         | Workspace (`list` \| `create` \| `delete`)                                                |
| `/skills`            | Список skills                                                                             |
| `/knowledge`         | База знаний                                                                               |
| `/agents`            | Встроенные агенты                                                                         |
| `/tasks`             | Задачи                                                                                    |
| `/fork`              | Запуск explore-субагента                                                                  |

### Файлы и документы

| Команда             | Описание                                       |
| ------------------- | ---------------------------------------------- |
| `/show_file`        | Outline исходника, PDF / office / OCR          |
| `/modify_file`      | Правка файла                                   |
| `/convert`          | Конвертация документа (`txt` \| `md` \| `pdf`) |
| `/move_file`        | Переместить / переименовать файл               |
| `/delete_file`      | Удалить файл                                   |
| `/create_directory` | Создать каталог                                |
| `/move_directory`   | Переместить каталог                            |
| `/delete_directory` | Удалить пустой каталог                         |

Бинарники в `PATH`. Результат конвертации - `~/.haratsan/projects/<hash>/docs/converted/`.

### Git

| Команда         | Описание                                                                                                                                                |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `/status`       | `git status`                                                                                                                                            |
| `/log`          | `git log`                                                                                                                                               |
| `/diff`         | Diff overlay: scope `1` ход `2` working `3` ветка `4` commit; `u`/`v` unified/split; дерево файлов; Space выбор; `r` отклонить; `a` применить выбранное |
| `/branch`       | Переключение ветки (overlay)                                                                                                                            |
| `/add`          | `git add`                                                                                                                                               |
| `/commit`       | Создать commit                                                                                                                                          |
| `/amend`        | Amend последнего commit                                                                                                                                 |
| `/push`         | `git push`                                                                                                                                              |
| `/pull`         | `git pull`                                                                                                                                              |
| `/stash`        | Stash (`push` \| `pop` \| `list`)                                                                                                                       |
| `/merge`        | `git merge`                                                                                                                                             |
| `/rebase`       | `git rebase`                                                                                                                                            |
| `/squash`       | Squash commits                                                                                                                                          |
| `/cherry_pick`  | Cherry-pick                                                                                                                                             |
| `/revert`       | Revert commit                                                                                                                                           |
| `/restore`      | Восстановить файлы                                                                                                                                      |
| `/show`         | `git show`                                                                                                                                              |
| `/init_repo`    | `git init`                                                                                                                                              |
| `/bisect`       | `git bisect`                                                                                                                                            |
| `/review`       | Code review в transcript без записи в историю сессии                                                                                                    |
| `/auto_review`  | Короткий review в transcript без записи в историю сессии                                                                                                |
| `/create_patch` | Создать patch                                                                                                                                           |

### Build, shell, web

| Команда       | Описание                         |
| ------------- | -------------------------------- |
| `/build`      | Сборка проекта                   |
| `/shell`      | Shell-команда                    |
| `/fetch`      | Скачать URL или git fetch remote |
| `/browse`     | Открыть / прочитать страницу     |
| `/web_search` | Веб-поиск                        |

### Security, wiki, MCP, workflows, сессии

| Команда                                 | Описание                                                                                                                           |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `/security` [`deep`\|`sarif`\|`github`] | Findings -> explain -> патч -> review; `v` review, `s` SARIF; аннотации GitHub через `/security github`                            |
| `/wiki` [`ui`]                          | Overlay wiki; `d` drift vs код, `u` обновить кэш после рефакторинга; также `sync`/`analyze`/`run`/`status`/`drift`/`update`/`help` |
| `/mcp`                                  | MCP-серверы (если настроены)                                                                                                       |
| `/workflow` / `/workflows`              | Список / запуск из `~/.haratsan/workflows`                                                                                         |
| `/schedule`                             | Расписание (help / list)                                                                                                           |
| `/manual`                               | Встроенный manual                                                                                                                  |
| `/recent`                               | Недавние **проекты**                                                                                                               |
| `/session` [`new`\|`<id>`]              | Сменить чат в **текущей** вкладке (во время job - используйте `/tab`)                                                              |
| `/prune`                                | Удалить сохранённые сессии                                                                                                         |
| `/model`                                | Выбрать LLM model                                                                                                                  |

## version / update

```bash
haratsan version
haratsan update --check
haratsan update
haratsan update --force
```

`version` и `update --check` сравнивают текущую сборку с последним релизом на GitHub.  
`update` скачивает подходящий asset и заменяет текущий бинарник (или ставит в `INSTALL_DIR` / `~/.local/bin`, если путь запуска нельзя перезаписать). После успешного обновления перезапустите Haratsan.  
То же в TUI: `/version`, `/update`, `/update check`, `/update force`.

## Дальше

- [Агент](agent.md) [Конфиг](config.md)
