# Интерактивный UI (TUI)

Slash-команды, клавиши и вложения.

```bash
haratsan # picker проектов (недавние + обзор / открыть новый)
haratsan /путь/к/проекту
haratsan /путь/к/проекту --dry-run
haratsan /путь/к/проекту --session <id>
haratsan /путь/к/проекту --mode tests
haratsan /путь/к/проекту --plain          # классический chat REPL
```

| Флаг        | Описание                                  |
| ----------- | ----------------------------------------- |
| `PATH`      | Корень проекта (или любой файл внутри)    |
| `--dry-run` | Tools не пишут / не запускают write shell |
| `--session` | Открыть сохранённый чат по id / префиксу  |
| `--mode`    | `coding` \| `tests`                       |
| `--plain`   | REPL вместо TUI                           |
| `--locale`  | `en` \| `ru`                              |

Гайды: [coding](coding.md) [testing](testing.md) [modes](modes.md).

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
| `y` / `Enter`                           | Разрешить tool                                              |
| `n` / `Esc`                             | Отклонить tool                                              |
| Мышь                                    | Выделение / копирование / вставка как в терминале           |
| `Up` / `Down` / `PgUp` / `PgDn`         | Прокрутка сообщений чата                                    |
| `Ctrl+A` / `Ctrl+E`                     | Начало / конец строки                                       |
| `Ctrl+W` / `Ctrl+U` / `Ctrl+K`          | Удалить слово / до начала / до конца                        |
| `Ctrl+Y`                                | Yank                                                        |
| `Ctrl+P` / `Ctrl+N`                     | История                                                     |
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

## Slash-палитра

Ввод `/` открывает палитру команд (`↑↓` `Tab` `Enter`).

У команд с дискретными параметрами (`mode`, `permissions`, `plan_mode`, `plan`, ...) после выбора команды открывается вторая палитра **параметров** - значение выбирается стрелками / `Enter`, без ручного ввода. Esc возвращает к строке команды.

Переключения темы UI нет - одна палитра.

### Сессия и агент

| Команда                      | Описание                                                                   |
| ---------------------------- | -------------------------------------------------------------------------- |
| `/help`                      | Команды и клавиши                                                          |
| `/mode`                      | Режим агента (`coding` \| `tests`)                                         |
| `/plan_mode`                 | Plan mode (`on` \| `off` \| `toggle` \| `approve` \| `reject`)             |
| `/permissions`               | Approvals записи (`auto` \| `prompt` \| `readonly` \| `dry-run` \| `show`) |
| `/pending`                   | Очередь промптов (`list` \| `clear` \| `delete`)                           |
| `/tab`                       | Новая вкладка сессии на текущем проекте                                    |
| `/run <prompt>`              | Запуск агента с промптом                                                   |
| `/clear`                     | Очистить сообщения текущего чата                                           |
| `/compact`                   | Сжать историю чата                                                         |
| `/undo` [`force`]            | Отменить последние правки агента                                           |
| `/rewind` [`id`] [`force`]   | Список или восстановление checkpoint                                       |
| `/developer`                 | Форс режима coding                                                         |
| `/committer`                 | Подсказка роли committer                                                   |
| `/information`               | Инфо о сессии / проекте                                                    |
| `/verbosity`                 | Уровень логов (`show` \| `info` \| `debug`)                                |
| `/stats`                     | Статистика сессии                                                          |
| `/version`                   | Текущая / последняя версия                                                 |
| `/update` [`check`\|`force`] | Установить последний релиз (`check` - только проверка)                     |
| `/usage`                     | Usage токенов                                                              |
| `/exit`                      | Выйти из сессии                                                            |
| `/btw <вопрос>`              | Ответ по контексту без записи в историю                                    |
| `/find [текст]`              | Поиск по загруженным сообщениям                                            |

### Проект и анализ

| Команда              | Описание                                                                      |
| -------------------- | ----------------------------------------------------------------------------- |
| `/scan`              | Язык, пакет, test command                                                     |
| `/plan`              | План тестов (`unit` \| `integration` \| `ui` \| `contract` \| `all`)          |
| `/tests` [`kind`]    | Overlay конвейера тестов: scan->plan; `g`/`t`/`f`/`a` - generate/run/fix/full |
| `/propose_plan`      | Overlay плана перед run (те же kinds)                                         |
| `/test`              | Запуск тестов проекта                                                         |
| `/grep`              | Regex-поиск по репо                                                           |
| `/symbol`            | Определение символа                                                           |
| `/refs`              | Ссылки на символ                                                              |
| `/search`            | Hybrid-поиск (lexical + semantic при embeddings)                              |
| `/index` [`rebuild`] | Единый статус / полный rebuild (Merkle, chunks, lexical, graph, ...)          |
| `/map`               | Карта структуры проекта                                                       |
| `/list_files`        | Список файлов                                                                 |
| `/graph`             | Граф кода                                                                     |
| `/duplicates`        | Поиск дубликатов                                                              |
| `/audit`             | Сводка возможностей                                                           |
| `/tools`             | Список tool агента                                                            |
| `/init`              | Seed `.haratsan/` skills, knowledge, agents, tasks                            |
| `/workspace`         | Workspace (`list` \| `create` \| `delete`)                                    |
| `/skills`            | Список skills                                                                 |
| `/knowledge`         | База знаний                                                                   |
| `/agents`            | Встроенные агенты                                                             |
| `/tasks`             | Задачи                                                                        |
| `/fork`              | Форк контекста сессии                                                         |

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

Бинарники в `PATH`. Результат конвертации - `.haratsan/docs/converted/`.

### Git

| Команда         | Описание                          |
| --------------- | --------------------------------- |
| `/status`       | `git status`                      |
| `/log`          | `git log`                         |
| `/diff`         | Diff overlay (TUI)                |
| `/branch`       | Переключение ветки (overlay)      |
| `/add`          | `git add`                         |
| `/commit`       | Создать commit                    |
| `/amend`        | Amend последнего commit           |
| `/push`         | `git push`                        |
| `/pull`         | `git pull`                        |
| `/stash`        | Stash (`push` \| `pop` \| `list`) |
| `/merge`        | `git merge`                       |
| `/rebase`       | `git rebase`                      |
| `/squash`       | Squash commits                    |
| `/cherry_pick`  | Cherry-pick                       |
| `/revert`       | Revert commit                     |
| `/restore`      | Восстановить файлы                |
| `/show`         | `git show`                        |
| `/init_repo`    | `git init`                        |
| `/bisect`       | `git bisect`                      |
| `/review`       | Code review                       |
| `/auto_review`  | Авто-review                       |
| `/create_patch` | Создать patch                     |

### Build, shell, web

| Команда       | Описание                     |
| ------------- | ---------------------------- |
| `/build`      | Сборка проекта               |
| `/shell`      | Shell-команда                |
| `/fetch`      | Скачать URL                  |
| `/browse`     | Открыть / прочитать страницу |
| `/web_search` | Веб-поиск                    |

### Security, wiki, MCP, workflows, сессии

| Команда                    | Описание                                                                                     |
| -------------------------- | -------------------------------------------------------------------------------------------- |
| `/security` [`deep`]       | Findings -> Enter explain -> `p` черновик -> `a` apply; `f` цикл fail-on severity            |
| `/wiki` [`ui`]             | Overlay wiki-конвейера (sync/analyze/plan/run); также `sync`/`analyze`/`run`/`status`/`help` |
| `/mcp`                     | MCP-серверы (если настроены)                                                                 |
| `/workflow` / `/workflows` | Список / запуск из `~/.haratsan/workflows`                                                   |
| `/schedule`                | Расписание (help / list)                                                                     |
| `/manual`                  | Встроенный manual                                                                            |
| `/recent`                  | Недавние **проекты**                                                                         |
| `/session` [`new`\|`<id>`] | Сменить чат в **текущей** вкладке (во время job - используйте `/tab`)                        |
| `/prune`                   | Удалить сохранённые сессии                                                                   |
| `/model`                   | Выбрать LLM model                                                                            |
