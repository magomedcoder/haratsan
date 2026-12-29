use super::Msg;

pub(crate) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::ErrorPrefix => "ошибка: ",
        Msg::CancelHint => "\n^C - отмена после текущего шага...",
        Msg::NoGoals => "нет целей",
        Msg::LlmUnavailable => "LLM-сервер недоступен - запустите его, затем /model",
        Msg::PlaywrightInit => "Playwright инициализирован в",
        Msg::ConfigLabel => "конфиг",
        Msg::TestsLabel => "тесты",

        Msg::TuiNeedsTty => {
            "haratsan требует интерактивный терминал; используйте `haratsan -w PATH --plain`, или запустите в TTY"
        }
        Msg::TitleCommands => " /команды↑↓TabEnter ",
        Msg::TitleSlashArgs => " /параметры↑↓TabEnter ",
        Msg::TitleOpenProject => " открыть проект ",
        Msg::TitleFiles => " @файлы ",
        Msg::TitleWorktrees => " worktrees ",
        Msg::PopupNoMatches => "нет совпадений",
        Msg::AttachHint => "прикрепить файл или символ",
        Msg::SlashHelp => "команды и клавиши",
        Msg::SlashScan => "язык проекта и тесты",
        Msg::SlashPlan => "план тестов (unit|integration|ui|contract|all)",
        Msg::SlashRun => "запуск агента с промптом",
        Msg::SlashClear => "очистить сессию чата",
        Msg::SlashAudit => "сводка возможностей",
        Msg::SlashExit => "выйти из сессии",
        Msg::SlashGrep => "поиск regex по репо",
        Msg::SlashSymbol => "определение символа",
        Msg::SlashRefs => "ссылки на символ",
        Msg::SlashSearch => "гибридный lexical и semantic поиск",
        Msg::SlashIndex => "статус / rebuild индекса",
        Msg::SlashMap => "карта структуры проекта",
        Msg::SlashListFiles => "список файлов проекта",
        Msg::SlashShowFile => "outline исходника или текст PDF/office/изображения",
        Msg::SlashConvert => "конвертировать документ (txt|md|pdf)",
        Msg::SlashManual => "открыть manual",
        Msg::SlashRecent => "недавние проекты",
        Msg::SlashSession => "список / смена / новая сессия чата",
        Msg::SlashPrune => "удалить сохранённые сессии",
        Msg::SlashDiff => "просмотр git diff",
        Msg::SlashBranch => "переключение ветки",
        Msg::SlashProposePlan => "превью плана перед run",
        Msg::SlashSecurity => "скан -> explain -> review патча",
        Msg::SecurityOverlayTitle => "безопасность",
        Msg::PickerStatusProject => "корень проекта - Ctrl+Enter / Ctrl+S открыть",
        Msg::PickerStatusNav => {
            "↑↓ навигация  Enter папка  -> worktrees  Ctrl+Enter выбрать  Esc отмена"
        }
        Msg::PickerStatusRecents => {
            "недавние проекты (* )  Enter открыть  ниже папки - новый проект  Esc выход"
        }
        Msg::PickerStatusWorktrees => {
            "worktrees - Enter открыть  имя в filter затем +/Ctrl+N  Del удалить  <- назад  Esc"
        }
        Msg::PickerWorktreeCreated => "worktree создан: {path}",
        Msg::PickerWorktreeCreateFailed => "не удалось создать worktree: {err}",
        Msg::PickerWorktreeRemoved => "worktree удалён: {path}",
        Msg::PickerWorktreeRemoveFailed => "не удалось удалить worktree: {err}",
        Msg::PickerWorktreeNeedName => "введите имя ветки в filter, затем + или Ctrl+N",
        Msg::PickerFilter => "фильтр",
        Msg::PickerProjectTag => "[проект]",
        Msg::PickerWorktreeTag => "[worktree]",
        Msg::SessionFailedOpen => "не удалось открыть проект",
        Msg::SessionFixHint => "исправьте проект / конфиг, затем Ctrl+O",
        Msg::SessionStatusDryRun => "dry-run  Enter отправить  @файл  /help",
        Msg::SessionStatusAuto => "auto-approve  Enter отправить  @файл  /help",
        Msg::SessionStatusBlocked => "write/shell требуют y/N  Enter отправить  @файл  /help",
        Msg::SessionCleared => "сессия очищена",
        Msg::SessionSwitched => "сессия готова",
        Msg::SessionRunning => "выполняется... Esc отмена",
        Msg::SessionEscHint => "Esc отмена",
        Msg::SessionCancelReq => "запрошена отмена...",
        Msg::SessionHelp => {
            "\
Haratsan - справка

Клавиши
  Enter            отправить (во время работы: steer текущего хода)
  Alt+Enter        поставить prompt в очередь после run
  Shift+Enter / Ctrl+Enter / Ctrl+J   новая строка в вводе
  Esc Esc          отмена / закрыть overlay
  Ctrl+C Ctrl+C    выход
  Ctrl+O           открыть проект
  Ctrl+T           новая вкладка сессии
  Ctrl+Tab         следующая вкладка
  Ctrl+Shift+Tab   предыдущая вкладка
  Ctrl+R           поиск по истории ввода
  Ctrl+X Ctrl+E    внешний редактор
  Ctrl+G           развернуть или свернуть последний блок
  ↑↓ / PgUp PgDn   прокрутка диалога
  y / Enter        разрешить tool
  n / Esc          отклонить tool

Редактирование ввода
  Ctrl+A / E       начало / конец строки
  Ctrl+Home / End  начало / конец текста
  Ctrl+W / U / K   удалить слово / до начала / до конца
  Ctrl+Y           вставить удалённое
  Ctrl+P           палитра команд
  Ctrl+N           история ввода
  Ctrl+<- / ->       по словам
  Ctrl+V           вставка (bracketed paste / буфер)
  Shift+Insert     вставка
  мышь             выделение / копирование / вставка как в терминале
  ↑↓ / PgUp / PgDn прокрутка сообщений чата

Вложения
  @path            прикрепить файл или папку
  @path#L10-40     диапазон строк
  @Symbol          переход к символу
  !команда         shell, вывод в transcript

Команды"
        }
        Msg::SessionUnknownCmd => "неизвестная команда; /help",
        Msg::SessionUsageRun => "usage: /run <prompt>",
        Msg::SessionNoGoals => "нет целей в плане",
        Msg::SessionBadKind => "неверный kind",
        Msg::SessionEmptyResponse => "(пустой ответ)",
        Msg::SessionError => "ошибка - смотрите диалог",
        Msg::SessionThreadExit => "поток агента завершился",
        Msg::SupportedWord => "поддерживается",
        Msg::UnsupportedWord => "не поддерживается",
        Msg::PermTitle => " разрешить tool? ",
        Msg::PermPrompt => "нужно разрешение - y/n",
        Msg::ComposerPlaceholder => "Спросите Haratsan...  (@файл  /команды  !shell)",
        Msg::EmptyTranscript => "Напишите промпт или /help",
        Msg::EmptyWorktrees => "нет git worktrees",
        Msg::DoctorTitle => "# doctor\n\n",
        Msg::DoctorOk => "ok",
        Msg::DoctorFail => "FAIL",

        Msg::BadgeThinking => "Думает",
        Msg::BadgeWorking => "Работает",
        Msg::BadgePerm => "доступ",
        Msg::BadgePlan => "ПЛАН",
        Msg::StatusIdle => "ожидание",
        Msg::CtxGauge => "ctx {used}",
        Msg::PermWaitYn => "ждём y/N",
        Msg::StatusHelpHint => " /help",
        Msg::StatusOpenEditor => "Ctrl+E - открыть $EDITOR",
        Msg::TuiDryRunBadge => "dry-run",
        Msg::TuiNoProject => "нет проекта",
        Msg::WinTitleBusy => "Haratsan · занят · {model}",
        Msg::WinTitleIdle => "Haratsan · ожидание",
        Msg::WinTitlePicker => "Haratsan · открыть проект",
        Msg::PermAllow => "разрешить",
        Msg::PermDeny => "отклонить",
        Msg::ComposerRevSearch => "поиск-назад: ",

        Msg::SessionOpenFailed => "не удалось открыть сессию: {err}",
        Msg::AuditFailed => "аудит не удался: {err}",
        Msg::ScanFailed => "scan не удался: {err}",
        Msg::ScanSummary => "язык={lang} пакет={pkg} cmd={cmd}",
        Msg::PlanFailed => "план не удался: {err}",
        Msg::GitCheckoutOk => "переключено на {branch}",
        Msg::GitCheckoutFailed => "checkout не удался: {err}",
        Msg::GitCheckoutError => "ошибка checkout: {err}",
        Msg::ProposePlanApproved => "/propose_plan (одобрено)",
        Msg::ProposePlanTitle => "план ({kind})",
        Msg::ProposePlanPrompt => "Выполни этот план тестов:\n{body}\nОтвечай с прогрессом.",
        Msg::UsageGrep => "usage: /grep <pattern>",
        Msg::UsageSymbol => "usage: /symbol <name>",
        Msg::UsageRefs => "usage: /refs <name>",
        Msg::UsageSearch => "usage: /search <запрос>",
        Msg::UsageShowFile => "usage: /show_file <path>",
        Msg::UsageModifyFile => {
            "usage: /modify_file <path>  (задайте old/new или диапазон строк через аргументы tool)"
        }
        Msg::UsageConvert => "usage: /convert <path> [txt|md|pdf]",
        Msg::UsageMoveFile => "usage: /move_file <from> <to>",
        Msg::UsageDeleteFile => "usage: /delete_file <path>",
        Msg::UsageCreateDirectory => "usage: /create_directory <path>",
        Msg::UsageMoveDirectory => "usage: /move_directory <from> <to>",
        Msg::UsageDeleteDirectory => "usage: /delete_directory <path>",
        Msg::SlashMoveFile => "переместить или переименовать файл",
        Msg::SlashDeleteFile => "удалить файл",
        Msg::SlashCreateDirectory => "создать каталог",
        Msg::SlashMoveDirectory => "переместить каталог",
        Msg::SlashDeleteDirectory => "удалить пустой каталог",
        Msg::GrepFailed => "grep не удался: {err}",
        Msg::ToolMissing => "tool {name} отсутствует",
        Msg::ToolFailed => "{name} не удался: {err}",
        Msg::IndexRebuilt => "индекс пересобран: {n} символов",
        Msg::IndexRebuildFailed => "пересборка индекса не удалась: {err}",
        Msg::SessionCmdError => "/session: {err}",
        Msg::PruneUsage => "usage: /prune <id|-w|-o <days>|all>",
        Msg::PruneDone => "удалено сессий: {n}",
        Msg::PruneError => "/prune: {err}",
        Msg::SessionSwitchFailed => "смена сессии не удалась: {err}",
        Msg::SessionOutcomeOk => "ok",
        Msg::SessionOutcomeCancelled => "отменено",
        Msg::SessionOutcomeLine => "ходы={turns} tools={tools}{status}",
        Msg::EditorFailed => "редактор: {err}",

        Msg::ManualContent => {
            "\
# Справка Haratsan

## Навигация
- Enter - отправить промпт
- @path / @Symbol - вложение
- !команда - shell, вывод в transcript
- /btw - вопрос по контексту без записи в историю
- /find - поиск по загруженным сообщениям
- /команды - палитра slash
- Esc Esc - отмена / закрыть overlay
- Ctrl+C Ctrl+C - выход
- Ctrl+R - поиск по истории
- Ctrl+X Ctrl+E - внешний редактор

## Конвейеры
/tests - scan -> plan -> generate -> run -> repair -> eval (f = починить упавшие)
/security - findings -> Enter explain -> p черновик патча -> a применить
/wiki - статус sync/analyze/plan/run

## Slash
/scan /plan /tests /run /grep /symbol /refs /search /index /map /list_files
/show_file /convert /wiki /security /model /init
/manual /diff /branch /recent /session /prune /propose_plan /audit /clear /exit
/undo /redo

## Анализ (авто-контекст + tools)
project_map и сводка символов попадают в системный промпт при index=true.
Tools: find_symbol, graph_callers/callees, semantic_search (embeddings opt-in).

## Документы (PDF / office / OCR)
/show_file path.pdf|docx|png - текст (pdftotext / soffice / tesseract)
/convert path - в txt|md|pdf -> ~/.haratsan/projects/.../docs/converted/
Agent tools: show_file, convert_document. /init, затем «суммируй PDF».

## Wiki
/wiki status|sync|analyze|run - UI-сценарии из docs/wiki

## Approvals
y/N для write/shell; approve/reject плана через /propose_plan
"
        }
        Msg::ManualTocTitle => " оглавление ",
        Msg::ManualTitleSearching => " /manual  Alt+S поиск: {q}_ ",
        Msg::ManualTitleIdle => " /manual  Alt+S поискEsc закрыть ",
        Msg::ManualSearchNoMatches => "(нет совпадений)",
        Msg::PlanOverlayFooter => " a одобритьr отклонитьe правитьEsc отмена ",
        Msg::PlanOverlayTitle => " propose_plan ",
        Msg::DiffUnavailable => "(git diff недоступен)",
        Msg::DiffClean => "(чистое дерево)",
        Msg::DiffTitle => "diff",
        Msg::DiffOverlayChrome => {
            " {title}  1ход 2working 3ветка 4commit  u/v  space  r отклонить  a применить  Esc "
        }
        Msg::BranchNone => "(нет git веток)",
        Msg::BranchItemTag => "ветка",
        Msg::BranchOverlayTitle => " веткиEnter checkoutEsc ",
        Msg::SessionsNone => "(нет сессий)",
        Msg::SessionsNewHint => "n = новая",
        Msg::SessionTitleEmpty => "(пусто)",
        Msg::SessionsOverlayTitle => " сессииEnter открытьn новаяEsc ",
        Msg::RecentHasHaratsan => "есть .haratsan",
        Msg::RecentProject => "проект",
        Msg::RecentOverlayTitle => " недавние проектыEnterEsc ",

        Msg::PickerOkStatus => "ok: {path} ({word})",
        Msg::PickerWarnStatus => "warn: {err}",
        Msg::ReplBanner => "haratsan --plain - REPL агента. /help для команд, Ctrl+C выход.",
        Msg::ReplPrompt => "haratsan> ",
        Msg::ReplSlashHelp => {
            "\
Команды:
  /mode [coding|tests]
  /permissions [auto|prompt|readonly]
  /compact
  /undo
  /redo
  /rewind [turn-id]
  /doctor
  /ui init|doctor
  /models
  /providers
  /scan
  /plan [kind]
  /run <prompt>
  /clear
  /audit
  /grep <pat>
  /symbol <name>
  /refs <name>
  /search <q>
  /index status|rebuild
  /map
  /list_files
  /show_file <path>
  /convert <path> [txt|md|pdf]
  /move_file <from> <to>
  /delete_file <path>
  /create_directory <path>
  /move_directory <from> <to>
  /delete_directory <path>
  /exit"
        }
        Msg::AuditEmpty => "аудит: пусто",
        Msg::AuditHeader => "аудит: {n} действий",

        Msg::PlainNeedsPath => "`--plain` требует -w PATH",
        Msg::SecurityDryRunHint => "dry-run (не применено)",
        Msg::FindingNotFound => "находка не найдена: {id}",
        Msg::ReplTurnsLine => "- ходы={turns} tools={tools} tokens≈{tokens} {status}",
        Msg::ErrPathEscapes => "путь выходит за корень проекта: {path}",
        Msg::ErrPathForbidden => "путь запрещён: {detail}",
        Msg::ErrPathNeedsUpdate => "отказ перезаписать существующий файл",
        Msg::ErrManifestWrite => "отказ писать манифест {name}",
        Msg::ErrGateNoAssertion => "gate: нет утверждения (assert/expect/REQUIRE)",
        Msg::ErrGateWeakTest => "gate: слабый тест (только snapshot/sleep без проверки поведения)",
        Msg::ErrGateForbiddenNetwork => "gate: запрещённая сеть/Docker во внешнем сервисе",
        Msg::ErrGateUnitNetwork => "gate: unit-тест тянет сеть/БД - используйте integration",
        Msg::DoctorNoAdapter => "нет адаптера",
        Msg::DoctorNotRequired => "не требуется",
        Msg::DoctorGradlewFound => "gradlew найден; connectedAndroidTest потребует device/emulator",
        Msg::DoctorGradlewMissing => "gradlew не найден",
        Msg::DoctorUiState => "framework={framework} ready={ready}",
        Msg::DoctorSecurityRules => "правил: {n}, enabled={enabled}, deep={deep}",
        Msg::SecScanSummary => "проверка безопасности: находок {n} ({pack} {version})",
        Msg::SecScanFailed => "проверка безопасности не удалась: {err}",
        Msg::SecNoteLine => "заметка: {note}",
        Msg::PermPromptCli => "Разрешить {tool}? {preview} [y/N] ",
        Msg::IoRead => "чтение {path}",
        Msg::IoWrite => "запись {path}",
        Msg::IoCreate => "создание {path}",
        Msg::IoParse => "разбор {path}",
        Msg::AgentDeadline => "агент превысил deadline {secs}s",
        Msg::UnknownTool => "неизвестный tool: {name}",
        Msg::AgentStepModel => "ход {turn}: вызов модели",
        Msg::AgentStepDone => "готово",
        Msg::AgentStepTool => "tool {name}",
        Msg::WarnFlutterIntegration => {
            "пакет integration_test отсутствует; цели Flutter integration пропускаются"
        }
        Msg::WarnUiSkipped => "пропуск UI-цели '{symbol}': UI-раннер не готов",
        Msg::WarnPlaywrightMissing => {
            "Playwright не установлен; перед UI-тестами выполните `/ui init`"
        }
        Msg::NoteDockerAllowed => {
            "allow_docker=true: tool docker_info доступен агенту; внешние сервисы по-прежнему не поднимаются автоматически"
        }
        Msg::NoteApiSurface => {
            "обнаружена API-поверхность (OpenAPI/proto/router) - contract kind доступен"
        }
        Msg::NoteCppKinds => {
            "C++: contract/UI kinds не поддерживаются; unit+integration через gtest"
        }
        Msg::NoteBlankWorkspace => {
            "blank workspace: нет манифеста языка - только wiki/docs -> Playwright UI"
        }
        Msg::NoteBlankNeedUiInit => {
            "Playwright ещё не scaffold - выполните `/ui init` или `wiki run --write`"
        }
        Msg::NoteAndroidOptIn => {
            "Android-проект: instrumented-тесты требуют run.android_opt_in = true в ~/.haratsan/haratsan.toml"
        }
        Msg::NoteVenv => "найден .venv",
        Msg::NoteLaravel => "обнаружен Laravel",

        Msg::ErrContextTooLarge => "контекст для '{symbol}' превышает max_context_chars ({max})",
        Msg::ErrParseDraftFromLlm => "не удалось разобрать тестовый файл из ответа модели",
        Msg::ErrEmptyValidateCommand => "пустая команда проверки",
        Msg::ErrUiBaseUnavailable => {
            "UI base_url {base} недоступен, и в package.json нет скрипта запуска (dev/start)"
        }
        Msg::ErrUiBaseMissing => {
            "в playwright.config нет baseURL; укажите use.baseURL на URL приложения (например http://127.0.0.1:3000)"
        }
        Msg::ErrUiStartEarly => "команда старта UI завершилась рано с {status}: {start}",
        Msg::ErrWaitUrlTimeout => "таймаут ожидания {url}",
        Msg::ErrValidateTimeout => "проверка превысила таймаут {secs}с",
        Msg::ErrNoRepairState => "нет сохранённого состояния repair в {path}",
        Msg::ErrNoAdapterForLang => "нет адаптера для {lang}",
        Msg::ErrProjectManifestNotFound => "манифест проекта не найден в {path}",
        Msg::ErrProjectManifestAmbiguous => {
            "несколько проектов в {path}: {candidates} - укажите путь явно"
        }
        Msg::ErrPatchFragmentNotFound => "фрагмент old не найден в {path}",
        Msg::ErrToolArgRequired => "нужен аргумент '{key}' (string)",
        Msg::ErrPlanSymbolNotFound => "символ '{symbol}' не найден в плане",
        Msg::ErrNoPlanItemForSymbol => "нет plan item для {symbol}",
        Msg::ErrNoLastRepairJson => {
            "нет last_repair.json в ~/.haratsan/projects - сначала run_tests с падением"
        }
        Msg::ErrEmptyAdapterArgv => "пустой argv адаптера",
        Msg::ErrDockerDisabled => "docker отключён: run.allow_docker=false",
        Msg::ErrDockerUnavailable => "docker недоступен: {detail}",
        Msg::ErrLlmAccessDenied => "llm HTTP {status}: доступ запрещён: {detail}",
        Msg::ErrLlmHttp => "llm HTTP {status}: {detail}",
        Msg::ErrLlmHttpStatus => "llm HTTP {status}",
        Msg::ErrLlmEmptyResponse => "пустой ответ llm",
        Msg::ErrLlmStreamIdle => "llm стрим без данных {secs}s",
        Msg::ErrLlmStreamTruncated => "llm стрим оборвался неожиданно",
        Msg::LlmReconnecting => "повтор подключения к llm (попытка {n})...",
        Msg::LlmReconnected => "соединение с llm восстановлено",
        Msg::ErrEmbeddingsDisabled => "embeddings выключены ([analysis] embeddings = true)",
        Msg::ErrEmbeddingsModelRequired => "нужен embeddings_model или выбранная chat-модель",
        Msg::ErrSemanticSearchNeedsEmbeddings => {
            "semantic_search: включите [analysis] embeddings = true и постройте индекс"
        }
        Msg::ErrFileNotFound => "файл не найден: {path}",
        Msg::OutlineNoSymbols => "(нет символов)",
        Msg::SessionIdEmpty => "пустой id сессии",
        Msg::SessionIdNoMatch => "нет сессии по префиксу '{prefix}'",
        Msg::SessionIdAmbiguous => "неоднозначный id сессии '{prefix}' ({n} совпадений)",
        Msg::ErrNoModels => "на endpoint нет моделей (GET /models пустой)",
        Msg::ErrModelNeedsSelection => {
            "model не задан: доступно {count} - выберите /model или --model"
        }
        Msg::SlashModel => "выбрать LLM model (из /models)",
        Msg::SlashMode => "сменить режим агента (coding|tests)",
        Msg::SlashPermissions => {
            "показать/задать approvals записи (auto|prompt|readonly|dry-run|show)"
        }
        Msg::SlashCompact => "сжать историю чата сейчас",
        Msg::SlashUndo => "отменить последние правки агента",
        Msg::SlashRewind => "список или восстановление checkpoint-хода",
        Msg::ModeCurrent => "режим: {mode}",
        Msg::ModeSwitched => "режим переключён на {mode}",
        Msg::UsageMode => "usage: /mode [coding|tests]",
        Msg::UsagePermissions => "usage: /permissions [auto|prompt|readonly]",
        Msg::UsageRewind => "usage: /rewind [turn-id]",
        Msg::PermissionsCurrent => "permissions: {mode}",
        Msg::PermissionsSwitched => "permissions -> {mode}",
        Msg::CompactDone => "история сжата",
        Msg::CompactSkipped => "история слишком короткая для сжатия",
        Msg::UndoDone => "отменено ходов: {turns}; восстановлено {written}; удалено {removed}",
        Msg::UndoNothing => "нечего отменять",
        Msg::RewindListEmpty => "нет checkpoint-ходов",
        Msg::RewindListHeader => "checkpoint-ходы (сначала старые):",
        Msg::SlashWiki => "wiki sync/analyze/run по URL или пути",
        Msg::ModelOverlayTitle => " модели  Enter выбрать  r обновить  Esc ",
        Msg::ModelOverlayEmpty => "(нет моделей)",
        Msg::ModelSelected => "model: {model}",
        Msg::ModelSelectHint => "model не задан - /model для выбора (или --model)",
        Msg::ModelNotSetBadge => "model?",
        Msg::ModelBusyReject => "нельзя сменить model пока идёт задача",
        Msg::WikiHelpUsage => {
            "/wiki sync <url|path> | /wiki analyze | /wiki run <url|path> | /wiki status | /wiki drift | /wiki update"
        }
        Msg::WikiStatusLine => {
            "wiki статус: kind={kind} pages={pages} scenarios={scenarios} url={url} path={path}"
        }
        Msg::WikiNoCache => "wiki: нет кэша - /wiki sync <url|path>",
        Msg::WikiStatusError => "wiki status ошибка: {err}",
        Msg::WikiNeedsArg => "/wiki {sub} нужен <url|path>",
        Msg::WikiAlreadyRunning => "wiki: уже выполняется",
        Msg::WikiWorking => "wiki {sub}...",
        Msg::WikiOpOk => "wiki {sub} ок: kind={kind} pages={pages}{extra}",
        Msg::WikiOpFailed => "wiki {sub} ошибка: {err}",
        Msg::WikiAnalyzeWorking => "wiki analyze...",
        Msg::WikiAnalyzeOkTui => {
            "wiki analyze ок: versions={versions} scenarios={scenarios} hubs={hubs} edges={edges}"
        }
        Msg::WikiAnalyzeFailed => "wiki analyze ошибка: {err}",
        Msg::WikiUnknownSub => "/wiki {sub}: используйте sync|analyze|run|status|drift|update",
        Msg::WikiExtraPlanItems => "; plan_items={n}",
        Msg::WikiExtraAnalyzeError => "; analyze ошибка: {err}",
        Msg::WikiExtraScenarios => "; scenarios={n}",
        Msg::NoteWikiHeuristicAnalyze => "wiki analyze: без LLM - только эвристические сценарии",
        Msg::WarnWikiLlmPartial => "wiki LLM analyze частично: {err}",
        Msg::ErrWikiCacheEmpty => "кэш wiki пуст - сначала /wiki sync",
        Msg::ErrWikiNeedUrlOrPath => {
            "укажите url или локальный путь wiki (в ~/.haratsan/projects/.../wiki/source.json ещё ничего нет)"
        }
        Msg::ErrWikiHtmlNoHost => "у url нет host",
        Msg::ErrWikiHtmlZeroPages => "HTML crawl скачал 0 страниц с {url}",
        Msg::ErrWikiMwZeroPages => "MediaWiki не вернул страниц с {api}",
        Msg::ErrWikiMwAllpagesHttp => "allpages HTTP {status}",
        Msg::ErrWikiMwExtractsHttp => "extracts HTTP {status}",
        Msg::ErrWikiMdNotDir => "путь markdown не директория: {path}",
        Msg::ErrWikiMdZeroPages => "markdown-страниц не найдено в {path}",
        Msg::ErrWikiLlmNoJson => "в ответе llm нет JSON-массива",
        Msg::WikiScenarioReason => "wiki сценарий: {title}",
        Msg::WikiPreconditionsHeader => "Предусловия:",
        Msg::WikiScenarioLabel => "Wiki сценарий: {title}",
        Msg::WikiCoverageLabel => "Покрытие: {coverage}",
        Msg::WikiSourcesLabel => "Источники: {sources}",
        Msg::ToolWikiSync => {
            "Скачать wiki в ~/.haratsan/projects (MediaWiki/HTML по url или локальный markdown)"
        }
        Msg::ToolWikiSearch => "Поиск по кэшу wiki (title/body)",
        Msg::ToolWikiScenarioList => {
            "Список UI-сценариев из ~/.haratsan/projects/.../wiki/scenarios.json (после wiki_sync + analyze)"
        }
        Msg::ToolShowFile => {
            "Показать файл: outline для кода или извлечённый/OCR текст для PDF/office/изображений (кэш ~/.haratsan/projects)"
        }
        Msg::ToolConvertDocument => {
            "Конвертировать документ в txt, md или pdf (LibreOffice/pandoc); по умолчанию в ~/.haratsan/projects/.../docs/converted"
        }
        Msg::ToolProjectMap => {
            "Сжатая карта репозитория: языки, пакеты, entrypoints, test roots, дерево"
        }
        Msg::ToolOutlineFile => "Outline символов файла без полного тела",
        Msg::ToolFindSymbol => "Поиск символа по имени/qualname (exact/prefix/fuzzy) в индексе",
        Msg::ToolFindDefinition => "Локация definition символа (+ preview)",
        Msg::ToolFindReferences => "Usages символа (graph callers + text fallback)",
        Msg::ToolGraphLookup => "Узел графа кода по имени/qualname",
        Msg::ToolGraphCallers => "Кто вызывает символ (depth 1-2)",
        Msg::ToolGraphCallees => "Кого вызывает символ (depth 1-2)",
        Msg::ToolGraphPath => "Кратчайший путь A -> B в графе кода",
        Msg::ToolGraphNeighbors => "Локальный контекст графа вокруг символа (callers+callees)",
        Msg::ToolSemanticSearch => {
            "Смысловой поиск по embeddings (opt-in [analysis] embeddings=true)"
        }
        Msg::ToolExpandContext => "Контекст вокруг hit: enclosing symbol, imports, соседние строки",
        Msg::ToolIndexStatus => {
            "Единый статус индекса: Merkle freshness, chunks, lexical, vectors, graph"
        }
        Msg::ToolLexicalSearch => "Точный/partial поиск по sparse n-gram индексу AST-чанков",
        Msg::ToolPrepareEditContext => {
            "Пакет контекста перед правкой: outline + refs/graph + tests (с budget)"
        }
        Msg::ToolExploreProject => {
            "Read-only explore: карта задачи (файлы/символы/notes) для parent session"
        }
        Msg::ToolChangedSymbols => "Символы, затронутые git diff (vs base, по умолчанию HEAD)",
        Msg::ToolScanProject => "Профиль проекта: язык, команды тестов, capabilities",
        Msg::ToolBuildPlan => "Построить план покрытия; сохраняет plan.json в ~/.haratsan/projects",
        Msg::ToolWriteTest => {
            "Сгенерировать тест для символа из текущего/сохранённого плана и записать (или dry-run)"
        }
        Msg::ToolRunTests => "Прогнать тест по пути через validate_draft",
        Msg::ToolRepairTest => "Один шаг repair: по ошибке прогона починить тест через LLM",
        Msg::ToolDebugFailure => {
            "Разобрать traceback/лог прогона: класс ошибки, фреймы, совет (debug --reproduce-only)"
        }
        Msg::ToolRunArgv => {
            "Запустить whitelist argv адаптера для проверки теста (filter_name / path)"
        }
        Msg::ToolDockerInfo => "Проверить доступность Docker (только если run.allow_docker=true)",
        Msg::ToolSecurityScan => {
            "Защитный security scan: secrets, RCE sinks, риски конфигов (только чтение)"
        }
        Msg::ToolSecurityExplain => {
            "Объяснить security finding по id (только defensive remediation)"
        }
        Msg::ToolSecurityPatch => {
            "Черновик или применение defensive harden-патча (запись; нужно подтверждение)"
        }
        Msg::ToolProposePlan => {
            "Режим плана: отправить план реализации (Markdown). Запись заблокирована до одобрения."
        }
        Msg::ToolReadFile => "Прочитать файл проекта по относительному пути",
        Msg::ToolListDir => "Список файлов и каталогов",
        Msg::ToolGlob => "Найти файлы по шаблону (substring/suffix, напр. *.rs или test_)",
        Msg::ToolGrep => {
            "Поиск regex по исходникам: path:line:col + snippet; фильтры glob/path_prefix/lang"
        }
        Msg::ToolWriteFile => {
            "Записать файл (в mode=tests - только тестовые пути; в mode=coding - любой путь в корне проекта)"
        }
        Msg::ToolModifyFile => {
            "Изменить файл: заменить диапазон строк (start_line/end_line + content/new) или фрагмент old->new"
        }
        Msg::ToolApplyPatch => "Применить простой unified-like patch: заменить old на new в файле",
        Msg::ToolMoveFile => "Переместить или переименовать файл внутри корня проекта",
        Msg::ToolDeleteFile => "Удалить файл (не каталог) внутри корня проекта",
        Msg::ToolCreateDirectory => "Создать каталог; ошибка, если путь уже существует",
        Msg::ToolMoveDirectory => "Переместить каталог на путь, которого ещё нет",
        Msg::ToolDeleteDirectory => "Удалить пустой каталог внутри корня проекта",
        Msg::ToolGitStatus => "git status --branch --short",
        Msg::ToolGitDiff => "git diff; опционально base ref (как --base)",
        Msg::PromptToolsHeader => "# Tools",
        Msg::PromptIndexHeader => "# Индекс",
        Msg::PromptIndexBody => {
            "- freshness: {freshness}\n- merkle: {merkle}\n- chunks: {chunks} postings: {postings} vectors: {vectors} summaries: {summaries}"
        }
        Msg::PromptModuleSummariesHeader => "# Сводки модулей",
        Msg::SessionIndexStatus => "{id}{mode} · idx:{freshness} c:{chunks}",
        Msg::IndexFresh => "актуален",
        Msg::IndexStale => "устарел",
        Msg::IndexBuilding => "сборка",
        Msg::IndexEmpty => "пуст",
        Msg::RetrievalTargets => "# Цели",
        Msg::RetrievalOutlines => "# Outlines",
        Msg::RetrievalGraphNeighborhood => "# Окрестность графа",
        Msg::RetrievalRelatedTests => "# Связанные test roots",
        Msg::RetrievalChunkSnippets => "# Фрагменты чанков",
        Msg::RetrievalImpactPreview => "# Предпросмотр влияния",
        Msg::RetrievalNoCallers => "{name}: нет известных callers в графе",
        Msg::RetrievalEditImpacts => "правка {name} затрагивает: {names}",
        Msg::RetrievalTruncated => "\n\n[truncated: контекст правки превысил budget]",
        Msg::ToolShell => "Запустить shell-команду в workspace (в audit; вывод ограничен)",
        Msg::ToolFindDupes => "Найти дубликаты содержимого файлов (по hash) в проекте",
        Msg::ToolFillInMiddle => "Fill-in-the-middle: дополнить между prefix и suffix через LLM",
        Msg::ToolLoadSkill => "Загрузить инструкции SKILL.md по имени",
        Msg::ToolKnowledge => "Список/поиск/чтение knowledge-бандлов в .haratsan/knowledge",
        Msg::ToolUpdateMemory => "Заменить постоянный MEMORY.md в .haratsan/",
        Msg::ToolSubagent => "Запустить named custom/builtin subagent (explore|tests|docs|list)",
        Msg::ToolContinueSubagent => "Продолжить завершённый subagent по id follow-up сообщением",
        Msg::ToolWriteDocument => "Записать markdown/text документ в проект (docs helper)",
        Msg::ToolListSkills => "Список обнаруженных skills из project и global каталогов",
        Msg::ToolCreatePatch => {
            "Создать unified diff патч working tree (опционально только tests/)"
        }
        Msg::ToolReviewDiff => "LLM-ревью git diff: summary + риски + предложения",
        Msg::ToolGitAdd => "git add paths (никогда не коммитит)",
        Msg::ToolGitCommit => "git commit -m (нужен явный message; без автокоммитов)",
        Msg::ToolGitPush => "git push",
        Msg::ToolGitPull => "git pull",
        Msg::ToolGitFetch => "git fetch",
        Msg::ToolGitStash => "git stash push|pop|list",
        Msg::ToolGitCheckout => "git checkout / switch (-b для создания)",
        Msg::ToolGitMerge => "git merge branch в HEAD (--ff-only, если не merge_commit)",
        Msg::ToolGitRebase => "git rebase на target (по умолчанию origin/main или main/master)",
        Msg::ToolGitSquash => {
            "Squash коммитов ветки с merge-base main/master (отказ на main/master)"
        }
        Msg::ToolGitCherryPick => "git cherry-pick <commit>",
        Msg::ToolGitRevert => "git revert --no-edit <commit>",
        Msg::ToolGitRestore => "git restore path (или --staged)",
        Msg::ToolGitInit => "git init в корне workspace",
        Msg::ToolGitBisect => "git bisect start|good|bad|reset|run (опционально rev или cmd)",
        Msg::ToolGitAbort => "Прервать rebase|merge|cherry-pick|revert (git <op> --abort)",
        Msg::ToolBuild => "Автоопределение и запуск build-команды проекта (cargo/npm/go/...)",
        Msg::ToolFetchUrl => "Скачать URL как читаемый текст",
        Msg::ToolBrowse => "Открыть веб-страницу по url; title + excerpt + нумерованные ссылки",
        Msg::ToolWebSearch => "Поиск в веб через DuckDuckGo HTML; нумерованные результаты",
        Msg::ToolSshExec => {
            "Удалённая команда через ssh (host из конфига/args); SSH_ASKPASS если задан"
        }
        Msg::ToolSshConnect => {
            "Проверить SSH и записать host в ~/.haratsan/projects/.../ssh/sessions.json"
        }
        Msg::ToolSshDisconnect => "Удалить host из ~/.haratsan/projects/.../ssh/sessions.json",
        Msg::ToolScp => {
            "Копировать файлы через scp (upload=local->remote или download=remote->local)"
        }
        Msg::ToolSftpPut => "Загрузить локальный файл через sftp batch put",
        Msg::ToolSftpGet => "Скачать удалённый файл через sftp batch get",
        Msg::ErrDocsMissingBin => "нужен `{bin}` в PATH (или путь в [documents] в haratsan.toml)",
        Msg::ErrDocsBinFailed => "инструмент `{bin}` ошибся: {err}",
        Msg::ErrDocsNotFound => "документ не найден: {path}",
        Msg::ErrDocsExtract => "не удалось извлечь текст из {path}: {err}",
        Msg::ErrDocsOcr => "OCR не удался для {path}: {err}",
        Msg::ErrDocsConvert => "конвертация не удалась для {path}: {err}",
        Msg::ErrDocsUnsupportedConvert => "нельзя конвертировать {kind} в {to}",
        Msg::DocsShowOk => {
            "show {path} kind={kind} source={source} engine={engine} cache_hit={hit} chars={chars}"
        }
        Msg::DocsConvertOk => "сконвертировано {path} -> {out} через {engine}",

        Msg::PlanModeOn => "режим плана ВКЛ (запись заблокирована до одобрения propose_plan)",
        Msg::PlanModeOff => "режим плана ВЫКЛ",
        Msg::PlanApproved => "план одобрен; режим плана выключен",
        Msg::PlanRejected => "план отклонён",
        Msg::PlanModeToggle => "режим плана {state}",
        Msg::PlanModeUnknownArg => "неизвестный аргумент plan_mode: {arg} (on|off|approve|reject)",
        Msg::StateOn => "ВКЛ",
        Msg::StateOff => "ВЫКЛ",
        Msg::PendingEmpty => "(очередь пуста)",
        Msg::PendingHeader => "pending:",
        Msg::PendingItemLine => "  {i}. {text}\n",
        Msg::PendingDeleted => "удалён pending #{n}",
        Msg::PendingNotFound => "нет pending #{n}",
        Msg::PendingCleared => "очередь pending очищена",
        Msg::PendingQueued => "в очередь pending #{n}",
        Msg::PendingSteered => "добавлено в текущий ход агента (steer)",
        Msg::SessionBusyNoSwitch => {
            "агент занят - откройте новую вкладку (Ctrl+T), не переключайте сессию"
        }
        Msg::PendingRunningNext => "pending: следующий ({n} осталось)",
        Msg::UsagePending => "usage: /pending [list|delete N|clear] (получено {sub})",
        Msg::UsagePendingDelete => "usage: /pending delete <n>",
        Msg::BuildDetected => "обнаружен {bin} {argv}\n{out}",
        Msg::UsageShell => "usage: /shell <command>",
        Msg::UsageFetch => "usage: /fetch <url|remote>",
        Msg::UsageWebSearch => "usage: /web_search <query>",
        Msg::UsageBrowse => "usage: /browse <url>",
        Msg::UsageCommit => "usage: /commit <message>",
        Msg::UsageMerge => "usage: /merge <branch>",
        Msg::UsageCherryPick => "usage: /cherry_pick <commit>",
        Msg::UsageRevert => "usage: /revert <commit>",
        Msg::UsageRestore => "usage: /restore <path>",
        Msg::UsageBisect => "usage: /bisect start|good|bad|reset|run [rev|cmd]",
        Msg::UsageAdd => "usage: /add <paths>",
        Msg::UsageCheckoutBranch => "usage: /branch [-b] <name>",
        Msg::GitDiffUnavailable => "(инструмент git_diff недоступен)",
        Msg::CheckpointLine => "  #{id}  {prompt}  ({n} files)\n",
        Msg::UsageRewindTurn => "usage: /rewind <turn-id> [force]",
        Msg::RewindDone => "откат к #{id}; ходов: {turns}; записано {written}, удалено {removed}",
        Msg::NoSkills => "(нет skills)",
        Msg::ParenNone => "(нет)",
        Msg::AgentsSlashList => {
            "встроенные: explore, tests, docs\nсвои: {custom}\nиспользуйте run_agent"
        }
        Msg::NoTasks => "(нет задач)",
        Msg::UsageFork => "usage: /fork <prompt>",
        Msg::UsageGraph => "usage: /graph <symbol>",
        Msg::InfillHint => "используйте infill с prefix/suffix (или спросите агента)",
        Msg::ModeDeveloper => "режим=coding (developer)",
        Msg::CommitterRole => "роль committer: git_status/diff/commit; без force-push main",
        Msg::StatsReport => {
            "# statistics\nmode={mode}\nplan_mode={plan}\npending={pending}\ncheckpoint_turns={turns}\n{audit}"
        }
        Msg::UsageSlashAudit => "аудит сессии: {audit}\ncheckpoints: {n}",
        Msg::ScheduleHelpDrop => "расписание: YAML в ~/.haratsan/schedules/",
        Msg::ScheduleHelpExample => "пример: cron: \"0 9 * * *\"  workflow: daily.toml",
        Msg::ScheduleDirLabel => "каталог: {path}",
        Msg::ScheduleListEntry => "- {name}",
        Msg::NoWorkflowsIn => "(нет workflow в {dir})",
        Msg::WorkflowsInDir => "workflow в {dir}:\n{list}",
        Msg::WorkflowRunResult => "workflow {name} ok={ok} fail={fail}\n{log}",
        Msg::UsageWorkflowRun => "usage: /workflow run <name|path> [--dry-run]",
        Msg::UsageWorkflow => "usage: /workflow [list|run name] (получено {sub})",
        Msg::AgentInfo => {
            "haratsan coding agent\nroot={root}\nlanguage={lang}\nmode={mode}\ncheckpoints={n}"
        }
        Msg::VerbosityNote => "verbosity={level} (RUST_LOG / --debug для tracing)",
        Msg::InitHaratsanDone => {
            "инициализированы .haratsan/{{skills,knowledge,agents,tasks}} и AGENTS.md в {root}\nДокументы: /show_file (PDF/office/OCR), /convert -> ~/.haratsan/projects/.../docs/converted/\nКонвейеры: /tests  /security  /wiki"
        }
        Msg::NoWorkspaces => "(нет workspace)",
        Msg::WorkspaceCreatedPath => "создан workspace {path}",
        Msg::WorkspaceDeletedName => "удалён workspace {name}",
        Msg::WorkspaceMissing => "нет workspace {name}",
        Msg::UsageWorkspace => "usage: /workspace [list|create name|delete name]",
        Msg::UsageWorkspaceDelete => "usage: /workspace delete <name>",
        Msg::ErrInvalidWorkspaceName => "недопустимое имя workspace",

        Msg::ProvidersNone => "(в конфиге нет providers)",
        Msg::ProvidersLine => "{id}\tkind={kind}\tbase_url={url}{mark}",

        Msg::SysSectionOs => "ОС",
        Msg::SysSectionCpu => "ЦП",
        Msg::SysSectionPower => "Питание",
        Msg::SysSectionGpu => "GPU",
        Msg::SysSectionBuild => "Сборка",
        Msg::SysLabelName => "Имя",
        Msg::SysLabelVersion => "Версия",
        Msg::SysLabelFullName => "Полное имя",
        Msg::SysLabelKernel => "Ядро",
        Msg::SysLabelDistroId => "Дистрибутив",
        Msg::SysLabelHostname => "Хост",
        Msg::SysLabelUptime => "Аптайм",
        Msg::SysLabelLoadAverage => "Load average",
        Msg::SysLabelSwap => "Swap",
        Msg::SysLabelThp => "THP",
        Msg::SysLabelPageSize => "Размер страницы",
        Msg::SysLabelOpenFiles => "Открытых файлов",
        Msg::SysLabelBuildTarget => "Цель сборки",
        Msg::SysLabelModel => "Модель",
        Msg::SysLabelVendor => "Вендор",
        Msg::SysLabelArchitecture => "Архитектура",
        Msg::SysLabelPhysicalCores => "Физ. ядра",
        Msg::SysLabelLogicalCores => "Лог. ядра",
        Msg::SysLabelFrequency => "Частота",
        Msg::SysLabelMemoryTotal => "Память всего",
        Msg::SysLabelMemoryAvailable => "Память доступно",
        Msg::SysLabelSource => "Источник",
        Msg::SysLabelBattery => "Батарея",
        Msg::SysLabelWarmest => "Наиболее горячий",
        Msg::SysLabelMemoryKind => "Тип памяти",
        Msg::SysLabelVram => "VRAM",
        Msg::SysLabelDriver => "Драйвер",
        Msg::SysYes => "да",
        Msg::SysNo => "нет",
        Msg::SysUnknown => "неизвестно",
        Msg::SysPowerMains => "сеть",
        Msg::SysPowerBattery => "батарея",
        Msg::SysPowerUnknown => "неизвестно",
        Msg::SysMemDedicated => "Выделенная",
        Msg::SysMemShared => "Общая",
        Msg::SysMemUnknown => "Неизвестно",
        Msg::SysOpenFilesFmt => "{soft} soft / {hard} hard",
        Msg::SysSwapFmt => "{used} / {total}",
        Msg::SysWarmestFmt => "{temp} °C ({label})",
        Msg::SysVramFmt => "{used}{total}",
        Msg::SysGpuIndex => "[{i}]",
        Msg::SysFeatureSse42 => "SSE4.2",
        Msg::SysFeatureAvx2 => "AVX2",
        Msg::SysFeatureAvx512f => "AVX-512F",
        Msg::SysFeatureNeon => "NEON",
        Msg::SysFeatureSve => "SVE",
        Msg::SysFeatureSve2 => "SVE2",
        Msg::SysFeatureDotprod => "DotProd",
        Msg::SysFeatureI8mm => "I8MM",
        Msg::SysFeatureFp16 => "FP16",
        Msg::SysFeatureBf16 => "BF16",
        Msg::PermUnknownMode => {
            "неизвестный режим разрешений: {mode} (auto|prompt|readonly|dry-run)"
        }
        Msg::PermShowMode => "режим={mode}",
        Msg::PermModeSet => "режим разрешений -> {mode}",
        Msg::PermUsageRevoke => "использование: /permissions revoke TOOL",
        Msg::PermRevoked => "разрешение на сессию отозвано для {tool}",
        Msg::PermNoSessionAllow => "нет разрешения на сессию для {tool}",
        Msg::PermSessionCleared => "разрешения инструментов на сессию сброшены",
        Msg::PermAllowlistEmpty => "(белый список пуст - разрешены все инструменты с записью)",
        Msg::PermAllowlistList => "белый список:\n{list}",
        Msg::PermAllowlistSet => "белый список задан (инструментов: {n})",
        Msg::PermUsageFull => {
            "использование: /permissions [show|mode MODE|revoke TOOL|clear|allowlist [a,b,...]]"
        }
        Msg::PermDenylistLine => "чёрный список: {list}",
        Msg::PermAllowlistLine => "белый список: {list}",
        Msg::PermSessionAllowsLine => "разрешено на сессию: {list}",
        Msg::McpToolDenied => "MCP-инструмент отклонён разрешениями",
        Msg::McpDisabled => "mcp: отключён (задайте [mcp] enabled=true и [[mcp.servers]])",
        Msg::McpServersHeader => "mcp-серверы:",
        Msg::McpServerDisabled => "- {name}: (отключён в конфиге)",
        Msg::McpProbeOk => "ок (инструментов: {n})",
        Msg::McpProbeFail => "ошибка: {err}",
        Msg::McpServerLine => "- {name}: {url} [{probe}]",
        Msg::McpRequiredFailed => "обязательный сервер '{name}' недоступен: {err}",
        Msg::McpRequiredErrorsHeader => "ошибки обязательных серверов:",
        Msg::McpRequiredMissing => "обязательный сервер '{name}' не настроен",
        Msg::McpRefreshHint => {
            "MCP-инструменты перезагрузятся на следующем ходе агента (перезапустите сессию или выполните /mcp refresh для статуса). Динамические MCP-инструменты регистрируются при сборке реестра инструментов."
        }
        Msg::McpApprovalDoc => {
            "MCP approval_mode:\n  once   - спросить при первом вызове за сессию, затем разрешить тот же инструмент\n  always - спрашивать перед каждым вызовом\n  never  - запускать без запроса (только чтение в реестре инструментов)"
        }
        Msg::McpApprovalInvalid => "approval_mode должен быть once, always или never ({doc})",
        Msg::McpUsageAdd => "использование: /mcp add NAME URL [approval]\n{doc}",
        Msg::McpAdded => {
            "mcp-сервер '{name}' добавлен ({url}); сохранено в ~/.haratsan/haratsan.toml"
        }
        Msg::McpAddedMemory => "mcp-сервер '{name}' добавлен в памяти; сохранить не удалось: {err}",
        Msg::McpUsageRemove => "использование: /mcp remove NAME",
        Msg::McpRemoved => "mcp-сервер '{name}' удалён; сохранено в ~/.haratsan/haratsan.toml",
        Msg::McpRemovedMemory => "'{name}' удалён в памяти; сохранить не удалось: {err}",
        Msg::McpNoServer => "нет mcp-сервера '{name}'",
        Msg::McpUnknownSub => "неизвестная подкоманда /mcp: {sub} (list|refresh|add|remove)",
        Msg::AgentPlanModeDenied => {
            "инструмент '{name}' недоступен в режиме плана: изучите код читающими инструментами, затем вызовите propose_plan"
        }
        Msg::AgentUserDenied => "отклонено пользователем",
        Msg::AgentToolError => "ошибка инструмента: {err}",
        Msg::AgentResultTruncated => "... обрезано",
        Msg::ToolNoMatches => "(нет совпадений)",
        Msg::ToolGrepMore => "{hits}\n... и ещё {n} совпадений",
        Msg::ToolModified => "изменён {rel} ({bytes} байт)",
        Msg::ToolDryRunWrite => "dry_run: записано бы {bytes} байт в {rel}",
        Msg::ToolDryRunMove => "dry_run: перемещение {from} -> {to}",
        Msg::ToolMoved => "перемещено {from} -> {to}",
        Msg::ToolDryRunDelete => "dry_run: удаление {rel}",
        Msg::ToolDeleted => "удалено {rel}",
        Msg::ToolDryRunMkdir => "dry_run: создание каталога {rel}",
        Msg::ToolCreatedDir => "создан каталог {rel}",
        Msg::ToolDryRunMoveDir => "dry_run: перемещение каталога {from} -> {to}",
        Msg::ToolMovedDir => "перемещён каталог {from} -> {to}",
        Msg::ToolDryRunRmdir => "dry_run: удаление каталога {rel}",
        Msg::ToolDeletedDir => "удалён каталог {rel}",
        Msg::ToolShellDryRun => "dry-run: {cmd}",
        Msg::ToolShellSummary => {
            "cmd: {cmd}\nstatus: {status}\nstdout:\n{stdout}\nstderr:\n{stderr}"
        }
        Msg::ToolDockerOk => "docker ок, версия={ver}",

        Msg::DoctorNone => "(нет)",
        Msg::DoctorAuto => "{model} (авто)",
        Msg::DoctorAvailable => "? (доступно {n})",
        Msg::DoctorLlmLine => "{url} [{id}] model={model} (в списке {n})",
        Msg::DoctorLlmErr => "{err} ({url})",
        Msg::CliAbout => "Консольный coding-агент с отдельным режимом тестов",

        Msg::DebugErrorClass => "класс_ошибки: {class}\n",
        Msg::DebugStackSymbols => "символы_из_стека:\n",
        Msg::DebugFramesNone => "фреймы: (не найдены)\n",
        Msg::DebugFramesHeader => "фреймы:\n",
        Msg::DebugFrameLine => "- {file}:{line} {symbol}\n",
        Msg::DebugAdviceBug => "совет: передайте полный traceback в debug_failure / агенту\n",
        Msg::DebugAdviceReproduce => {
            "совет: в TUI попросите агента воспроизвести по traceback / debug_failure\n"
        }

        Msg::ErrUnknownTestKind => "неизвестный вид теста: {kind}",
        Msg::ProposePlanRecorded => {
            "План записан ({n} символов). Ожидание одобрения: оверлей /propose_plan или /plan_mode approve.\n\n{plan}"
        }
        Msg::ErrProposePlanPlanMode => "propose_plan доступен только в режиме плана (/plan_mode)",
        Msg::AskpassTitle => " учётные данные ",
        Msg::AskpassHint => "  askpass: Enter - отправить Esc - отмена",

        Msg::VersionCurrent => "текущая: {version}",
        Msg::VersionLatest => "последняя: {version}",
        Msg::VersionUpToDate => "установлена актуальная версия",
        Msg::VersionUpdateAvailable => "доступно обновление: {latest} (у вас {current})",
        Msg::VersionCheckFailed => "не удалось проверить обновления: {err}",
        Msg::VersionUpdateHint => "запустите: haratsan update",
        Msg::VersionUpdated => "обновлено до {version} -> {path}",
        Msg::VersionRestartHint => "перезапустите Haratsan, чтобы использовать новый бинарник",
        Msg::VersionUpdateFailed => "обновление не удалось: {err}",
        Msg::SlashVersion => "текущая / последняя версия",
        Msg::SlashUpdate => "скачать и установить последний релиз",

        Msg::SlashTests => "конвейер тестов (scan->...->eval, починить упавшие)",
        Msg::SlashInit => "создать .haratsan skills/knowledge + подсказки по документам",
        Msg::SlashDoctor => "проверка окружения",
        Msg::SlashUi => "Playwright scaffold / UI-проверки",
        Msg::SlashModels => "список LLM models",
        Msg::SlashProviders => "список LLM providers",
        Msg::UsageUi => "usage: /ui init|doctor",
        Msg::SlashTools => "список инструментов агента",
        Msg::SlashWorkspace => "список / создать / удалить workspace",
        Msg::SlashStats => "статистика сессии",
        Msg::SlashGraph => "граф кода",
        Msg::SlashDuplicates => "поиск дубликатов",
        Msg::SlashPlanMode => "режим плана on/off/approve/reject",
        Msg::SlashPending => "очередь промптов пока агент занят",
        Msg::BadgeTests => "ТЕСТЫ",
        Msg::SessionWelcome => {
            "Добро пожаловать.\nКонвейеры: /tests  /security  /wiki\nДокументы: /show_file report.pdf · /convert notes.docx\nАнализ (карта + символы) подмешивается сам. /init - проект · /manual - справка"
        }
        Msg::TestsOverlayTitle => " конвейер тестов ",
        Msg::TestsOverlayFooter => {
            " ↑↓  Enter конвейер  r repro  g generate  t повтор  f repair  Q карантин  u снять  e eval  Esc "
        }
        Msg::TestsStageScan => "scan",
        Msg::TestsStagePlan => "plan",
        Msg::TestsStageGenerate => "generate",
        Msg::TestsStageRun => "run",
        Msg::TestsStageRepair => "repair",
        Msg::TestsStageEval => "eval",
        Msg::TestsStatusPending => "·",
        Msg::TestsStatusRunning => "...",
        Msg::TestsStatusOk => "✓",
        Msg::TestsStatusFail => "✗",
        Msg::TestsStatusSkip => "-",
        Msg::TestsNoPlan => "(плана ещё нет - scan/plan при открытии)",
        Msg::TestsPlanSummary => "план: {n} пункт(ов), kind={kind}",
        Msg::TestsFixFailedPrompt => {
            "Режим tests. Почини падающие тесты: run_tests, разбери ошибки, repair_test / write_test, повтори до зелёного. Кратко: что падало и что исправлено."
        }
        Msg::TestsGeneratePrompt => {
            "Режим tests. scan_project -> build_plan -> write_test для пробелов в покрытии. Не меняй продакшен-код. Перечисли пути тестов."
        }
        Msg::TestsRunPrompt => {
            "Режим tests. Запусти run_tests. При падениях - repair_test и повтор. Отчитайся о результате."
        }
        Msg::TestsPipelinePrompt => {
            "Режим tests. Полный конвейер: scan_project -> build_plan -> write_test -> run_tests -> repair_test при необходимости -> краткий eval покрытия. Без правок продакшена."
        }
        Msg::SecurityOverlayFooterList => {
            " ↑↓ выбор  Enter explain  p патч  v review  a применить  s sarif  f fail-on  Esc "
        }
        Msg::SecurityOverlayFooterExplain => {
            " p патч  v review  a применить  Esc назад  EscEsc закрыть "
        }
        Msg::SecurityOverlayFooterDiff => {
            " v review  a применить патч  Esc к списку  (сначала review; по умолчанию dry-run) "
        }
        Msg::SecurityFailOnLine => "CI fail-on: {level}  findings≥порога: {n}",
        Msg::SecurityWouldFailCi => "CI gate: FAIL (был бы код 2 при fail-on {level})",
        Msg::SecurityWouldPassCi => "CI gate: PASS при fail-on {level}",
        Msg::SecurityNoFindings => "(нет findings)",
        Msg::SecurityPatchDryRunHint => "dry-run diff (a - применить)",
        Msg::SecurityPatchApplied => "применён harden-патч для {id}",
        Msg::SecurityPatchDraftFailed => "черновик патча: {err}",
        Msg::WikiOverlayTitle => " wiki-конвейер ",
        Msg::WikiOverlayFooter => {
            " r обновить  a analyze  p план  d drift  u update  Enter /wiki  Esc "
        }
        Msg::WikiStageSync => "sync",
        Msg::WikiStageAnalyze => "analyze",
        Msg::WikiStagePlan => "plan",
        Msg::WikiStageRun => "run",
        Msg::WikiStageDone => "ok ({detail})",
        Msg::WikiStageMissing => "нет - /wiki sync <url|path>",
        Msg::DoctorCheckLlm => "llm",
        Msg::DoctorCheckToolchain => "toolchain",
        Msg::DoctorCheckUi => "ui",
        Msg::DoctorCheckAndroid => "android_opt_in",
        Msg::DoctorCheckDockerAllow => "allow_docker",
        Msg::DoctorCheckSecurityRules => "security_rules",
        Msg::DoctorCheckDocker => "docker",
        Msg::DoctorCheckPlaywrightCli => "playwright_cli",
        Msg::DoctorCheckPlaywrightConfig => "playwright.config",
        Msg::DoctorCheckDocuments => "документы",
        Msg::DocsToolchainOk => "pdftotext/soffice/tesseract/pandoc по конфигу",
        Msg::DocsToolchainMissing => {
            "нет document tools в PATH (pdftotext, soffice, tesseract или pandoc)"
        }
        Msg::ArgAutoApprove => "авто-одобрение",
        Msg::ArgAskYn => "спросить y/N",
        Msg::ArgDenyWrites => "запрет записи",
        Msg::ArgNoWrites => "без записи",
        Msg::ArgCurrent => "текущий",
        Msg::ArgEnable => "включить",
        Msg::ArgDisable => "выключить",
        Msg::ArgFlip => "переключить",
        Msg::ArgAcceptPlan => "принять план",
        Msg::ArgRejectPlan => "отклонить план",
        Msg::ArgAllKinds => "все виды",
        Msg::ArgQueue => "очередь",
        Msg::ArgClearQueue => "очистить очередь",
        Msg::ArgDeleteN => "удалить #n",
        Msg::ArgDownload => "скачать",
        Msg::ArgAnalyzeCache => "анализ кэша",
        Msg::ArgSyncAnalyze => "sync+analyze",
        Msg::ArgStatus => "статус",
        Msg::ArgUsage => "справка",
        Msg::ArgList => "список",
        Msg::ArgCreateName => "создать имя",
        Msg::ArgDeleteName => "удалить имя",
        Msg::ArgForceUndo => "force undo",
        Msg::PromptMapHeader => "# Карта проекта",
        Msg::PromptSymbolsHeader => "# Символы (выборка)",
        Msg::PromptGraphEnabled => {
            "- граф кода: включён (graph_callers / graph_callees / graph_path)"
        }
        Msg::PromptGraphDisabled => "- граф кода: выключен в конфиге",
        Msg::PromptSemanticReady => "- semantic_search: embeddings включены",
        Msg::PromptSemanticOptIn => "- semantic_search: opt-in ([analysis] embeddings = true)",
        Msg::PromptAnalysisNav => {
            "# Навигация по коду\n- Порядок: project_map / explore_project -> find_symbol / lexical_search -> outline_file / prepare_edit_context -> (graph_*) -> read_file. Не ищи код через shell.\n- Перед write/patch: вызови prepare_edit_context по цели.\n- Поиск: lexical_search (точный/partial) + semantic_search (hybrid при embeddings).\n- Связи: graph_callers / graph_callees / find_references как факты из графа.\n- Не тащи огромный tool output: truncate помечен явно."
        }
        Msg::SlashBtw => "вопрос по контексту (без записи в историю)",
        Msg::SlashFind => "поиск по загруженным сообщениям",
        Msg::UsageBtw => "usage: /btw <вопрос>",
        Msg::UsageBangShell => "usage: !<команда>",
        Msg::BangShellDryRun => "!shell пропущен (dry-run)",
        Msg::BangShellDenied => "!shell запрещён правами",
        Msg::BangShellRunning => "выполняется shell...",
        Msg::BangShellBusy => "shell уже выполняется",
        Msg::BtwWorking => "btw...",
        Msg::BtwFailed => "btw ошибка: {err}",
        Msg::BtwBusy => "btw уже выполняется",
        Msg::FindPrompt => "поиск",
        Msg::FindNoMatch => "нет совпадений",
        Msg::FindMatchCount => "{i}/{n}",
        Msg::FindHint => "Enter дальше  Shift+Enter назад  Esc закрыть",

        Msg::SlashMcp => "список или управление MCP-серверами",
        Msg::SlashBuild => "определить и собрать проект",
        Msg::SlashShell => "выполнить shell-команду",
        Msg::SlashFetch => "скачать URL или git fetch remote",
        Msg::SlashBrowse => "открыть и прочитать страницу",
        Msg::SlashWebSearch => "поиск в вебе",
        Msg::SlashStatus => "git status",
        Msg::SlashLog => "git log",
        Msg::SlashCommit => "создать git commit",
        Msg::SlashPush => "git push",
        Msg::SlashPull => "git pull",
        Msg::SlashStash => "git stash (push|pop|list)",
        Msg::SlashMerge => "git merge",
        Msg::SlashRebase => "git rebase",
        Msg::SlashSquash => "squash коммитов",
        Msg::SlashCherryPick => "cherry-pick коммита",
        Msg::SlashRevert => "revert коммита",
        Msg::SlashRestore => "восстановить файлы из git",
        Msg::SlashInitRepo => "git init",
        Msg::SlashBisect => "git bisect",
        Msg::SlashAmend => "amend последнего commit",
        Msg::SlashShow => "git show",
        Msg::SlashAdd => "git add",
        Msg::SlashInformation => "инфо о сессии и проекте",
        Msg::SlashVerbosity => "уровень логов (show|info|debug)",
        Msg::SlashReview => "review текущего diff",
        Msg::SlashAutoReview => "авто-review текущего diff",
        Msg::SlashCreatePatch => "создать patch из текущих изменений",
        Msg::SlashSkills => "список skills агента",
        Msg::SlashKnowledge => "список или запрос к базе знаний",
        Msg::SlashAgents => "встроенные и проектные агенты",
        Msg::SlashTasks => "список задач в .haratsan/tasks",
        Msg::SlashFork => "запуск explore-субагента",
        Msg::SlashDeveloper => "форс режима coding",
        Msg::SlashCommitter => "подсказка роли committer",
        Msg::SlashTest => "запуск тестов проекта",
        Msg::SlashUsage => "сводка аудита и число checkpoint",
        Msg::SlashSchedule => "справка и список расписания",
        Msg::SlashWorkflows => "список workflow из ~/.haratsan/workflows",
        Msg::SlashWorkflow => "список или запуск workflow",
        Msg::SlashModifyFile => "правка файла",
        Msg::SlashTab => "новая вкладка сессии (Ctrl+T)",
        Msg::SlashVoice => "состояние слуха; on/off включают и выключают микрофон",
        Msg::VoiceOn => "слух включён",
        Msg::VoiceOff => "слух выключен",
        Msg::VoiceDevices => "устройства голоса",
        Msg::VoiceDevicesTitle => " устройства голоса  Enter выбрать  Esc ",
        Msg::VoiceDeviceIn => "вход",
        Msg::VoiceDeviceOut => "выход",
        Msg::VoiceDeviceDefault => "по умолчанию",
        Msg::VoiceDeviceCurrent => "текущее",
        Msg::VoiceDeviceSelected => "голос {kind}: {name}",
        Msg::VoiceNeedTui => "слух работает в TUI",
        Msg::VoicePreparing => "голос: скачивается {item}",
        Msg::VoicePrepareStart => "голос: первый запуск, скачиваю libvosk и модели",
        Msg::VoiceDownloadLine => "{item}: {done} / {total} ({pct}%)",
        Msg::VoiceDownloadLineUnknown => "{item}: {done}",
        Msg::VoiceExtractLine => "{item}: распаковка",
        Msg::VoicePrepareFailed => "не удалось подготовить голос: {err}",
        Msg::VoicePrepareDone => "голос готов к запуску",
        Msg::VoiceRuntimeMissing => "не хватает STT или TTS",
        Msg::VoiceBadgeOn => "голос ВКЛ",
        Msg::VoiceBadgeOff => "голос ВЫКЛ",
        Msg::VoiceStatusTitle => "состояние голоса",
        Msg::VoiceStatusMode => "режим",
        Msg::VoiceStatusState => "фаза",
        Msg::VoiceStatusListen => "слышит",
        Msg::VoiceStatusMic => "микрофон",
        Msg::VoiceStatusOut => "динамики",
        Msg::VoiceStatusLib => "libvosk",
        Msg::VoiceStatusStt => "модель STT",
        Msg::VoiceStatusTts => "модель TTS",
        Msg::VoiceStatusError => "ошибка",
        Msg::VoiceStateListen => "голос: слушает",
        Msg::VoiceStateThink => "голос: думает",
        Msg::VoiceStateSpeak => "голос: говорит",
        Msg::VoiceHeard => "слышит",
        Msg::ArgDevices => "выбрать устройства ввода и вывода",
        Msg::ArgVoiceStatus => "показать, включён ли голос, слышит ли, устройства и модели",
        Msg::SlashRedo => "вернуть последние отменённые правки агента",
        Msg::RedoDone => "возвращено ходов: {turns}; записано {written}; удалено {removed}",
        Msg::RedoNothing => "нечего возвращать",
        Msg::DiffFiles => " файлы ",
        Msg::DiffReadonlyScope => "отклонение и применение доступны для turn и working",
        Msg::DiffRejected => "выбранные строки отклонены",
        Msg::DiffApplied => "оставлены выбранные строки",
        Msg::PaletteTitle => " палитра  slash + клавиши  Esc ",
        Msg::PermArgv => "argv: {argv}",
        Msg::PermCwd => "cwd: {cwd}",
        Msg::PermUnparseable => "shell не разобран - нужно подтверждение",
        Msg::PermAllowSession => "сессия",
        Msg::PermAllowProject => "проект",
        Msg::PermDenySession => "запрет сессии",
        Msg::PermDenyProject => "запрет проекта",
        Msg::CheckpointOverlayTitle => " checkpoints ",
        Msg::CheckpointOverlayFooter => " ↑↓ выбор  Enter восстановить  Esc ",
        Msg::CompactFooter => "сделано: {done}  осталось: {remaining}",
        Msg::ReviewWorking => "review...",
        Msg::ReviewFailed => "review не удался: {err}",
        Msg::WikiDriftHeader => "wiki drift",
        Msg::WikiUpdateWorking => "wiki update...",
        Msg::ToolFoldMore => "... ещё {n}",
    }
}
