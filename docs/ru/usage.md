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
haratsan daemon
haratsan -w /путь/к/проекту --server
haratsan -w /путь/к/проекту --standalone
haratsan acp
```

`-w PATH` - корень проекта или любой файл внутри (discover по манифесту).  
Без subcommand открывается TUI. `--plain` требует `-w PATH`.  
Если daemon уже запущен, TUI и `--plain` подключаются к нему. `--standalone` оставляет один процесс. `--server` поднимает daemon при необходимости; `--server URL` подключается к этому daemon.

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
| `--server [URL]`       | Подключить TUI / `--plain` к daemon    |
| `--standalone`         | Один процесс: TUI и агент вместе       |
| `-h`, `--help`         | Справка                                |
| `-V`, `--version`      | Версия                                 |

`[[providers]]` и `agent_auto_approve` - в `~/.haratsan/haratsan.toml`.  
Model: `--model` или `/model`. Provider: `/providers` / `~/.haratsan/provider`.  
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

У команд с дискретными параметрами (`mode`, `permissions`, `plan_mode`, `test_plan`, ...) после выбора команды открывается вторая палитра **параметров** - значение выбирается стрелками / `Enter`, без ручного ввода. Esc возвращает к строке команды.

Переключения темы UI нет - одна палитра.

### Сессия и агент

| Команда                      | Описание                                                                   |
| ---------------------------- | -------------------------------------------------------------------------- |
| `/help`                      | Команды и клавиши                                                          |
| `/mode` [`coding`\|`tests`]  | Показать или сменить режим; `/mode coding` возвращает правки production    |
| `/mic`                       | Состояние микрофона или `on` \| `off` \| `status` \| `devices`             |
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
| `/information`               | Инфо о сессии / проекте                                                    |
| `/stats`                     | Статистика сессии                                                          |
| `/version`                   | Текущая / последняя версия                                                 |
| `/update` [`check`\|`force`] | Установить последний релиз (`check` - только проверка)                     |
| `/usage`                     | Сводка аудита и число checkpoint                                           |
| `/exit`                      | Выйти из сессии                                                            |
| `/btw <вопрос>`              | Ответ по контексту без записи в историю                                    |
| `/find [текст]`              | Поиск по загруженным сообщениям                                            |

### Проект и анализ

| Команда                    | Описание                                                                                  |
| -------------------------- | ----------------------------------------------------------------------------------------- |
| `/test_scan`               | Язык, пакет, test command                                                                 |
| `/test_plan`               | План тестов (`unit` \| `integration` \| `ui` \| `contract` \| `all`)                      |
| `/test_dashboard` [`kind`] | Dashboard упавших тестов: stack, reproduce, repair, повтор; карантин flaky; eval покрытия |
| `/test_propose_plan`       | Overlay плана перед run (те же kinds)                                                     |
| `/test_run`                | Запуск тестов проекта                                                                     |
| `/grep`                    | Regex-поиск по репо                                                                       |
| `/symbol`                  | Определение символа                                                                       |
| `/refs`                    | Ссылки на символ                                                                          |
| `/search`                  | Hybrid-поиск (lexical + semantic при embeddings)                                          |
| `/index` [`rebuild`]       | Единый статус / полный rebuild (Merkle, chunks, lexical, graph, ...)                      |
| `/map`                     | Карта структуры проекта                                                                   |
| `/list_files`              | Список файлов                                                                             |
| `/graph`                   | Граф кода                                                                                 |
| `/duplicates`              | Поиск дубликатов                                                                          |
| `/audit`                   | Сводка возможностей                                                                       |
| `/tools`                   | Список tool агента                                                                        |
| `/init`                    | Seed `.haratsan/` skills, knowledge, agents, tasks                                        |
| `/doctor`                  | Проверка окружения                                                                        |
| `/test_ui`                 | Playwright (`init` \| `doctor`)                                                           |
| `/providers`               | Список LLM providers                                                                      |
| `/workspace`               | Workspace (`list` \| `create` \| `delete`)                                                |
| `/skills`                  | Список skills                                                                             |
| `/knowledge`               | База знаний                                                                               |
| `/agents`                  | Встроенные агенты                                                                         |
| `/tasks`                   | Задачи                                                                                    |
| `/fork`                    | Запуск explore-субагента                                                                  |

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

| Команда            | Описание                                                                                                                                                |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `/git status`      | `git status`                                                                                                                                            |
| `/git log`         | `git log`                                                                                                                                               |
| `/git diff`        | Diff overlay: scope `1` ход `2` working `3` ветка `4` commit; `u`/`v` unified/split; дерево файлов; Space выбор; `r` отклонить; `a` применить выбранное |
| `/git branch`      | Переключение ветки (overlay)                                                                                                                            |
| `/git add`         | `git add`                                                                                                                                               |
| `/git commit`      | Создать commit                                                                                                                                          |
| `/git amend`       | Amend последнего commit                                                                                                                                 |
| `/git push`        | `git push`                                                                                                                                              |
| `/git pull`        | `git pull`                                                                                                                                              |
| `/git stash`       | Stash (`push` \| `pop` \| `list`)                                                                                                                       |
| `/git merge`       | `git merge`                                                                                                                                             |
| `/git rebase`      | `git rebase`                                                                                                                                            |
| `/git squash`      | Squash commits                                                                                                                                          |
| `/git cherry_pick` | Cherry-pick                                                                                                                                             |
| `/git revert`      | Revert commit                                                                                                                                           |
| `/git restore`     | Восстановить файлы                                                                                                                                      |
| `/git show`        | `git show`                                                                                                                                              |
| `/git init`        | `git init`                                                                                                                                              |
| `/git bisect`      | `git bisect`                                                                                                                                            |
| `/review`          | Code review в transcript без записи в историю сессии                                                                                                    |
| `/auto_review`     | Короткий review в transcript без записи в историю сессии                                                                                                |
| `/create_patch`    | Создать patch                                                                                                                                           |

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
| `/workflow`                             | Список / запуск из `~/.haratsan/workflows`                                                                                         |
| `/schedule`                             | Расписание (help / list)                                                                                                           |
| `/manual`                               | Встроенный manual                                                                                                                  |
| `/recent`                               | Недавние **проекты**                                                                                                               |
| `/session` [`new`\|`<id>`]              | Сменить чат в **текущей** вкладке (во время job - используйте `/tab`)                                                              |
| `/prune`                                | Удалить сохранённые сессии                                                                                                         |
| `/model`                                | Выбрать LLM model                                                                                                                  |

## Daemon, HTTP API, ACP

```bash
haratsan daemon
haratsan daemon --status
haratsan daemon --stop
haratsan daemon --foreground
```

Daemon держит агента и сессию без открытого TUI. Слушает локальный unix socket и `127.0.0.1`. Файлы адреса: `~/.haratsan/daemon.json`, `~/.haratsan/daemon.sock`. История чата лежит в `~/.haratsan/haratsan.db`.

`daemon.json` выглядит так:

```json
{
  "pid": 12345,
  "http": "http://127.0.0.1:35343",
  "socket": "/home/user/.haratsan/daemon.sock"
}
```

Базовый URL берите из поля `http`. Тело POST - JSON (`Content-Type: application/json`). Успешный ответ - JSON. Ошибка - простой текст.

```bash
URL=$(python3 -c 'import json,os; print(json.load(open(os.path.expanduser("~/.haratsan/daemon.json")))["http"])')
```

HTTP/JSON на loopback URL daemon:

| Метод          | Путь                           | Роль                                |
| -------------- | ------------------------------ | ----------------------------------- |
| `GET` / `POST` | `/v1/sessions`                 | Список или открытие сессии          |
| `GET`          | `/v1/sessions/<id>`            | Сообщения сессии и флаг busy        |
| `GET`          | `/v1/sessions/<id>/events`     | SSE-поток живого хода               |
| `POST`         | `/v1/sessions/<id>/prompt`     | Отправить задачу                    |
| `POST`         | `/v1/sessions/<id>/steer`      | Поправить текущий ход               |
| `POST`         | `/v1/sessions/<id>/cancel`     | Отменить текущий ход                |
| `POST`         | `/v1/sessions/<id>/permission` | Ответ на confirm записи/shell       |
| `POST`         | `/v1/askpass`                  | Ответ на запрос пароля / passphrase |

### Список сессий

`GET /v1/sessions` без тела. Ответ: массив метаданных сессий.

```bash
curl -sS "$URL/v1/sessions"
```

```json
[
  {
    "id": "18f5f472f86d360956b34b35a78e617e",
    "workspace": "/path/to/project",
    "branch": "dev",
    "created_at": 1767081600,
    "updated_at": 1767081900,
    "title": "Explain README"
  }
]
```

### Открыть сессию

`POST /v1/sessions`. Поле `workspace` обязательно. Без `session_id` открывается или создаётся чат workspace. С `session_id` клиент подключается к существующему чату.

```bash
curl -sS -X POST "$URL/v1/sessions" \
  -H 'content-type: application/json' \
  -d '{"workspace":"/path/to/project"}'
```

```json
{ "workspace": "/path/to/project" }
```

Подключение к известному id:

```json
{
  "workspace": "/path/to/project",
  "session_id": "18f5f472f86d360956b34b35a78e617e"
}
```

Ответ (`200`):

```json
{
  "meta": {
    "id": "18f5f472f86d360956b34b35a78e617e",
    "workspace": "/path/to/project",
    "branch": "dev",
    "created_at": 1767081600,
    "updated_at": 1767081900,
    "title": ""
  },
  "messages": [
    { "role": "user", "content": "Explain README.md" },
    { "role": "assistant", "content": "README describes the coding agent." }
  ],
  "busy": false,
  "seq": 0
}
```

`seq` - номер последнего живого события. Его передают в `after` при подписке.

### Прочитать сессию

`GET /v1/sessions/<id>` без тела. Ответ тот же `SessionView`, что при открытии.

```bash
SID=18f5f472f86d360956b34b35a78e617e
curl -sS "$URL/v1/sessions/$SID"
```

### Поток живых событий

`GET /v1/sessions/<id>/events?after=<seq>` - Server-Sent Events. Каждое событие - один JSON в строке `data:`. `after` пропускает события с `seq` меньше или равным этому значению. По умолчанию `after=0`.

```bash
curl -sS -N "$URL/v1/sessions/$SID/events?after=0"
```

```
data: {"type":"started","seq":1,"prompt":"Explain README.md"}

data: {"type":"user","seq":2,"text":"Explain README.md"}

data: {"type":"delta","seq":3,"text":"","reset":true}

data: {"type":"activity","seq":4,"msg":{"kind":"model_turn","label":"turn 1: model call"}}

data: {"type":"delta","seq":5,"text":"README describes","reset":false}

data: {"type":"outcome","seq":6,"outcome":{"final_text":"README describes the coding agent.","usage":{"prompt_tokens":120,"completion_tokens":18},"turns":1,"tool_calls":0,"cancelled":false}}
```

Значения `type`: `started`, `user`, `delta`, `activity`, `permission`, `permission_resolved`, `askpass`, `askpass_resolved`, `outcome`, `error`.

Confirm записи/shell приходит так:

```json
{
  "type": "permission",
  "seq": 7,
  "id": "p1",
  "ask": {
    "tool": "run_shell",
    "preview": "cargo test",
    "argv": ["bash", "-lc", "cargo test"],
    "cwd": "/path/to/project",
    "diff": "",
    "unparseable": false
  }
}
```

Запрос пароля приходит так:

```json
{ "type": "askpass", "seq": 8, "id": "a1", "prompt": "Password:" }
```

### Отправить задачу

`POST /v1/sessions/<id>/prompt`. Обязательно только `prompt`. Ответ `202` `{"ok":true}`: ход идёт в daemon. Прогресс читают из `/events`. Занятая сессия отвечает `409`.

| Поле        | По умолчанию   | Смысл                                          |
| ----------- | -------------- | ---------------------------------------------- |
| `prompt`    | обязательно    | Задача пользователя                            |
| `model`     | текущая модель | Id модели                                      |
| `mode`      | `coding`       | `coding` или `tests`                           |
| `plan_mode` | `false`        | Plan mode на этот ход                          |
| `perm_mode` | как у сессии   | `auto_yes`, `prompt`, `dry_run`, `deny_writes` |
| `dry_run`   | `false`        | Без write side effects, где это поддерживается |

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/prompt" \
  -H 'content-type: application/json' \
  -d '{"prompt":"Explain README.md","mode":"coding","perm_mode":"prompt"}'
```

```json
{
  "prompt": "Explain README.md",
  "model": "qwen2.5-coder",
  "mode": "coding",
  "plan_mode": false,
  "perm_mode": "prompt",
  "dry_run": false
}
```

### Steer, cancel, permission, askpass

Steer (`200` `{"ok":true}`). Сессия должна быть busy.

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/steer" \
  -H 'content-type: application/json' \
  -d '{"text":"Keep the answer to three sentences."}'
```

```json
{ "text": "Keep the answer to three sentences." }
```

Cancel (`200` `{"ok":true}`):

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/cancel" \
  -H 'content-type: application/json' \
  -d '{}'
```

Permission (`200` `{"ok":true}`). `id` берётся из события `permission`. `reply`: `deny`, `allow_once`, `allow_session`, `allow_project`, `deny_session` или `deny_project`.

```bash
curl -sS -X POST "$URL/v1/sessions/$SID/permission" \
  -H 'content-type: application/json' \
  -d '{"id":"p1","reply":"allow_once"}'
```

```json
{ "id": "p1", "reply": "allow_once" }
```

Askpass (`200` `{"ok":true}`). `id` берётся из события `askpass`. `answer` - секрет или `null`, чтобы отменить запрос.

```bash
curl -sS -X POST "$URL/v1/askpass" \
  -H 'content-type: application/json' \
  -d '{"id":"a1","answer":"secret"}'
```

```json
{ "id": "a1", "answer": "secret" }
```

Unix socket (те же пути):

```bash
curl -sS --unix-socket "$HOME/.haratsan/daemon.sock" http://localhost/v1/sessions
```

Второй TUI, `--plain`, HTTP-клиент или редактор открывают тот же id сессии и видят тот же ход.

`haratsan acp` говорит на Agent Client Protocol через stdin/stdout. Укажите эту команду в редакторе. ACP поднимает daemon при необходимости, поэтому редактор и TUI могут смотреть одну сессию.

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
