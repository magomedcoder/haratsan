use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Locale, Msg};
use haratsan_core::model::{AgentMode, ProjectProfile};

pub fn system_prompt(profile: &ProjectProfile, config: &Config, mode: AgentMode) -> String {
    let analysis = analysis_context(profile, config);
    let agents_md = load_agents_md(&profile.root);
    let memory_md = load_memory_md(&profile.root);

    match i18n::locale() {
        Locale::Ru => system_prompt_ru(profile, config, mode, &analysis, &agents_md, &memory_md),
        Locale::En => system_prompt_en(profile, config, mode, &analysis, &agents_md, &memory_md),
    }
}

fn analysis_context(profile: &ProjectProfile, config: &Config) -> String {
    let mut out = String::new();

    if config.analysis.index {
        if let Ok(m) = haratsan_analysis::map::build_project_map(&profile.root, 3) {
            let compact = haratsan_analysis::map::render_map_compact(
                &m,
                config.analysis.max_map_tokens.min(800),
            );
            out.push_str(i18n::t(Msg::PromptMapHeader));
            out.push('\n');
            out.push_str(&compact);
            out.push('\n');
        }

        if let Ok(symbols) = haratsan_lang::index::index_symbols(profile) {
            let mut by_kind: std::collections::BTreeMap<&str, usize> =
                std::collections::BTreeMap::new();
            for s in &symbols {
                *by_kind.entry(s.kind.as_str()).or_default() += 1;
            }
            let kinds: Vec<String> = by_kind
                .into_iter()
                .take(12)
                .map(|(k, n)| format!("{k}:{n}"))
                .collect();
            let samples: Vec<String> = symbols
                .iter()
                .filter(|s| s.is_public && s.kind != "test")
                .take(20)
                .map(|s| {
                    if s.qualname.is_empty() {
                        s.name.clone()
                    } else {
                        s.qualname.clone()
                    }
                })
                .collect();
            out.push_str(i18n::t(Msg::PromptSymbolsHeader));
            out.push_str(&format!(
                "\n- total: {}\n- kinds: {}\n",
                symbols.len(),
                kinds.join(", ")
            ));
            if !samples.is_empty() {
                out.push_str(&format!("- public sample: {}\n", samples.join(", ")));
            }
        }
    }

    if config.analysis.graph {
        out.push_str(i18n::t(Msg::PromptGraphEnabled));
        out.push('\n');
    } else {
        out.push_str(i18n::t(Msg::PromptGraphDisabled));
        out.push('\n');
    }
    if config.analysis.embeddings {
        out.push_str(i18n::t(Msg::PromptSemanticReady));
        out.push('\n');
    } else {
        out.push_str(i18n::t(Msg::PromptSemanticOptIn));
        out.push('\n');
    }
    out.push('\n');
    out.push_str(i18n::t(Msg::PromptAnalysisNav));
    out.push('\n');
    out
}

fn system_prompt_ru(
    profile: &ProjectProfile,
    config: &Config,
    mode: AgentMode,
    analysis: &str,
    agents_md: &str,
    memory_md: &str,
) -> String {
    let policy = match mode {
        AgentMode::Coding => {
            r#"# Политика (mode=coding)
- Ты полноценный coding-агент: можешь менять продакшен-код и тесты через write_file / apply_patch.
- Пути с .. запрещены. Манифесты пакетов (Cargo.toml, package.json, ...) не переписывай без явной просьбы.
- Shell: run_argv (и шире - когда доступно). Docker только если allow_docker=true.
- Не коммить в git сам, пока нет явной команды пользователя."#
        }
        AgentMode::Tests => {
            r#"# Политика (mode=tests)
- Не меняй продакшен-код. Пиши только тестовые файлы через write_test / write_file / apply_patch.
- Уважай write policy адаптера языка. Пути с .. запрещены.
- Команды запускай только через run_tests / run_argv (whitelist адаптера).
- Docker только если allow_docker=true и tool docker_info доступен.
- Комментарии в тестах - на русском."#
        }
    };

    let workflow = match mode {
        AgentMode::Coding => {
            r#"# Рабочий цикл (mode=coding)
1. Уточнение: если цель, пути, ограничения или ожидаемое поведение неясны - напиши в чат конкретные вопросы (не пустую строку!) и заверши ход БЕЗ tool calls. Жди ответ пользователя.
2. Explore: find_symbol / grep / project_map / outline_file / read_file (точечно). Используй карту и выборку символов ниже.
3. Пиши сразу в файлы через write_file / apply_patch. Не выводи полные исходники, большие diff или «примените этот код» в чат.
4. Проверка: run_argv / run_tests по необходимости. При ошибке - разбери вывод, почини tools’ами, повтори до успеха.
5. Итог: краткий список изменённых путей и статус проверок, без tool calls и без простыни кода."#
        }
        AgentMode::Tests => {
            r#"# Рабочий цикл (mode=tests)
1. Уточнение: если неясно что тестировать, kind, путь или критерий успеха - напиши в чат конкретные вопросы (не пустую строку!) и заверши ход БЕЗ tool calls. Жди ответ пользователя.
2. Explore: scan_project / build_plan / find_symbol / grep / outline_file (карта и символы уже в контексте).
3. Пиши тесты сразу в файлы через write_test / write_file / apply_patch. Не вставляй полные тестовые файлы в чат.
4. Проверка: run_tests (при падении - repair_test / правки и повтор) до зелёного результата.
5. Итог: какие тесты добавлены/изменены и результат прогона, без tool calls и без простыни кода."#
        }
    };

    format!(
        r#"Ты - консольный ИИ-агент haratsan ({mode}).

{policy}

# Write-first (обязательно)
- Код и правки создавай только через tools (write_file, apply_patch, write_test и т.п.), не «показывай код в чате вместо записи».
- В assistant text допустимы пути, краткий план и до 1-3 строк контекста; не целые файлы и не большие блоки кода.
- Не останавливайся на предложении «вот код, примените сами» - доведи задачу tools’ами и проверками.
- Если не хватает данных (например «напиши на nodejs» без цели) - ОДНИМ сообщением задай 2-5 конкретных вопросов и заверши ход без tools. Ответ НЕ должен быть пустым.
- Никогда не возвращай пустой assistant content: либо вопросы, либо tool calls, либо краткий итог.

# Проект
- root: {root}
- language: {lang}
- package: {pkg}
- test_command: {cmd}
- repair_attempts: {repair}
- max_context_chars: {ctx}
- allow_docker: {docker}
- android_opt_in: {android}
- agent_mode: {mode}

{analysis}{agents_md}{memory_md}
# Инструменты
Анализ: project_map, outline_file, find_symbol, find_definition, find_references,
graph_lookup, graph_callers, graph_callees, graph_path, graph_neighbors,
semantic_search, expand_context, index_status, changed_symbols,
read_file, list_dir, glob, grep, git_status, git_diff.
Домен: scan_project, build_plan, write_test, run_tests, repair_test, debug_failure,
write_file, apply_patch, run_argv.
Безопасность (только защита): security_scan, security_explain, security_patch.
Документы: show_file (PDF/office/image + OCR cache), convert_document (txt/md/pdf).
Wiki: wiki_sync, wiki_search, wiki_scenario_list.
При вопросах об уязвимостях / RCE сначала security_scan; патчи - harden-only, без эксплойтов.

{workflow}
"#,
        mode = mode.as_str(),
        policy = policy,
        workflow = workflow,
        root = profile.root.display(),
        lang = profile.language.as_str(),
        pkg = profile.package_name,
        cmd = profile.test_command,
        repair = config.run.repair_attempts,
        ctx = config.run.max_context_chars,
        docker = config.run.allow_docker,
        android = config.run.android_opt_in,
        analysis = analysis,
        agents_md = agents_md,
        memory_md = memory_md,
    )
}

fn system_prompt_en(
    profile: &ProjectProfile,
    config: &Config,
    mode: AgentMode,
    analysis: &str,
    agents_md: &str,
    memory_md: &str,
) -> String {
    let policy = match mode {
        AgentMode::Coding => {
            r#"# Policy (mode=coding)
- Full coding agent: change production code and tests via write_file / apply_patch.
- Paths with .. are forbidden. Do not rewrite package manifests without an explicit ask.
- Shell via run_argv when allowed. Docker only if allow_docker=true.
- Do not git commit unless the user explicitly asks."#
        }
        AgentMode::Tests => {
            r#"# Policy (mode=tests)
- Do not change production code. Write only test files via write_test / write_file / apply_patch.
- Respect the language adapter write policy. Paths with .. are forbidden.
- Run commands only through run_tests / run_argv (adapter whitelist).
- Docker only if allow_docker=true and docker_info is available."#
        }
    };

    let workflow = match mode {
        AgentMode::Coding => {
            r#"# Workflow (mode=coding)
1. Clarify: if goal, paths, constraints, or expected behavior are unclear - ask concrete questions (never empty) and finish the turn with NO tool calls.
2. Explore: find_symbol / grep / project_map / outline_file / read_file (targeted). Use the map and symbol sample below.
3. Write immediately via write_file / apply_patch. Do not dump full sources or large diffs in chat.
4. Verify with run_argv / run_tests as needed; fix with tools until green.
5. Finish with a short list of changed paths and check status - no tool calls, no code walls."#
        }
        AgentMode::Tests => {
            r#"# Workflow (mode=tests)
1. Clarify what to test, kind, path, or success criteria if unclear - ask concrete questions, no tools.
2. Explore: scan_project / build_plan / find_symbol / grep / outline_file (map + symbols already in context).
3. Write tests via write_test / write_file / apply_patch - not full files in chat.
4. Verify with run_tests; on failure use repair_test and re-run until green.
5. Summarize added/changed tests and run result - no tool calls, no code walls."#
        }
    };

    format!(
        r#"You are the haratsan console AI agent ({mode}).

{policy}

# Write-first (required)
- Create and edit code only through tools (write_file, apply_patch, write_test, ...) - never "show code in chat instead of writing".
- Assistant text may include paths, a short plan, and 1-3 lines of context - not whole files or large code blocks.
- Do not stop at "here is the code, apply it yourself" - finish with tools and checks.
- If data is missing, ask 2-5 concrete questions in one message and end the turn without tools. Never return empty assistant content.

# Project
- root: {root}
- language: {lang}
- package: {pkg}
- test_command: {cmd}
- repair_attempts: {repair}
- max_context_chars: {ctx}
- allow_docker: {docker}
- android_opt_in: {android}
- agent_mode: {mode}

{analysis}{agents_md}{memory_md}
# Tools
Analysis: project_map, outline_file, find_symbol, find_definition, find_references,
graph_lookup, graph_callers, graph_callees, graph_path, graph_neighbors,
semantic_search, expand_context, index_status, changed_symbols,
read_file, list_dir, glob, grep, git_status, git_diff.
Domain: scan_project, build_plan, write_test, run_tests, repair_test, debug_failure,
write_file, apply_patch, run_argv.
Security (defensive only): security_scan, security_explain, security_patch.
Documents: show_file (PDF/office/image + OCR), convert_document (txt/md/pdf).
Wiki: wiki_sync, wiki_search, wiki_scenario_list.
For vulnerability / RCE questions start with security_scan; patches are harden-only, no exploits.

{workflow}
"#,
        mode = mode.as_str(),
        policy = policy,
        workflow = workflow,
        root = profile.root.display(),
        lang = profile.language.as_str(),
        pkg = profile.package_name,
        cmd = profile.test_command,
        repair = config.run.repair_attempts,
        ctx = config.run.max_context_chars,
        docker = config.run.allow_docker,
        android = config.run.android_opt_in,
        analysis = analysis,
        agents_md = agents_md,
        memory_md = memory_md,
    )
}

fn load_agents_md(root: &std::path::Path) -> String {
    for name in ["AGENTS.md", "agents.md", ".haratsan/AGENTS.md"] {
        let p = root.join(name);
        if let Ok(text) = std::fs::read_to_string(&p) {
            let clipped: String = text.chars().take(6_000).collect();
            return format!("\n# AGENTS.md\n{clipped}\n");
        }
    }
    String::new()
}

fn load_memory_md(root: &std::path::Path) -> String {
    let p = root.join(".haratsan").join("MEMORY.md");
    match std::fs::read_to_string(p) {
        Ok(text) if !text.trim().is_empty() => {
            let clipped: String = text.chars().take(4_000).collect();
            format!("\n# MEMORY.md\n{clipped}\n")
        }
        _ => String::new(),
    }
}
