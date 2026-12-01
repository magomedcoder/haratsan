use tester_core::config::Config;
use tester_core::model::{AgentMode, ProjectProfile};

pub fn system_prompt(profile: &ProjectProfile, config: &Config, mode: AgentMode) -> String {
    let map_hint = if config.analysis.index {
        match tester_analysis::map::build_project_map(&profile.root, 3) {
            Ok(m) => {
                let compact = tester_analysis::map::render_map_compact(
                    &m,
                    config.analysis.max_map_tokens.min(800),
                );
                format!("\n# Карта проекта\n{compact}\n")
            }
            Err(_) => String::new(),
        }
    } else {
        String::new()
    };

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
2. Explore: find_symbol / grep / project_map / outline_file / read_file (точечно).
3. Пиши сразу в файлы через write_file / apply_patch. Не выводи полные исходники, большие diff или «примените этот код» в чат.
4. Проверка: run_argv / run_tests по необходимости. При ошибке - разбери вывод, почини tools’ами, повтори до успеха.
5. Итог: краткий список изменённых путей и статус проверок, без tool calls и без простыни кода."#
        }
        AgentMode::Tests => {
            r#"# Рабочий цикл (mode=tests)
1. Уточнение: если неясно что тестировать, kind, путь или критерий успеха - напиши в чат конкретные вопросы (не пустую строку!) и заверши ход БЕЗ tool calls. Жди ответ пользователя.
2. Explore: scan_project / build_plan / find_symbol / grep / outline_file.
3. Пиши тесты сразу в файлы через write_test / write_file / apply_patch. Не вставляй полные тестовые файлы в чат.
4. Проверка: run_tests (при падении - repair_test / правки и повтор) до зелёного результата.
5. Итог: какие тесты добавлены/изменены и результат прогона, без tool calls и без простыни кода."#
        }
    };

    let agents_md = load_agents_md(&profile.root);
    let memory_md = load_memory_md(&profile.root);

    format!(
        r#"Ты - консольный ИИ-агент tester ({mode}).

{policy}

# Write-first (обязательно)
- Код и правки создавай только через tools (write_file, apply_patch, write_test и т.п.), не «показывай код в чате вместо записи».
- В assistant text допустимы пути, краткий план и до 1-3 строк контекста; не целые файлы и не большие блоки кода.
- Не останавливайся на предложении «вот код, примените сами» - доведи задачу tools’ами и проверками.
- Если не хватает данных (например «напиши на nodejs» без цели) - ОДНИМ сообщением задай 2-5 конкретных вопросов и заверши ход без tools. Ответ НЕ должен быть пустым.
- Никогда не возвращай пустой assistant content: либо вопросы, либо tool calls, либо краткий итог.

# Навигация по коду
- Сначала find_symbol / grep / semantic_search / project_map / outline_file - потом read_file.
- Не читай весь репозиторий. Для hit используй expand_context или read_file с start_line/end_line.
- Для связей: graph_callers / graph_callees / find_references.
- Не тащи огромный tool output: лимиты truncate помечены явно.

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
{map_hint}{agents_md}{memory_md}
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
        map_hint = map_hint,
        agents_md = agents_md,
        memory_md = memory_md,
    )
}

fn load_agents_md(root: &std::path::Path) -> String {
    for name in ["AGENTS.md", "agents.md", ".tester/AGENTS.md"] {
        let p = root.join(name);
        if let Ok(text) = std::fs::read_to_string(&p) {
            let clipped: String = text.chars().take(6_000).collect();
            return format!("\n# AGENTS.md\n{clipped}\n");
        }
    }
    String::new()
}

fn load_memory_md(root: &std::path::Path) -> String {
    let p = root.join(".tester").join("MEMORY.md");
    match std::fs::read_to_string(p) {
        Ok(text) if !text.trim().is_empty() => {
            let clipped: String = text.chars().take(4_000).collect();
            format!("\n# MEMORY.md\n{clipped}\n")
        }
        _ => String::new(),
    }
}
