# Changelog

## v0.3.0 - dev

- Локальный голос в TUI: распознавание и синтез речи в том же процессе `haratsan`.
- `/voice on` и `/voice status` скачивают `libvosk` в `~/.haratsan/lib` и модели речи в `~/.cache/vosk`, если их ещё нет. При первом запуске TUI показывает ход скачивания.
- `/voice` слушает и озвучивает того же агента `coding` / `tests`: речь и набор идут в один цикл (slash, `!shell`, tools, история сессии).
- В чате полный ответ агента; вслух короткая простая версия. Числа читаются словами.
- Пока звучит ответ, слух ждёт; пока агент занят, сказанная фраза правит текущий ход, как `Enter`.
- Запись и shell подтверждаются TUI `y` / `n`.
- `/voice on` включает слух, `/voice off` выключает; `/voice` и `/voice status` показывают слух, устройства и модели.
- `/voice devices` выбирает микрофон и динамики.
- `/doctor` проверяет микрофон, динамики, библиотеки и модели STT/TTS.
- Кэш и состояние проекта лежат в `~/.haratsan/projects/<hash>/`: индекс, указатель сессии, checkpoints, audit, тесты, docs, wiki и SSH-сессии.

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
