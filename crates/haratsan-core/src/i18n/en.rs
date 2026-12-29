use super::Msg;

pub(crate) fn t(msg: Msg) -> &'static str {
    match msg {
        Msg::ErrorPrefix => "error: ",
        Msg::CancelHint => "\n^C - cancel after the current step...",
        Msg::NoGoals => "no goals",
        Msg::LlmUnavailable => "LLM server unreachable - start it, then /model",
        Msg::PlaywrightInit => "Playwright initialized in",
        Msg::ConfigLabel => "config",
        Msg::TestsLabel => "tests",

        Msg::TuiNeedsTty => {
            "haratsan requires an interactive terminal; use `haratsan -w PATH --plain`, or run in a TTY"
        }
        Msg::TitleCommands => " /commands↑↓TabEnter ",
        Msg::TitleSlashArgs => " /args↑↓TabEnter ",
        Msg::TitleOpenProject => " open project ",
        Msg::TitleFiles => " @files ",
        Msg::TitleWorktrees => " worktrees ",
        Msg::PopupNoMatches => "no matches",
        Msg::AttachHint => "attach file or symbol",
        Msg::SlashHelp => "commands and keybinds",
        Msg::SlashScan => "discover project language/tests",
        Msg::SlashPlan => "build test plan (unit|integration|ui|contract|all)",
        Msg::SlashRun => "run agent with prompt",
        Msg::SlashClear => "clear chat session",
        Msg::SlashAudit => "audit capability summary",
        Msg::SlashExit => "quit session",
        Msg::SlashGrep => "regex search in repo",
        Msg::SlashSymbol => "find symbol definition",
        Msg::SlashRefs => "find symbol references",
        Msg::SlashSearch => "hybrid lexical and semantic search",
        Msg::SlashIndex => "index status or rebuild",
        Msg::SlashMap => "project structure map",
        Msg::SlashListFiles => "list project files",
        Msg::SlashShowFile => "show source outline or PDF/office/image text",
        Msg::SlashConvert => "convert a document (txt|md|pdf)",
        Msg::SlashManual => "open manual overlay",
        Msg::SlashRecent => "recent projects picker",
        Msg::SlashSession => "list / switch / new chat session",
        Msg::SlashPrune => "delete stored sessions",
        Msg::SlashDiff => "git diff viewer",
        Msg::SlashBranch => "git branch checkout",
        Msg::SlashProposePlan => "preview plan before run",
        Msg::SlashSecurity => "security scan -> explain -> review patch",
        Msg::SecurityOverlayTitle => "security",
        Msg::PickerStatusProject => "project root detected - Ctrl+Enter / Ctrl+S to open",
        Msg::PickerStatusNav => {
            "↑↓ navigate  Enter open folder  -> worktrees  Ctrl+Enter select  Esc cancel"
        }
        Msg::PickerStatusRecents => {
            "recent projects (* )  Enter open  browse folders below for a new project  Esc quit"
        }
        Msg::PickerStatusWorktrees => {
            "worktrees - Enter open  type name then +/Ctrl+N create  Del remove  <- back  Esc"
        }
        Msg::PickerWorktreeCreated => "worktree created: {path}",
        Msg::PickerWorktreeCreateFailed => "worktree create failed: {err}",
        Msg::PickerWorktreeRemoved => "worktree removed: {path}",
        Msg::PickerWorktreeRemoveFailed => "worktree remove failed: {err}",
        Msg::PickerWorktreeNeedName => "type a branch name in the filter, then press + or Ctrl+N",
        Msg::PickerFilter => "filter",
        Msg::PickerProjectTag => "[project]",
        Msg::PickerWorktreeTag => "[worktree]",
        Msg::SessionFailedOpen => "failed to open project",
        Msg::SessionFixHint => "fix project / config, then Ctrl+O",
        Msg::SessionStatusDryRun => "dry-run  Enter send  @file  /help",
        Msg::SessionStatusAuto => "auto-approve  Enter send  @file  /help",
        Msg::SessionStatusBlocked => "write/shell need y/N confirm  Enter send  @file  /help",
        Msg::SessionCleared => "session cleared",
        Msg::SessionSwitched => "session ready",
        Msg::SessionRunning => "running... Esc to cancel",
        Msg::SessionEscHint => "Esc to cancel",
        Msg::SessionCancelReq => "cancel requested...",
        Msg::SessionHelp => {
            "\
Haratsan help

Keys
  Enter            send (while busy: steer current turn)
  Alt+Enter        queue prompt for after the run
  Shift+Enter / Ctrl+Enter / Ctrl+J   new line in prompt
  Esc Esc          cancel / close overlay
  Ctrl+C Ctrl+C    quit
  Ctrl+O           open project
  Ctrl+T           new session tab
  Ctrl+Tab         next tab
  Ctrl+Shift+Tab   previous tab
  Ctrl+R           search prompt history
  Ctrl+X Ctrl+E    external editor
  Ctrl+G           expand or collapse the last folded block
  ↑↓ / PgUp PgDn   scroll transcript
  y / Enter        allow tool
  n / Esc          deny tool

Prompt editing
  Ctrl+A / E       line start / end
  Ctrl+Home / End  buffer start / end
  Ctrl+W / U / K   kill word / line<- / line->
  Ctrl+Y           yank
  Ctrl+P           command palette
  Ctrl+N           prompt history
  Ctrl+<- / ->       word jump
  Ctrl+V           paste (bracketed paste / clipboard)
  Shift+Insert     paste
  mouse            select / copy / paste as in the terminal
  ↑↓ / PgUp / PgDn scroll chat messages

Attach
  @path            attach file or folder
  @path#L10-40     attach line range
  @Symbol          jump to symbol
  !command         run shell, output in transcript

Commands"
        }
        Msg::SessionUnknownCmd => "unknown command; /help",
        Msg::SessionUsageRun => "usage: /run <prompt>",
        Msg::SessionNoGoals => "no plan goals",
        Msg::SessionBadKind => "bad kind",
        Msg::SessionEmptyResponse => "(empty response)",
        Msg::SessionError => "error - see transcript",
        Msg::SessionThreadExit => "agent thread exited",
        Msg::SupportedWord => "supported",
        Msg::UnsupportedWord => "unsupported",
        Msg::PermTitle => " allow tool? ",
        Msg::PermPrompt => "permission required - y/n",
        Msg::ComposerPlaceholder => "Ask Haratsan...  (@file  /commands  !shell)",
        Msg::EmptyTranscript => "Start a prompt, or /help",
        Msg::EmptyWorktrees => "no git worktrees",
        Msg::DoctorTitle => "# doctor\n\n",
        Msg::DoctorOk => "ok",
        Msg::DoctorFail => "FAIL",

        Msg::BadgeThinking => "Thinking",
        Msg::BadgeWorking => "Working",
        Msg::BadgePerm => "perm",
        Msg::BadgePlan => "PLAN",
        Msg::StatusIdle => "idle",
        Msg::CtxGauge => "ctx {used}",
        Msg::PermWaitYn => "wait y/N",
        Msg::StatusHelpHint => " /help",
        Msg::StatusOpenEditor => "Ctrl+E - open $EDITOR",
        Msg::TuiDryRunBadge => "dry-run",
        Msg::TuiNoProject => "no project",
        Msg::WinTitleBusy => "Haratsan · busy · {model}",
        Msg::WinTitleIdle => "Haratsan · idle",
        Msg::WinTitlePicker => "Haratsan · open project",
        Msg::PermAllow => "allow",
        Msg::PermDeny => "deny",
        Msg::ComposerRevSearch => "bck-i-search: ",

        Msg::SessionOpenFailed => "session open failed: {err}",
        Msg::AuditFailed => "audit failed: {err}",
        Msg::ScanFailed => "scan failed: {err}",
        Msg::ScanSummary => "language={lang} package={pkg} cmd={cmd}",
        Msg::PlanFailed => "plan failed: {err}",
        Msg::GitCheckoutOk => "checked out {branch}",
        Msg::GitCheckoutFailed => "checkout failed: {err}",
        Msg::GitCheckoutError => "checkout error: {err}",
        Msg::ProposePlanApproved => "/propose_plan (approved)",
        Msg::ProposePlanTitle => "plan ({kind})",
        Msg::ProposePlanPrompt => "Execute this test plan:\n{body}\nReply with progress.",
        Msg::UsageGrep => "usage: /grep <pattern>",
        Msg::UsageSymbol => "usage: /symbol <name>",
        Msg::UsageRefs => "usage: /refs <name>",
        Msg::UsageSearch => "usage: /search <natural query>",
        Msg::UsageShowFile => "usage: /show_file <path>",
        Msg::UsageModifyFile => {
            "usage: /modify_file <path>  (set old/new or line range via tool args)"
        }
        Msg::UsageConvert => "usage: /convert <path> [txt|md|pdf]",
        Msg::UsageMoveFile => "usage: /move_file <from> <to>",
        Msg::UsageDeleteFile => "usage: /delete_file <path>",
        Msg::UsageCreateDirectory => "usage: /create_directory <path>",
        Msg::UsageMoveDirectory => "usage: /move_directory <from> <to>",
        Msg::UsageDeleteDirectory => "usage: /delete_directory <path>",
        Msg::SlashMoveFile => "move or rename a file",
        Msg::SlashDeleteFile => "delete a file",
        Msg::SlashCreateDirectory => "create a directory",
        Msg::SlashMoveDirectory => "move a directory",
        Msg::SlashDeleteDirectory => "delete an empty directory",
        Msg::GrepFailed => "grep failed: {err}",
        Msg::ToolMissing => "{name} tool missing",
        Msg::ToolFailed => "{name} failed: {err}",
        Msg::IndexRebuilt => "index rebuilt: {n} symbols",
        Msg::IndexRebuildFailed => "index rebuild failed: {err}",
        Msg::SessionCmdError => "/session: {err}",
        Msg::PruneUsage => "usage: /prune <id|-w|-o <days>|all>",
        Msg::PruneDone => "pruned {n} session(s)",
        Msg::PruneError => "/prune: {err}",
        Msg::SessionSwitchFailed => "session switch failed: {err}",
        Msg::SessionOutcomeOk => "ok",
        Msg::SessionOutcomeCancelled => "cancelled",
        Msg::SessionOutcomeLine => "turns={turns} tools={tools}{status}",
        Msg::EditorFailed => "editor: {err}",

        Msg::ManualContent => {
            "\
# Haratsan manual

## Navigation
- Enter - send prompt
- @path / @Symbol - attach
- !command - shell, output in transcript
- /btw - side question, not saved to history
- /find - search loaded messages
- /commands - slash palette
- Esc Esc - cancel / close overlay
- Ctrl+C Ctrl+C - quit
- Ctrl+R - reverse history search
- Ctrl+X Ctrl+E - external editor

## First-class pipelines
/tests - scan -> plan -> generate -> run -> repair -> eval (fix failed with f)
/security - findings -> Enter explain -> p draft patch -> a apply
/wiki - sync/analyze/plan/run status overlay

## Slash
/scan /plan /tests /run /grep /symbol /refs /search /index /map /list_files
/show_file /convert /wiki /security /model /init
/manual /diff /branch /recent /session /prune /propose_plan /audit /clear /exit
/undo /redo

## Analysis (auto-context + tools)
project_map + symbol summary inject into the agent prompt when index=true.
Tools: find_symbol, graph_callers/callees, semantic_search (embeddings opt-in).

## Documents (PDF / office / OCR)
/show_file path.pdf|docx|png - extract text (pdftotext / soffice / tesseract)
/convert path - to txt|md|pdf under ~/.haratsan/projects/.../docs/converted/
Agent tools: show_file, convert_document. Run /init then ask to summarize a PDF.

## Wiki
/wiki status|sync|analyze|run - UI scenarios from docs/wiki

## Approvals
y/N for write/shell; plan approve/reject via /propose_plan
"
        }
        Msg::ManualTocTitle => " TOC ",
        Msg::ManualTitleSearching => " /manual  Alt+S search: {q}_ ",
        Msg::ManualTitleIdle => " /manual  Alt+S searchEsc close ",
        Msg::ManualSearchNoMatches => "(no matches)",
        Msg::PlanOverlayFooter => " a approver rejecte editEsc cancel ",
        Msg::PlanOverlayTitle => " propose_plan ",
        Msg::DiffUnavailable => "(git diff unavailable)",
        Msg::DiffClean => "(clean working tree)",
        Msg::DiffTitle => "diff",
        Msg::DiffOverlayChrome => {
            " {title}  1turn 2working 3branch 4committed  u/v  space  r reject  a apply  Esc "
        }
        Msg::BranchNone => "(no git branches)",
        Msg::BranchItemTag => "branch",
        Msg::BranchOverlayTitle => " branch switcherEnter checkoutEsc ",
        Msg::SessionsNone => "(no sessions)",
        Msg::SessionsNewHint => "n = new",
        Msg::SessionTitleEmpty => "(empty)",
        Msg::SessionsOverlayTitle => " sessionsEnter openn newEsc close ",
        Msg::RecentHasHaratsan => "has .haratsan",
        Msg::RecentProject => "project",
        Msg::RecentOverlayTitle => " recent projectsEnter openEsc close ",

        Msg::PickerOkStatus => "ok: {path} ({word})",
        Msg::PickerWarnStatus => "warn: {err}",
        Msg::ReplBanner => "haratsan --plain - agent REPL. /help for commands, Ctrl+C to quit.",
        Msg::ReplPrompt => "haratsan> ",
        Msg::ReplSlashHelp => {
            "\
Commands:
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
        Msg::AuditEmpty => "audit: empty",
        Msg::AuditHeader => "audit: {n} actions",

        Msg::PlainNeedsPath => "`--plain` requires -w PATH",
        Msg::SecurityDryRunHint => "dry-run (not applied)",
        Msg::FindingNotFound => "finding not found: {id}",
        Msg::ReplTurnsLine => "- turns={turns} tools={tools} tokens≈{tokens} {status}",
        Msg::ErrPathEscapes => "path escapes project root: {path}",
        Msg::ErrPathForbidden => "path forbidden: {detail}",
        Msg::ErrPathNeedsUpdate => "refusing to overwrite an existing file",
        Msg::ErrManifestWrite => "refusing to write manifest {name}",
        Msg::ErrGateNoAssertion => "gate: no assertion (assert/expect/REQUIRE)",
        Msg::ErrGateWeakTest => "gate: weak test (only snapshot/sleep without behavior checks)",
        Msg::ErrGateForbiddenNetwork => "gate: forbidden network/Docker for an external service",
        Msg::ErrGateUnitNetwork => "gate: unit test pulls in network/DB - use integration",
        Msg::DoctorNoAdapter => "no adapter",
        Msg::DoctorNotRequired => "not required",
        Msg::DoctorGradlewFound => {
            "gradlew found; connectedAndroidTest will need a device/emulator"
        }
        Msg::DoctorGradlewMissing => "gradlew not found",
        Msg::DoctorUiState => "framework={framework} ready={ready}",
        Msg::DoctorSecurityRules => "{n} rules, enabled={enabled}, deep={deep}",
        Msg::SecScanSummary => "security scan: {n} findings ({pack} {version})",
        Msg::SecScanFailed => "security scan failed: {err}",
        Msg::SecNoteLine => "note: {note}",
        Msg::PermPromptCli => "Allow {tool}? {preview} [y/N] ",
        Msg::IoRead => "reading {path}",
        Msg::IoWrite => "writing {path}",
        Msg::IoCreate => "creating {path}",
        Msg::IoParse => "parsing {path}",
        Msg::AgentDeadline => "agent exceeded deadline {secs}s",
        Msg::UnknownTool => "unknown tool: {name}",
        Msg::AgentStepModel => "turn {turn}: calling model",
        Msg::AgentStepDone => "done",
        Msg::AgentStepTool => "tool {name}",
        Msg::WarnFlutterIntegration => {
            "integration_test package is missing; Flutter integration goals are skipped"
        }
        Msg::WarnUiSkipped => "skipping UI goal '{symbol}': UI runner is not ready",
        Msg::WarnPlaywrightMissing => "Playwright is not installed; run `/ui init` before UI tests",
        Msg::NoteDockerAllowed => {
            "allow_docker=true: the docker_info tool is available to the agent; external services are still not started automatically"
        }
        Msg::NoteApiSurface => {
            "API surface detected (OpenAPI/proto/router) - contract kind is available"
        }
        Msg::NoteCppKinds => "C++: contract/UI kinds unsupported; unit+integration via gtest",
        Msg::NoteBlankWorkspace => {
            "blank workspace: no language manifest - wiki/docs -> Playwright UI only"
        }
        Msg::NoteBlankNeedUiInit => {
            "Playwright not scaffolded yet - run `/ui init` or `wiki run --write`"
        }
        Msg::NoteAndroidOptIn => {
            "Android project: instrumented tests require run.android_opt_in = true in ~/.haratsan/haratsan.toml"
        }
        Msg::NoteVenv => ".venv found",
        Msg::NoteLaravel => "Laravel detected",

        Msg::ErrContextTooLarge => "context for '{symbol}' exceeds max_context_chars ({max})",
        Msg::ErrParseDraftFromLlm => "could not parse test file from model response",
        Msg::ErrEmptyValidateCommand => "empty validation command",
        Msg::ErrUiBaseUnavailable => {
            "UI base_url {base} unavailable and no package.json start script (dev/start) found"
        }
        Msg::ErrUiBaseMissing => {
            "playwright.config has no baseURL; set use.baseURL to the app URL (e.g. http://127.0.0.1:3000)"
        }
        Msg::ErrUiStartEarly => "UI start command exited early with {status}: {start}",
        Msg::ErrWaitUrlTimeout => "timeout waiting for {url}",
        Msg::ErrValidateTimeout => "validation exceeded timeout {secs}s",
        Msg::ErrNoRepairState => "no saved repair state in {path}",
        Msg::ErrNoAdapterForLang => "no adapter for {lang}",
        Msg::ErrProjectManifestNotFound => "project manifest not found under {path}",
        Msg::ErrProjectManifestAmbiguous => {
            "several projects under {path}: {candidates} - pass an explicit path"
        }
        Msg::ErrPatchFragmentNotFound => "old fragment not found in {path}",
        Msg::ErrToolArgRequired => "argument '{key}' required (string)",
        Msg::ErrPlanSymbolNotFound => "symbol '{symbol}' not found in plan",
        Msg::ErrNoPlanItemForSymbol => "no plan item for {symbol}",
        Msg::ErrNoLastRepairJson => {
            "no last_repair.json under ~/.haratsan/projects - run run_tests with a failure first"
        }
        Msg::ErrEmptyAdapterArgv => "empty adapter argv",
        Msg::ErrDockerDisabled => "docker disabled: run.allow_docker=false",
        Msg::ErrDockerUnavailable => "docker unavailable: {detail}",
        Msg::ErrLlmAccessDenied => "llm HTTP {status}: access denied: {detail}",
        Msg::ErrLlmHttp => "llm HTTP {status}: {detail}",
        Msg::ErrLlmHttpStatus => "llm HTTP {status}",
        Msg::ErrLlmEmptyResponse => "empty llm response",
        Msg::ErrLlmStreamIdle => "llm stream idle for {secs}s",
        Msg::ErrLlmStreamTruncated => "llm stream ended unexpectedly",
        Msg::LlmReconnecting => "reconnecting to llm (attempt {n})...",
        Msg::LlmReconnected => "llm connection restored",
        Msg::ErrEmbeddingsDisabled => "embeddings disabled (set [analysis] embeddings = true)",
        Msg::ErrEmbeddingsModelRequired => "need embeddings_model or select a chat model",
        Msg::ErrSemanticSearchNeedsEmbeddings => {
            "semantic_search: enable [analysis] embeddings = true and build the index"
        }
        Msg::ErrFileNotFound => "file not found: {path}",
        Msg::OutlineNoSymbols => "(no symbols)",
        Msg::SessionIdEmpty => "empty session id",
        Msg::SessionIdNoMatch => "no session matching '{prefix}'",
        Msg::SessionIdAmbiguous => "ambiguous session id '{prefix}' ({n} matches)",
        Msg::ErrNoModels => "no models at endpoint (GET /models returned empty)",
        Msg::ErrModelNeedsSelection => {
            "model not set: {count} models available - pick with /model or --model"
        }
        Msg::SlashModel => "select LLM model (from /models)",
        Msg::SlashMode => "switch agent mode (coding|tests)",
        Msg::SlashPermissions => "show or set write approvals (auto|prompt|readonly|dry-run|show)",
        Msg::SlashCompact => "compress chat history now",
        Msg::SlashUndo => "undo last agent file changes",
        Msg::SlashRewind => "list or restore a checkpoint turn",
        Msg::ModeCurrent => "mode: {mode}",
        Msg::ModeSwitched => "mode switched to {mode}",
        Msg::UsageMode => "usage: /mode [coding|tests]",
        Msg::UsagePermissions => "usage: /permissions [auto|prompt|readonly]",
        Msg::UsageRewind => "usage: /rewind [turn-id]",
        Msg::PermissionsCurrent => "permissions: {mode}",
        Msg::PermissionsSwitched => "permissions set to {mode}",
        Msg::CompactDone => "history compacted",
        Msg::CompactSkipped => "history too short to compact",
        Msg::UndoDone => "undid turn(s): {turns}; restored {written}; removed {removed}",
        Msg::UndoNothing => "nothing to undo",
        Msg::RewindListEmpty => "no checkpoint turns",
        Msg::RewindListHeader => "checkpoint turns (oldest first):",
        Msg::SlashWiki => "wiki sync/analyze/run from URL or path",
        Msg::ModelOverlayTitle => " models  Enter select  r refresh  Esc ",
        Msg::ModelOverlayEmpty => "(no models)",
        Msg::ModelSelected => "model: {model}",
        Msg::ModelSelectHint => "model not set - /model to choose (or --model)",
        Msg::ModelNotSetBadge => "model?",
        Msg::ModelBusyReject => "cannot switch model while a job is running",
        Msg::WikiHelpUsage => {
            "/wiki sync <url|path> | /wiki analyze | /wiki run <url|path> | /wiki status | /wiki drift | /wiki update"
        }
        Msg::WikiStatusLine => {
            "wiki status: kind={kind} pages={pages} scenarios={scenarios} url={url} path={path}"
        }
        Msg::WikiNoCache => "wiki: no cache - /wiki sync <url|path>",
        Msg::WikiStatusError => "wiki status error: {err}",
        Msg::WikiNeedsArg => "/wiki {sub} needs <url|path>",
        Msg::WikiAlreadyRunning => "wiki: already running",
        Msg::WikiWorking => "wiki {sub}...",
        Msg::WikiOpOk => "wiki {sub} ok: kind={kind} pages={pages}{extra}",
        Msg::WikiOpFailed => "wiki {sub} failed: {err}",
        Msg::WikiAnalyzeWorking => "wiki analyze...",
        Msg::WikiAnalyzeOkTui => {
            "wiki analyze ok: versions={versions} scenarios={scenarios} hubs={hubs} edges={edges}"
        }
        Msg::WikiAnalyzeFailed => "wiki analyze failed: {err}",
        Msg::WikiUnknownSub => "/wiki {sub}: use sync|analyze|run|status|drift|update",
        Msg::WikiExtraPlanItems => "; plan_items={n}",
        Msg::WikiExtraAnalyzeError => "; analyze error: {err}",
        Msg::WikiExtraScenarios => "; scenarios={n}",
        Msg::NoteWikiHeuristicAnalyze => "wiki analyze: no LLM - heuristic scenarios only",
        Msg::WarnWikiLlmPartial => "wiki LLM analyze partial: {err}",
        Msg::ErrWikiCacheEmpty => "wiki cache empty - run /wiki sync first",
        Msg::ErrWikiNeedUrlOrPath => {
            "provide a wiki url or local path (nothing stored in ~/.haratsan/projects/.../wiki/source.json yet)"
        }
        Msg::ErrWikiHtmlNoHost => "url has no host",
        Msg::ErrWikiHtmlZeroPages => "HTML crawl downloaded 0 pages from {url}",
        Msg::ErrWikiMwZeroPages => "MediaWiki returned no pages from {api}",
        Msg::ErrWikiMwAllpagesHttp => "allpages HTTP {status}",
        Msg::ErrWikiMwExtractsHttp => "extracts HTTP {status}",
        Msg::ErrWikiMdNotDir => "markdown path is not a directory: {path}",
        Msg::ErrWikiMdZeroPages => "no markdown pages found under {path}",
        Msg::ErrWikiLlmNoJson => "no JSON array in llm response",
        Msg::WikiScenarioReason => "wiki scenario: {title}",
        Msg::WikiPreconditionsHeader => "Preconditions:",
        Msg::WikiScenarioLabel => "Wiki scenario: {title}",
        Msg::WikiCoverageLabel => "Coverage: {coverage}",
        Msg::WikiSourcesLabel => "Sources: {sources}",
        Msg::ToolWikiSync => {
            "Download wiki into ~/.haratsan/projects (MediaWiki/HTML via url, or local markdown path)"
        }
        Msg::ToolWikiSearch => "Search cached wiki pages by substring (title/body)",
        Msg::ToolWikiScenarioList => {
            "List UI scenarios from ~/.haratsan/projects/.../wiki/scenarios.json (after wiki_sync + analyze)"
        }
        Msg::ToolShowFile => {
            "Show a file: source outline for code, or extracted/OCR text for PDF/office/images (cached under ~/.haratsan/projects)"
        }
        Msg::ToolConvertDocument => {
            "Convert a document to txt, md, or pdf (LibreOffice/pandoc); writes under ~/.haratsan/projects/.../docs/converted by default"
        }
        Msg::ToolProjectMap => {
            "Compact repository map: languages, packages, entrypoints, test roots, tree"
        }
        Msg::ToolOutlineFile => "Symbol outline for a file without full bodies",
        Msg::ToolFindSymbol => "Find a symbol by name/qualname (exact/prefix/fuzzy) in the index",
        Msg::ToolFindDefinition => "Locate a symbol definition (+ preview)",
        Msg::ToolFindReferences => "Symbol usages (graph callers + text fallback)",
        Msg::ToolGraphLookup => "Code-graph node by name/qualname",
        Msg::ToolGraphCallers => "Who calls the symbol (depth 1-2)",
        Msg::ToolGraphCallees => "What the symbol calls (depth 1-2)",
        Msg::ToolGraphPath => "Shortest path A -> B in the code graph",
        Msg::ToolGraphNeighbors => "Local graph context around a symbol (callers+callees)",
        Msg::ToolSemanticSearch => {
            "Semantic search over embeddings (opt-in [analysis] embeddings=true)"
        }
        Msg::ToolExpandContext => "Context around a hit: enclosing symbol, imports, nearby lines",
        Msg::ToolIndexStatus => {
            "Unified index status: Merkle freshness, chunks, lexical, vectors, graph"
        }
        Msg::ToolLexicalSearch => "Exact/partial search over the sparse n-gram AST-chunk index",
        Msg::ToolPrepareEditContext => {
            "Pre-edit context pack: outline + refs/graph + tests (budgeted)"
        }
        Msg::ToolExploreProject => {
            "Read-only explore: task map (files/symbols/notes) for the parent session"
        }
        Msg::ToolChangedSymbols => "Symbols touched by git diff (vs base, default HEAD)",
        Msg::ToolScanProject => "Project profile: language, test commands, capabilities",
        Msg::ToolBuildPlan => "Build a coverage plan; saves plan.json under ~/.haratsan/projects",
        Msg::ToolWriteTest => {
            "Generate a test for a symbol from the current/saved plan and write it (or dry-run)"
        }
        Msg::ToolRunTests => "Run a test by path via validate_draft",
        Msg::ToolRepairTest => "One repair step: fix a failing test via LLM from run error",
        Msg::ToolDebugFailure => {
            "Parse traceback/run log: error class, frames, advice (debug --reproduce-only)"
        }
        Msg::ToolRunArgv => "Run a whitelisted adapter argv to check a test (filter_name / path)",
        Msg::ToolDockerInfo => "Check Docker availability (only if run.allow_docker=true)",
        Msg::ToolSecurityScan => {
            "Defensive security scan: secrets, RCE sinks, config risks (read-only)"
        }
        Msg::ToolSecurityExplain => {
            "Explain a security finding by id (defensive remediation advice only)"
        }
        Msg::ToolSecurityPatch => {
            "Draft or apply a defensive harden patch for a finding (write; confirm required)"
        }
        Msg::ToolProposePlan => {
            "Plan mode: submit an implementation plan (Markdown). Writes stay blocked until the user approves."
        }
        Msg::ToolReadFile => "Read a project file by relative path",
        Msg::ToolListDir => "List files and directories",
        Msg::ToolGlob => "Find files by pattern (substring/suffix, e.g. *.rs or test_)",
        Msg::ToolGrep => {
            "Regex search over sources: path:line:col + snippet; filters glob/path_prefix/lang"
        }
        Msg::ToolWriteFile => {
            "Write a file (tests mode: test paths only; coding mode: any path under project root)"
        }
        Msg::ToolModifyFile => {
            "Modify a file: replace a line range (start_line/end_line + content/new) or a single old->new fragment"
        }
        Msg::ToolApplyPatch => "Apply a simple unified-like patch: replace old with new in a file",
        Msg::ToolMoveFile => "Move or rename a file within the project root",
        Msg::ToolDeleteFile => "Delete a file (not a directory) within the project root",
        Msg::ToolCreateDirectory => "Create a directory; fails if the path already exists",
        Msg::ToolMoveDirectory => "Move a directory to a path that does not exist yet",
        Msg::ToolDeleteDirectory => "Delete an empty directory within the project root",
        Msg::ToolGitStatus => "git status --branch --short",
        Msg::ToolGitDiff => "git diff; optional base ref (like --base)",
        Msg::PromptToolsHeader => "# Tools",
        Msg::PromptIndexHeader => "# Index",
        Msg::PromptIndexBody => {
            "- freshness: {freshness}\n- merkle: {merkle}\n- chunks: {chunks} postings: {postings} vectors: {vectors} summaries: {summaries}"
        }
        Msg::PromptModuleSummariesHeader => "# Module summaries",
        Msg::SessionIndexStatus => "{id}{mode} · idx:{freshness} c:{chunks}",
        Msg::IndexFresh => "fresh",
        Msg::IndexStale => "stale",
        Msg::IndexBuilding => "building",
        Msg::IndexEmpty => "empty",
        Msg::RetrievalTargets => "# Targets",
        Msg::RetrievalOutlines => "# Outlines",
        Msg::RetrievalGraphNeighborhood => "# Graph neighborhood",
        Msg::RetrievalRelatedTests => "# Related test roots",
        Msg::RetrievalChunkSnippets => "# Chunk snippets",
        Msg::RetrievalImpactPreview => "# Impact preview",
        Msg::RetrievalNoCallers => "{name}: no known callers in graph",
        Msg::RetrievalEditImpacts => "edit {name} impacts: {names}",
        Msg::RetrievalTruncated => "\n\n[truncated: edit context exceeded budget]",
        Msg::ToolShell => "Run a shell command in the workspace (streamed to audit; capped output)",
        Msg::ToolFindDupes => "Find duplicate file contents (by hash) under the project",
        Msg::ToolFillInMiddle => {
            "Fill-in-the-middle: complete between prefix and suffix using the LLM"
        }
        Msg::ToolLoadSkill => "Load a skill's SKILL.md instructions by name",
        Msg::ToolKnowledge => "List/search/read knowledge bundles under .haratsan/knowledge",
        Msg::ToolUpdateMemory => "Replace persistent MEMORY.md under .haratsan/",
        Msg::ToolSubagent => "Run a named custom/builtin subagent task (explore|tests|docs|list)",
        Msg::ToolContinueSubagent => {
            "Continue a finished subagent task by id with a follow-up message"
        }
        Msg::ToolWriteDocument => "Write a markdown/text document under the project (docs helper)",
        Msg::ToolListSkills => "List discovered skills from project and global skill directories",
        Msg::ToolCreatePatch => {
            "Create a unified diff patch of the working tree (optionally only tests/)"
        }
        Msg::ToolReviewDiff => "LLM review of git diff: summary + risks + suggestions",
        Msg::ToolGitAdd => "git add paths (never commits)",
        Msg::ToolGitCommit => {
            "git commit -m (requires explicit message; never auto-commits elsewhere)"
        }
        Msg::ToolGitPush => "git push",
        Msg::ToolGitPull => "git pull",
        Msg::ToolGitFetch => "git fetch",
        Msg::ToolGitStash => "git stash push|pop|list",
        Msg::ToolGitCheckout => "git checkout / switch (-b to create)",
        Msg::ToolGitMerge => "git merge branch into HEAD (--ff-only unless merge_commit)",
        Msg::ToolGitRebase => "git rebase onto target (default: origin/main or main/master)",
        Msg::ToolGitSquash => {
            "Squash branch commits since merge-base with main/master (refuses on main/master)"
        }
        Msg::ToolGitCherryPick => "git cherry-pick <commit>",
        Msg::ToolGitRevert => "git revert --no-edit <commit>",
        Msg::ToolGitRestore => "git restore path (or --staged)",
        Msg::ToolGitInit => "git init in workspace root",
        Msg::ToolGitBisect => "git bisect start|good|bad|reset|run (optional rev or cmd)",
        Msg::ToolGitAbort => "Abort in-progress rebase|merge|cherry-pick|revert (git <op> --abort)",
        Msg::ToolBuild => "Auto-detect and run the project build command (cargo/npm/go/...)",
        Msg::ToolFetchUrl => "Fetch a URL as readable text",
        Msg::ToolBrowse => "Open a web page by url; returns title + text excerpt + numbered links",
        Msg::ToolWebSearch => "Search the web via DuckDuckGo HTML; returns numbered results",
        Msg::ToolSshExec => {
            "Run a remote command via ssh (host from config or args); uses SSH_ASKPASS if set"
        }
        Msg::ToolSshConnect => {
            "Verify SSH connectivity and record host in ~/.haratsan/projects/.../ssh/sessions.json"
        }
        Msg::ToolSshDisconnect => "Remove a host from ~/.haratsan/projects/.../ssh/sessions.json",
        Msg::ToolScp => {
            "Copy files via scp (direction: upload=local->remote or download=remote->local)"
        }
        Msg::ToolSftpPut => "Upload a local file via sftp batch put",
        Msg::ToolSftpGet => "Download a remote file via sftp batch get",
        Msg::ErrDocsMissingBin => {
            "document tool needs `{bin}` on PATH (or set [documents] path in haratsan.toml)"
        }
        Msg::ErrDocsBinFailed => "document tool `{bin}` failed: {err}",
        Msg::ErrDocsNotFound => "document not found: {path}",
        Msg::ErrDocsExtract => "failed to extract text from {path}: {err}",
        Msg::ErrDocsOcr => "OCR failed for {path}: {err}",
        Msg::ErrDocsConvert => "convert failed for {path}: {err}",
        Msg::ErrDocsUnsupportedConvert => "cannot convert {kind} to {to}",
        Msg::DocsShowOk => {
            "show {path} kind={kind} source={source} engine={engine} cache_hit={hit} chars={chars}"
        }
        Msg::DocsConvertOk => "converted {path} -> {out} via {engine}",

        Msg::PlanModeOn => "plan mode ON (writes blocked until propose_plan approved)",
        Msg::PlanModeOff => "plan mode OFF",
        Msg::PlanApproved => "plan approved; plan mode off",
        Msg::PlanRejected => "plan rejected",
        Msg::PlanModeToggle => "plan mode {state}",
        Msg::PlanModeUnknownArg => "unknown plan_mode arg: {arg} (on|off|approve|reject)",
        Msg::StateOn => "ON",
        Msg::StateOff => "OFF",
        Msg::PendingEmpty => "(pending empty)",
        Msg::PendingHeader => "pending:",
        Msg::PendingItemLine => "  {i}. {text}\n",
        Msg::PendingDeleted => "deleted pending #{n}",
        Msg::PendingNotFound => "no pending #{n}",
        Msg::PendingCleared => "pending cleared",
        Msg::PendingQueued => "queued as pending #{n}",
        Msg::PendingSteered => "steered into the current agent turn",
        Msg::SessionBusyNoSwitch => {
            "agent is running - open a new tab (Ctrl+T) instead of switching"
        }
        Msg::PendingRunningNext => "pending: running next ({n} left)",
        Msg::UsagePending => "usage: /pending [list|delete N|clear] (got {sub})",
        Msg::UsagePendingDelete => "usage: /pending delete <n>",
        Msg::BuildDetected => "detected {bin} {argv}\n{out}",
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
        Msg::GitDiffUnavailable => "(git_diff tool unavailable)",
        Msg::CheckpointLine => "  #{id}  {prompt}  ({n} files)\n",
        Msg::UsageRewindTurn => "usage: /rewind <turn-id> [force]",
        Msg::RewindDone => {
            "rewound to #{id}; {turns} turn(s); {written} written, {removed} removed"
        }
        Msg::NoSkills => "(no skills)",
        Msg::ParenNone => "(none)",
        Msg::AgentsSlashList => {
            "builtin: explore, tests, docs\ncustom: {custom}\nuse tool run_agent"
        }
        Msg::NoTasks => "(no tasks)",
        Msg::UsageFork => "usage: /fork <prompt>",
        Msg::UsageGraph => "usage: /graph <symbol>",
        Msg::InfillHint => "use tool infill with prefix/suffix (or ask the agent)",
        Msg::ModeDeveloper => "mode=coding (developer)",
        Msg::CommitterRole => {
            "committer role: prefer git_status/diff/commit tools; never force-push main"
        }
        Msg::StatsReport => {
            "# statistics\nmode={mode}\nplan_mode={plan}\npending={pending}\ncheckpoint_turns={turns}\n{audit}"
        }
        Msg::UsageSlashAudit => "session audit: {audit}\ncheckpoints: {n}",
        Msg::ScheduleHelpDrop => "schedule: drop YAML under ~/.haratsan/schedules/",
        Msg::ScheduleHelpExample => "example: cron: \"0 9 * * *\"  workflow: daily.toml",
        Msg::ScheduleDirLabel => "dir: {path}",
        Msg::ScheduleListEntry => "- {name}",
        Msg::NoWorkflowsIn => "(no workflows in {dir})",
        Msg::WorkflowsInDir => "workflows in {dir}:\n{list}",
        Msg::WorkflowRunResult => "workflow {name} ok={ok} fail={fail}\n{log}",
        Msg::UsageWorkflowRun => "usage: /workflow run <name|path> [--dry-run]",
        Msg::UsageWorkflow => "usage: /workflow [list|run name] (got {sub})",
        Msg::AgentInfo => {
            "haratsan coding agent\nroot={root}\nlanguage={lang}\nmode={mode}\ncheckpoints={n}"
        }
        Msg::VerbosityNote => "verbosity={level} (set RUST_LOG / --debug for tracing)",
        Msg::InitHaratsanDone => {
            "initialized .haratsan/{{skills,knowledge,agents,tasks}} and AGENTS.md under {root}\nDocuments: /show_file (PDF/office/OCR), /convert -> ~/.haratsan/projects/.../docs/converted/\nPipelines: /tests  /security  /wiki"
        }
        Msg::NoWorkspaces => "(no workspaces)",
        Msg::WorkspaceCreatedPath => "created workspace {path}",
        Msg::WorkspaceDeletedName => "deleted workspace {name}",
        Msg::WorkspaceMissing => "no workspace {name}",
        Msg::UsageWorkspace => "usage: /workspace [list|create name|delete name]",
        Msg::UsageWorkspaceDelete => "usage: /workspace delete <name>",
        Msg::ErrInvalidWorkspaceName => "invalid workspace name",

        Msg::ProvidersNone => "(no providers in config)",
        Msg::ProvidersLine => "{id}\tkind={kind}\tbase_url={url}{mark}",

        Msg::SysSectionOs => "OS",
        Msg::SysSectionCpu => "CPU",
        Msg::SysSectionPower => "Power",
        Msg::SysSectionGpu => "GPU",
        Msg::SysSectionBuild => "Build",
        Msg::SysLabelName => "Name",
        Msg::SysLabelVersion => "Version",
        Msg::SysLabelFullName => "Full name",
        Msg::SysLabelKernel => "Kernel",
        Msg::SysLabelDistroId => "Distro id",
        Msg::SysLabelHostname => "Hostname",
        Msg::SysLabelUptime => "Uptime",
        Msg::SysLabelLoadAverage => "Load average",
        Msg::SysLabelSwap => "Swap",
        Msg::SysLabelThp => "THP",
        Msg::SysLabelPageSize => "Page size",
        Msg::SysLabelOpenFiles => "Open files",
        Msg::SysLabelBuildTarget => "Build target",
        Msg::SysLabelModel => "Model",
        Msg::SysLabelVendor => "Vendor",
        Msg::SysLabelArchitecture => "Architecture",
        Msg::SysLabelPhysicalCores => "Physical cores",
        Msg::SysLabelLogicalCores => "Logical cores",
        Msg::SysLabelFrequency => "Frequency",
        Msg::SysLabelMemoryTotal => "Memory total",
        Msg::SysLabelMemoryAvailable => "Memory available",
        Msg::SysLabelSource => "Source",
        Msg::SysLabelBattery => "Battery",
        Msg::SysLabelWarmest => "Warmest",
        Msg::SysLabelMemoryKind => "Memory kind",
        Msg::SysLabelVram => "VRAM",
        Msg::SysLabelDriver => "Driver",
        Msg::SysYes => "yes",
        Msg::SysNo => "no",
        Msg::SysUnknown => "unknown",
        Msg::SysPowerMains => "mains",
        Msg::SysPowerBattery => "battery",
        Msg::SysPowerUnknown => "unknown",
        Msg::SysMemDedicated => "Dedicated",
        Msg::SysMemShared => "Shared",
        Msg::SysMemUnknown => "Unknown",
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
        Msg::PermUnknownMode => "unknown permissions mode: {mode} (auto|prompt|readonly|dry-run)",
        Msg::PermShowMode => "mode={mode}",
        Msg::PermModeSet => "permissions mode set to {mode}",
        Msg::PermUsageRevoke => "usage: /permissions revoke TOOL",
        Msg::PermRevoked => "revoked session allow for {tool}",
        Msg::PermNoSessionAllow => "no session allow for {tool}",
        Msg::PermSessionCleared => "cleared session tool allows",
        Msg::PermAllowlistEmpty => "(allowlist empty - all non-readonly tools allowed)",
        Msg::PermAllowlistList => "allowlist:\n{list}",
        Msg::PermAllowlistSet => "allowlist set ({n} tools)",
        Msg::PermUsageFull => {
            "usage: /permissions [show|mode MODE|revoke TOOL|clear|allowlist [a,b,...]]"
        }
        Msg::PermDenylistLine => "denylist: {list}",
        Msg::PermAllowlistLine => "allowlist: {list}",
        Msg::PermSessionAllowsLine => "session allows: {list}",
        Msg::McpToolDenied => "MCP tool denied by permissions",
        Msg::McpDisabled => "mcp: disabled (set [mcp] enabled=true and [[mcp.servers]])",
        Msg::McpServersHeader => "mcp servers:",
        Msg::McpServerDisabled => "- {name}: (disabled in config)",
        Msg::McpProbeOk => "ok ({n} tools)",
        Msg::McpProbeFail => "fail: {err}",
        Msg::McpServerLine => "- {name}: {url} [{probe}]",
        Msg::McpRequiredFailed => "required server '{name}' failed: {err}",
        Msg::McpRequiredErrorsHeader => "required server errors:",
        Msg::McpRequiredMissing => "required server '{name}' not configured",
        Msg::McpRefreshHint => {
            "MCP tools reload on next agent turn (restart session or run /mcp refresh to see status). Dynamic MCP tools are registered when the tool registry is built."
        }
        Msg::McpApprovalDoc => {
            "MCP approval_mode:\n  once   - ask on first call per session, then allow the same tool\n  always - ask before every call\n  never  - run without prompting (read-only in the tool registry)"
        }
        Msg::McpApprovalInvalid => "approval_mode must be once, always, or never ({doc})",
        Msg::McpUsageAdd => "usage: /mcp add NAME URL [approval]\n{doc}",
        Msg::McpAdded => "added mcp server '{name}' ({url}); saved to ~/.haratsan/haratsan.toml",
        Msg::McpAddedMemory => "added mcp server '{name}' in memory; persist failed: {err}",
        Msg::McpUsageRemove => "usage: /mcp remove NAME",
        Msg::McpRemoved => "removed mcp server '{name}'; saved to ~/.haratsan/haratsan.toml",
        Msg::McpRemovedMemory => "removed '{name}' in memory; persist failed: {err}",
        Msg::McpNoServer => "no mcp server '{name}'",
        Msg::McpUnknownSub => "unknown /mcp subcommand: {sub} (list|refresh|add|remove)",
        Msg::AgentPlanModeDenied => {
            "tool '{name}' is not available in plan mode: explore with reading tools, then call propose_plan"
        }
        Msg::AgentUserDenied => "denied by user",
        Msg::AgentToolError => "tool error: {err}",
        Msg::AgentResultTruncated => "... truncated",
        Msg::ToolNoMatches => "(no matches)",
        Msg::ToolGrepMore => "{hits}\n... and {n} more matches",
        Msg::ToolModified => "modified {rel} ({bytes} bytes)",
        Msg::ToolDryRunWrite => "dry_run: would write {bytes} bytes to {rel}",
        Msg::ToolDryRunMove => "dry_run: move {from} -> {to}",
        Msg::ToolMoved => "moved {from} -> {to}",
        Msg::ToolDryRunDelete => "dry_run: delete {rel}",
        Msg::ToolDeleted => "deleted {rel}",
        Msg::ToolDryRunMkdir => "dry_run: mkdir {rel}",
        Msg::ToolCreatedDir => "created directory {rel}",
        Msg::ToolDryRunMoveDir => "dry_run: move dir {from} -> {to}",
        Msg::ToolMovedDir => "moved directory {from} -> {to}",
        Msg::ToolDryRunRmdir => "dry_run: rmdir {rel}",
        Msg::ToolDeletedDir => "deleted directory {rel}",
        Msg::ToolShellDryRun => "dry-run: {cmd}",
        Msg::ToolShellSummary => {
            "cmd: {cmd}\nstatus: {status}\nstdout:\n{stdout}\nstderr:\n{stderr}"
        }
        Msg::ToolDockerOk => "docker ok, version={ver}",

        Msg::DoctorNone => "(none)",
        Msg::DoctorAuto => "{model} (auto)",
        Msg::DoctorAvailable => "? ({n} available)",
        Msg::DoctorLlmLine => "{url} [{id}] model={model} ({n} listed)",
        Msg::DoctorLlmErr => "{err} ({url})",
        Msg::CliAbout => "Console coding agent with a dedicated tests mode",

        Msg::DebugErrorClass => "error_class: {class}\n",
        Msg::DebugStackSymbols => "stack_symbols:\n",
        Msg::DebugFramesNone => "frames: (none found)\n",
        Msg::DebugFramesHeader => "frames:\n",
        Msg::DebugFrameLine => "- {file}:{line} {symbol}\n",
        Msg::DebugAdviceBug => "tip: pass a full traceback to debug_failure / the agent\n",
        Msg::DebugAdviceReproduce => {
            "tip: in TUI ask the agent to reproduce from a traceback / use debug_failure\n"
        }

        Msg::ErrUnknownTestKind => "unknown test kind: {kind}",
        Msg::ProposePlanRecorded => {
            "Plan recorded ({n} chars). Waiting for user approval via /propose_plan overlay or /plan_mode approve.\n\n{plan}"
        }
        Msg::ErrProposePlanPlanMode => "propose_plan is only available in plan mode (/plan_mode)",
        Msg::AskpassTitle => " credential ",
        Msg::AskpassHint => "  askpass: Enter submit Esc cancel",

        Msg::VersionCurrent => "current: {version}",
        Msg::VersionLatest => "latest:  {version}",
        Msg::VersionUpToDate => "up to date",
        Msg::VersionUpdateAvailable => "update available: {latest} (you have {current})",
        Msg::VersionCheckFailed => "could not check for updates: {err}",
        Msg::VersionUpdateHint => "run: haratsan update",
        Msg::VersionUpdated => "updated to {version} -> {path}",
        Msg::VersionRestartHint => "restart Haratsan to use the new binary",
        Msg::VersionUpdateFailed => "update failed: {err}",
        Msg::SlashVersion => "show current/latest version",
        Msg::SlashUpdate => "download and install the latest release",

        Msg::SlashTests => "tests pipeline overlay (scan->...->eval, fix failed)",
        Msg::SlashInit => "seed .haratsan skills/knowledge + document tips",
        Msg::SlashDoctor => "environment health check",
        Msg::SlashUi => "Playwright scaffold / UI checks",
        Msg::SlashModels => "list LLM models",
        Msg::SlashProviders => "list LLM providers",
        Msg::UsageUi => "usage: /ui init|doctor",
        Msg::SlashTools => "list agent tools",
        Msg::SlashWorkspace => "list / create / delete workspaces",
        Msg::SlashStats => "session statistics",
        Msg::SlashGraph => "code graph lookup",
        Msg::SlashDuplicates => "find duplicate code",
        Msg::SlashPlanMode => "plan mode on/off/approve/reject",
        Msg::SlashPending => "queued prompts while busy",
        Msg::BadgeTests => "TESTS",
        Msg::SessionWelcome => {
            "Welcome.\nPipelines: /tests  /security  /wiki\nDocuments: /show_file report.pdf · /convert notes.docx\nAnalysis (map + symbols) is injected automatically. /init - project · /manual - help"
        }
        Msg::TestsOverlayTitle => " tests pipeline ",
        Msg::TestsOverlayFooter => {
            " ↑↓  Enter pipeline  r reproduce  g generate  t re-run  f repair  Q quarantine  u unquarantine  e eval  Esc "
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
        Msg::TestsNoPlan => "(no plan yet - scan/plan ran on open)",
        Msg::TestsPlanSummary => "plan: {n} item(s), kind={kind}",
        Msg::TestsFixFailedPrompt => {
            "Mode tests. Repair failing tests: run_tests, inspect failures, repair_test / write_test, re-run until green. Summarize what failed and what you fixed."
        }
        Msg::TestsGeneratePrompt => {
            "Mode tests. Follow scan -> build_plan -> write_test for missing coverage. Do not edit production code. Report written test paths."
        }
        Msg::TestsRunPrompt => {
            "Mode tests. Run the project tests with run_tests. If anything fails, repair_test and re-run. Report results."
        }
        Msg::TestsPipelinePrompt => {
            "Mode tests. Full pipeline: scan_project -> build_plan -> write_test -> run_tests -> repair_test as needed -> brief eval of coverage. No production edits."
        }
        Msg::SecurityOverlayFooterList => {
            " ↑↓ select  Enter explain  p patch  v review  a apply  s sarif  f fail-on  Esc "
        }
        Msg::SecurityOverlayFooterExplain => " p patch  v review  a apply  Esc back  EscEsc close ",
        Msg::SecurityOverlayFooterDiff => {
            " v review  a apply patch  Esc back to list  (review-first; default dry-run) "
        }
        Msg::SecurityFailOnLine => "CI fail-on: {level}  findings≥threshold: {n}",
        Msg::SecurityWouldFailCi => "CI gate: FAIL (would exit 2 at fail-on {level})",
        Msg::SecurityWouldPassCi => "CI gate: PASS at fail-on {level}",
        Msg::SecurityNoFindings => "(no findings)",
        Msg::SecurityPatchDryRunHint => "dry-run diff (press a to apply)",
        Msg::SecurityPatchApplied => "applied harden patch for {id}",
        Msg::SecurityPatchDraftFailed => "patch draft failed: {err}",
        Msg::WikiOverlayTitle => " wiki pipeline ",
        Msg::WikiOverlayFooter => {
            " r refresh  a analyze  p plan  d drift  u update  Enter /wiki help  Esc "
        }
        Msg::WikiStageSync => "sync",
        Msg::WikiStageAnalyze => "analyze",
        Msg::WikiStagePlan => "plan",
        Msg::WikiStageRun => "run",
        Msg::WikiStageDone => "ok ({detail})",
        Msg::WikiStageMissing => "missing - /wiki sync <url|path>",
        Msg::DoctorCheckLlm => "llm",
        Msg::DoctorCheckToolchain => "toolchain",
        Msg::DoctorCheckUi => "ui",
        Msg::DoctorCheckAndroid => "android_opt_in",
        Msg::DoctorCheckDockerAllow => "allow_docker",
        Msg::DoctorCheckSecurityRules => "security_rules",
        Msg::DoctorCheckDocker => "docker",
        Msg::DoctorCheckPlaywrightCli => "playwright_cli",
        Msg::DoctorCheckPlaywrightConfig => "playwright.config",
        Msg::DoctorCheckDocuments => "documents",
        Msg::DocsToolchainOk => "pdftotext/soffice/tesseract/pandoc as configured",
        Msg::DocsToolchainMissing => {
            "no document tools on PATH (pdftotext, soffice, tesseract, or pandoc)"
        }
        Msg::ArgAutoApprove => "auto-approve",
        Msg::ArgAskYn => "ask y/N",
        Msg::ArgDenyWrites => "deny writes",
        Msg::ArgNoWrites => "no writes",
        Msg::ArgCurrent => "current",
        Msg::ArgEnable => "enable",
        Msg::ArgDisable => "disable",
        Msg::ArgFlip => "flip",
        Msg::ArgAcceptPlan => "accept plan",
        Msg::ArgRejectPlan => "reject plan",
        Msg::ArgAllKinds => "all kinds",
        Msg::ArgQueue => "queue",
        Msg::ArgClearQueue => "clear queue",
        Msg::ArgDeleteN => "delete #n",
        Msg::ArgDownload => "download",
        Msg::ArgAnalyzeCache => "analyze cache",
        Msg::ArgSyncAnalyze => "sync+analyze",
        Msg::ArgStatus => "status",
        Msg::ArgUsage => "usage",
        Msg::ArgList => "list",
        Msg::ArgCreateName => "create name",
        Msg::ArgDeleteName => "delete name",
        Msg::ArgForceUndo => "force undo",
        Msg::PromptMapHeader => "# Project map",
        Msg::PromptSymbolsHeader => "# Symbols (sample)",
        Msg::PromptGraphEnabled => {
            "- code graph: enabled (graph_callers / graph_callees / graph_path)"
        }
        Msg::PromptGraphDisabled => "- code graph: disabled in config",
        Msg::PromptSemanticReady => "- semantic_search: embeddings enabled",
        Msg::PromptSemanticOptIn => "- semantic_search: opt-in ([analysis] embeddings = true)",
        Msg::PromptAnalysisNav => {
            "# Code navigation\n- Order: project_map / explore_project -> find_symbol / lexical_search -> outline_file / prepare_edit_context -> (graph_*) -> read_file. Do not use shell to navigate.\n- Before write/patch: call prepare_edit_context for the target symbol/file.\n- Search: lexical_search (exact/partial) + semantic_search (hybrid when embeddings on).\n- Relationships: graph_callers / graph_callees / find_references as facts from the graph.\n- Keep tool output small; truncations are marked."
        }
        Msg::SlashBtw => "side question from context (not saved)",
        Msg::SlashFind => "search loaded chat messages",
        Msg::UsageBtw => "usage: /btw <question>",
        Msg::UsageBangShell => "usage: !<command>",
        Msg::BangShellDryRun => "!shell skipped (dry-run)",
        Msg::BangShellDenied => "!shell blocked by permissions",
        Msg::BangShellRunning => "running shell...",
        Msg::BangShellBusy => "shell already running",
        Msg::BtwWorking => "btw...",
        Msg::BtwFailed => "btw failed: {err}",
        Msg::BtwBusy => "btw already running",
        Msg::FindPrompt => "find",
        Msg::FindNoMatch => "no matches",
        Msg::FindMatchCount => "{i}/{n}",
        Msg::FindHint => "Enter next  Shift+Enter prev  Esc close",

        Msg::SlashMcp => "list or manage MCP servers",
        Msg::SlashBuild => "detect and build the project",
        Msg::SlashShell => "run a shell command",
        Msg::SlashFetch => "fetch a URL, or git fetch a remote",
        Msg::SlashBrowse => "open and read a web page",
        Msg::SlashWebSearch => "search the web",
        Msg::SlashStatus => "git status",
        Msg::SlashLog => "git log",
        Msg::SlashCommit => "create a git commit",
        Msg::SlashPush => "git push",
        Msg::SlashPull => "git pull",
        Msg::SlashStash => "git stash (push|pop|list)",
        Msg::SlashMerge => "git merge",
        Msg::SlashRebase => "git rebase",
        Msg::SlashSquash => "squash commits",
        Msg::SlashCherryPick => "cherry-pick a commit",
        Msg::SlashRevert => "revert a commit",
        Msg::SlashRestore => "restore files from git",
        Msg::SlashInitRepo => "git init",
        Msg::SlashBisect => "git bisect",
        Msg::SlashAmend => "amend the last commit",
        Msg::SlashShow => "git show",
        Msg::SlashAdd => "git add",
        Msg::SlashInformation => "session and project info",
        Msg::SlashVerbosity => "log level note (show|info|debug)",
        Msg::SlashReview => "review the current diff",
        Msg::SlashAutoReview => "automatic review of the current diff",
        Msg::SlashCreatePatch => "create a patch from current changes",
        Msg::SlashSkills => "list agent skills",
        Msg::SlashKnowledge => "list or query the knowledge base",
        Msg::SlashAgents => "list built-in and project agents",
        Msg::SlashTasks => "list tasks in .haratsan/tasks",
        Msg::SlashFork => "run an explore subagent",
        Msg::SlashDeveloper => "force coding mode",
        Msg::SlashCommitter => "show the committer role hint",
        Msg::SlashTest => "run project tests",
        Msg::SlashUsage => "audit summary and checkpoint count",
        Msg::SlashSchedule => "schedule help and list",
        Msg::SlashWorkflows => "list workflows from ~/.haratsan/workflows",
        Msg::SlashWorkflow => "list or run a workflow",
        Msg::SlashModifyFile => "edit a file",
        Msg::SlashTab => "new session tab (Ctrl+T)",
        Msg::SlashVoice => "listening status; on/off start and stop the microphone",
        Msg::VoiceOn => "listening on",
        Msg::VoiceOff => "listening off",
        Msg::VoiceDevices => "voice devices",
        Msg::VoiceDevicesTitle => " voice devices  Enter select  Esc ",
        Msg::VoiceDeviceIn => "in",
        Msg::VoiceDeviceOut => "out",
        Msg::VoiceDeviceDefault => "default",
        Msg::VoiceDeviceCurrent => "current",
        Msg::VoiceDeviceSelected => "voice {kind}: {name}",
        Msg::VoiceNeedTui => "listening runs in the TUI",
        Msg::VoicePreparing => "voice: downloading {item}",
        Msg::VoicePrepareStart => "voice: first launch, downloading libvosk and models",
        Msg::VoiceDownloadLine => "{item}: {done} / {total} ({pct}%)",
        Msg::VoiceDownloadLineUnknown => "{item}: {done}",
        Msg::VoiceExtractLine => "{item}: extracting",
        Msg::VoicePrepareFailed => "voice setup failed: {err}",
        Msg::VoicePrepareDone => "voice runtime ready",
        Msg::VoiceRuntimeMissing => "STT and TTS runtime is incomplete",
        Msg::VoiceBadgeOn => "voice ON",
        Msg::VoiceBadgeOff => "voice OFF",
        Msg::VoiceStatusTitle => "voice status",
        Msg::VoiceStatusMode => "mode",
        Msg::VoiceStatusState => "state",
        Msg::VoiceStatusListen => "hearing",
        Msg::VoiceStatusMic => "microphone",
        Msg::VoiceStatusOut => "speakers",
        Msg::VoiceStatusLib => "libvosk",
        Msg::VoiceStatusStt => "STT model",
        Msg::VoiceStatusTts => "TTS model",
        Msg::VoiceStatusError => "error",
        Msg::VoiceStateListen => "voice: listening",
        Msg::VoiceStateThink => "voice: thinking",
        Msg::VoiceStateSpeak => "voice: speaking",
        Msg::VoiceHeard => "hearing",
        Msg::ArgDevices => "choose input and output devices",
        Msg::ArgVoiceStatus => "show whether voice is on, hearing, devices, and models",
        Msg::SlashRedo => "redo last undone agent edits",
        Msg::RedoDone => "redid turn(s): {turns}; wrote {written}; removed {removed}",
        Msg::RedoNothing => "nothing to redo",
        Msg::DiffFiles => " files ",
        Msg::DiffReadonlyScope => "reject/apply works on turn and working scopes",
        Msg::DiffRejected => "rejected selected lines",
        Msg::DiffApplied => "kept selected lines",
        Msg::PaletteTitle => " command palette  slash + keybinds  Esc ",
        Msg::PermArgv => "argv: {argv}",
        Msg::PermCwd => "cwd: {cwd}",
        Msg::PermUnparseable => "unparseable shell - confirm required",
        Msg::PermAllowSession => "session",
        Msg::PermAllowProject => "project",
        Msg::PermDenySession => "deny session",
        Msg::PermDenyProject => "deny project",
        Msg::CheckpointOverlayTitle => " checkpoints ",
        Msg::CheckpointOverlayFooter => " ↑↓ select  Enter restore  Esc ",
        Msg::CompactFooter => "done: {done}  left: {remaining}",
        Msg::ReviewWorking => "review...",
        Msg::ReviewFailed => "review failed: {err}",
        Msg::WikiDriftHeader => "wiki drift",
        Msg::WikiUpdateWorking => "wiki update...",
        Msg::ToolFoldMore => "... {n} more lines",
    }
}
