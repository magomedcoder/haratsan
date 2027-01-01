# Changelog

## 0.4.0.dev

- Хранилище переписано с JSON/JSONL на SQLite: чаты, recents, разрешения, audit, pipeline, SSH и метаданные checkpoint.
- Локальное распознавание речи `/mic` перешло с `vosk` на `tinyasr`. `/mic on` и `/mic status` скачивают `en-ru-uk.tzf` и `silero_vad.onnx` в `~/.haratsan/stt`, если их ещё нет. При первом запуске TUI показывает ход скачивания. `/doctor` проверяет микрофон и STT-модель.

## v0.3.0 - 30 декабря 2026

- Slash-команды тестов: `/test_scan`, `/test_plan`, `/test_propose_plan`, `/test_dashboard`, `/test_run` и `/test_ui`.
- Git slash-команды: `/git status`, `/git diff`, `/git commit` и остальные формы `/git ...`.
- Однострочный вызов tool в чате остаётся одной строкой. Длинные tool-блоки сворачиваются после восьми строк; `Ctrl+G` разворачивает или сворачивает последний свёрнутый блок.
- `/test_dashboard` - dashboard упавших тестов: stack, reproduce, repair и повтор. Contract и UI kinds идут тем же generate/run/repair, что unit. Смешанный pass/fail помечает тест как flaky; `Q` ставит карантин, следующие прогоны его пропускают. Generate предпочитает символы с непокрытыми строками, если есть coverage.
- После записи совпавшие security findings показываются рядом с diff в ленте. `/security` идёт explain -> патч -> review. `/security sarif` пишет SARIF; `/security github` печатает аннотации GitHub.
- `/wiki drift` перечисляет wiki-токены, которых нет в коде. `/wiki update` переписывает кэш страниц wiki, которые упоминают текущий diff.
- Checkpoint закрывается после пачки правок, `/undo` откатывает эту пачку. `/rewind` открывает браузер checkpoint с preview дельт. Auto-compact пишет «сделано / осталось» в footer. `/review` и `/auto_review` печатают в transcript без записи в историю сессии.
- Каждая запись или патч показывает diff в ленте чата. `/git diff` открывает overlay: scope turn / working / branch / committed, дерево файлов, unified или split, отклонение строк и частичное применение.
- Confirm для записи и shell показывает argv, cwd и короткий diff. `s`/`p` запоминают разрешение на сессию или проект; `d`/`D` - запрет. Неразобранный shell всегда спрашивает.
- `/undo` возвращает prompt в composer; `/redo` применяет последние отменённые правки.
- `Ctrl+P` открывает палитру slash-команд и клавиш. История - `Ctrl+N`. Клавиши можно задать в `[keybinds]`.
- Markdown в чате рисует Mermaid по ширине панели и показывает формулы.
- Вывод в `head` завершается чисто.
- Локальный микрофон в TUI: распознавание речи в том же процессе `haratsan`.
- `/mic on` и `/mic status` скачивают `libvosk` в `~/.haratsan/lib` и STT-модель в `~/.cache/vosk`, если их ещё нет. При первом запуске TUI показывает ход скачивания.
- `/mic` слушает того же агента `coding` / `tests`: речь и набор идут в один цикл (slash, `!shell`, tools, история сессии). Ответ агента остаётся в чате.
- Пока агент занят, сказанная фраза правит текущий ход, как `Enter`.
- Запись и shell подтверждаются TUI `y` / `n`.
- `/mic on` включает слух, `/mic off` выключает; `/mic` и `/mic status` показывают слух, микрофон и STT-модель.
- `/mic devices` выбирает микрофон.
- `/doctor` проверяет микрофон, `libvosk` и STT-модель.
- Кэш и состояние проекта лежат в `~/.haratsan/projects/<hash>/`: индекс, указатель сессии, checkpoints, audit, тесты, docs, wiki и SSH-сессии.
- `haratsan daemon` держит агента и сессию в фоне на локальном unix socket и loopback HTTP.
- `--server` подключает TUI или `--plain` к daemon; `--standalone` оставляет один процесс. Если daemon уже запущен, старт подключается к нему.
- HTTP/JSON API daemon: открыть сессию, отправить задачу, читать поток событий, steer, cancel и ответ на permission.
- Несколько клиентов открывают одну сессию и видят один ход агента.
- `haratsan acp` позволяет редактору запускать Haratsan как внешнего агента по Agent Client Protocol.

## v0.2.2 - 23 декабря 2026

- Палитра `@file` / `@Symbol` кэширует индекс проекта между нажатиями и показывает однострочный preview.
- `!<команда>` выполняет shell и пишет вывод в transcript.
- `/btw <вопрос>` отвечает по контексту сессии без записи в историю.
- Внешний редактор берёт `VISUAL`, затем `EDITOR`; multiline prompt сохраняется, composer растёт по числу строк.
- `/find` - инкрементальный поиск по загруженным сообщениям чата.
- Служебные команды перенесены в TUI slash: `/doctor`, `/ui init|doctor`, `/models`, `/providers`; в CLI остаются `version` и `update`.
- Transcript чата показывает Markdown (заголовки, списки, цитаты, таблицы, код, выделения, ссылки).

## v0.2.1 - 14 декабря 2026

- При первом запуске TUI спрашивает язык интерфейса (English / Русский), если `locale` не задан; выбор пишется в `~/.haratsan/haratsan.toml` (`--locale` пропускает вопрос).
- Запуск без пути открывает picker проектов (недавние + обзор / открыть новый), а не последний root; `Esc` выходит, если проект ещё не выбран.
- Имена Linux-ассетов без `-unknown-` (`x86_64-linux-gnu` / `x86_64-linux-musl`); `install.sh` и `haratsan update` предпочитают **gnu** на обычном Linux (musl - fallback); musl-сборки целиком статичнее.
- Во время запроса TUI показывает живую активность (ход модели / имя tool + spinner), бейджи **Думает** / **Работает** и компактные строки `-> tool(args)` в транскрипте.
- В статус-баре `ctx` только использованные токены (без дефолтного лимита `/6000`).
- `/web_search` больше не падает на кириллице в HTML; HTTP `User-Agent` берёт реальную версию пакета (`haratsan/<version>`).

## v0.2.0 - 09 декабря 2026

- Несколько сессий в одном TUI: вкладки с кэшем экрана, переключение `Ctrl+Tab` / `Ctrl+Shift+Tab`, новая вкладка - `Ctrl+T` или `/tab`.
- Параллельные агенты на одном проекте: у каждой вкладки свой `Job` и свой `session_id`; фоновые вкладки продолжают работать.
- Во время работы агента: `Enter` правит текущий ход (steer), `Alt+Enter` ставит prompt в очередь pending.
- Git worktrees в project picker (`->`): открыть, создать (`+` / `Ctrl+N`), удалить (`Del`).
- Graph analysis без heuristic/`graph.json`: query-слой в `code_graph` поверх `GraphStore`.
- Сохранение chat-сессии больше не переключает workspace `active_id` - меньше гонок между вкладками.
- Самообновление: `haratsan version` / `haratsan update` (+ `--check` / `--force`); в TUI `/version` и `/update`; мягкое уведомление, если на GitHub есть более новый релиз.
- LLM streaming больше не рвётся общим HTTP timeout; лимиты connect/idle и автоматический reconnect при сетевых/stream ошибках.
- Tool packs по режиму (`coding` / `tests`); в system prompt только зарегистрированные tools; параллельные read-only tool batches.
- Общий tests run state (`.haratsan/tests_run.json`) между overlay `/tests` и domain tools; падение `run_tests` пишет `last_repair.json`.
- MCP stdio (`command`/`args`) с durable session; failover LLM-провайдеров; structured memory при compact.
- AST chunking (`haratsan-analysis::chunking`): нарезка по tree-sitter (функция/метод/класс/модуль/блок), overlap только на границах (docs/attrs + контекст), lexical окна `fallback`; общий `AstChunk` / `ChunkStore` для embeddings и дальше lexical/retrieval.
- Единый `IndexService`: Merkle sync, sparse n-gram lexical index, hybrid search, `prepare_edit_context`, template module summaries, `explore_project`; `/index` пересобирает все слои; после write - `touch`.
- Описания tools, статус индекса в TUI, блоки Index/summaries в prompt и заголовки `prepare_edit_context` идут через `haratsan-core::i18n` (en/ru).

## v0.1.0 - 06 декабря 2026

- Первая сборка.
