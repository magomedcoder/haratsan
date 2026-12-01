use crate::nl;
use crate::slash_ext;
use anyhow::Result;
use std::io::{self, Write};
use tester_agent::{
    AgentContext, AgentSession, RestoreError, clear_session, force_compact, load_session,
    run_one_shot, save_session, system_prompt, tools,
};
use tester_core::i18n::{self, Msg};
use tester_core::model::{AgentMode, TestKind};
use tester_pipeline::plan::{PlanOptions, build_plan_with};
use tester_pipeline::plan_store::save_plan;
use tester_providers::ChatMessage;

pub fn run_repl(ctx: &mut AgentContext) -> Result<()> {
    eprintln!("{}", i18n::t(Msg::ReplBanner));
    eprintln!(
        "{}",
        i18n::tr(Msg::ModeCurrent, &[("mode", ctx.mode.as_str())])
    );
    let mut session = load_session(&ctx.profile.root).unwrap_or_else(|_| AgentSession::new());
    if session.messages.is_empty() {
        session.messages.push(ChatMessage::system(system_prompt(
            &ctx.profile,
            &ctx.config,
            ctx.mode,
        )));
    }

    loop {
        if ctx.cancel.load(std::sync::atomic::Ordering::SeqCst) {
            break;
        }
        eprint!("{}", i18n::t(Msg::ReplPrompt));
        let _ = io::stderr().flush();
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(cmd) = line.strip_prefix('/') {
            match handle_slash(ctx, &mut session, cmd)? {
                SlashAction::Continue => continue,
                SlashAction::Quit => break,
            }
        } else if let Some(cmd) = nl::resolve_nl(line) {
            match handle_slash(ctx, &mut session, &cmd)? {
                SlashAction::Continue => continue,
                SlashAction::Quit => break,
            }
        }

        let outcome = {
            save_session(&ctx.profile.root, &session)?;
            run_one_shot(ctx, line, true)?
        };
        session = load_session(&ctx.profile.root).unwrap_or(session);
        println!("{}", outcome.final_text);
        eprintln!(
            "{}",
            i18n::tr(
                Msg::ReplTurnsLine,
                &[
                    ("turns", &outcome.turns.to_string()),
                    ("tools", &outcome.tool_calls.to_string()),
                    ("tokens", &outcome.usage.total().to_string()),
                    (
                        "status",
                        if outcome.cancelled {
                            i18n::t(Msg::SessionOutcomeCancelled)
                        } else {
                            ""
                        }
                    ),
                ],
            )
        );
        eprintln!("{}", ctx.audit.summary());
    }

    save_session(&ctx.profile.root, &session)?;
    let _ = ctx.audit.persist(&ctx.profile.root);
    Ok(())
}

enum SlashAction {
    Continue,
    Quit,
}

fn handle_slash(
    ctx: &mut AgentContext,
    session: &mut AgentSession,
    cmd: &str,
) -> Result<SlashAction> {
    let mut parts = cmd.split_whitespace();
    let name = parts.next().unwrap_or("");
    match name {
        "help" | "h" | "?" => {
            eprintln!("{}", i18n::t(Msg::ReplSlashHelp));
            Ok(SlashAction::Continue)
        }
        "exit" | "quit" | "q" => Ok(SlashAction::Quit),
        "mode" => {
            let arg = parts.next();
            match arg {
                None => {
                    eprintln!(
                        "{}",
                        i18n::tr(Msg::ModeCurrent, &[("mode", ctx.mode.as_str())])
                    );
                }
                Some(raw) => {
                    let next: AgentMode = raw.parse().map_err(anyhow::Error::msg)?;
                    ctx.mode = next;

                    if let Some(sys) = session.messages.first_mut() {
                        if sys.role == "system" {
                            *sys = ChatMessage::system(system_prompt(
                                &ctx.profile,
                                &ctx.config,
                                ctx.mode,
                            ));
                        }
                    }
                    eprintln!(
                        "{}",
                        i18n::tr(Msg::ModeSwitched, &[("mode", ctx.mode.as_str())])
                    );
                }
            }
            Ok(SlashAction::Continue)
        }
        "permissions" => {
            let rest = cmd.strip_prefix("permissions").unwrap_or("").trim();
            eprintln!(
                "{}",
                tester_agent::handle_permissions(rest, &mut ctx.permissions)
            );
            Ok(SlashAction::Continue)
        }
        "compact" => {
            let before = session.messages.len();
            force_compact(ctx.llm.as_ref(), session)?;
            save_session(&ctx.profile.root, session)?;
            if session.messages.len() < before {
                eprintln!("{}", i18n::t(Msg::CompactDone));
            } else {
                eprintln!("{}", i18n::t(Msg::CompactSkipped));
            }
            Ok(SlashAction::Continue)
        }
        "undo" => {
            let force = parts.next() == Some("force");
            match ctx.checkpoints.undo(force) {
                Ok(restored) => {
                    eprintln!(
                        "{}",
                        i18n::tr(
                            Msg::UndoDone,
                            &[
                                ("turns", &restored.turns.len().to_string()),
                                ("written", &restored.written.len().to_string()),
                                ("removed", &restored.removed.len().to_string()),
                            ],
                        )
                    );
                    Ok(SlashAction::Continue)
                }
                Err(RestoreError::Nothing) => {
                    eprintln!("{}", i18n::t(Msg::UndoNothing));
                    Ok(SlashAction::Continue)
                }
                Err(err) => Err(anyhow::anyhow!("{err}")),
            }
        }
        "rewind" => {
            match parts.next() {
                None => {
                    let turns = ctx.checkpoints.list();
                    if turns.is_empty() {
                        eprintln!("{}", i18n::t(Msg::RewindListEmpty));
                    } else {
                        eprintln!("{}", i18n::t(Msg::RewindListHeader));
                        for t in turns {
                            eprintln!(
                                "  #{id}  {prompt}  ({n} files)",
                                id = t.id,
                                prompt = t.prompt,
                                n = t.files.len()
                            );
                        }
                    }
                }
                Some(id_raw) => {
                    let force = parts.next() == Some("force");
                    let id: u64 = id_raw
                        .parse()
                        .map_err(|_| anyhow::anyhow!("{}", i18n::t(Msg::UsageRewind)))?;
                    match ctx.checkpoints.rewind(id, force) {
                        Ok(restored) => {
                            eprintln!(
                                "{}",
                                i18n::tr(
                                    Msg::UndoDone,
                                    &[
                                        ("turns", &restored.turns.len().to_string()),
                                        ("written", &restored.written.len().to_string()),
                                        ("removed", &restored.removed.len().to_string()),
                                    ],
                                )
                            );
                        }
                        Err(RestoreError::Nothing) => {
                            eprintln!("{}", i18n::t(Msg::UndoNothing));
                        }
                        Err(err) => return Err(anyhow::anyhow!("{err}")),
                    }
                }
            }
            Ok(SlashAction::Continue)
        }
        "clear" => {
            session.messages.clear();
            session.messages.push(ChatMessage::system(system_prompt(
                &ctx.profile,
                &ctx.config,
                ctx.mode,
            )));
            clear_session(&ctx.profile.root)?;
            eprintln!("{}", i18n::t(Msg::SessionCleared));
            Ok(SlashAction::Continue)
        }
        "audit" => {
            eprintln!("{}", ctx.audit.summary());
            Ok(SlashAction::Continue)
        }
        "scan" => {
            let profile = tester_lang::discover::discover(&ctx.profile.root)?;
            println!(
                "{}",
                i18n::tr(
                    Msg::ScanSummary,
                    &[
                        ("lang", profile.language.as_str()),
                        ("pkg", &profile.package_name),
                        ("cmd", &profile.test_command),
                    ],
                )
            );
            Ok(SlashAction::Continue)
        }
        "plan" => {
            let kind: TestKind = parts
                .next()
                .unwrap_or("unit")
                .parse()
                .map_err(|e: String| anyhow::anyhow!(e))?;
            let plan = build_plan_with(&ctx.profile, &ctx.config, kind, &PlanOptions::default())?;
            save_plan(&ctx.profile.root, &plan)?;
            for item in &plan.items {
                println!(
                    "- [{}] {} -> {}",
                    item.kind.as_str(),
                    item.gap.symbol.name,
                    item.target_path.display()
                );
            }
            if plan.items.is_empty() {
                println!("{}", i18n::t(Msg::NoGoals));
            }
            Ok(SlashAction::Continue)
        }
        "run" => {
            let prompt = cmd.strip_prefix("run").unwrap_or("").trim();
            if prompt.is_empty() {
                eprintln!("{}", i18n::t(Msg::SessionUsageRun));
                return Ok(SlashAction::Continue);
            }
            save_session(&ctx.profile.root, session)?;
            let outcome = run_one_shot(ctx, prompt, true)?;
            *session = load_session(&ctx.profile.root).unwrap_or_else(|_| session.clone());
            println!("{}", outcome.final_text);
            Ok(SlashAction::Continue)
        }
        "grep" => {
            let pattern = cmd.strip_prefix("grep").unwrap_or("").trim();
            if pattern.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageGrep));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"pattern": pattern});
            let out = tools::default_registry(ctx)
                .get("grep")
                .ok_or_else(|| anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "grep")])))?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "symbol" => {
            let name = cmd.strip_prefix("symbol").unwrap_or("").trim();
            if name.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageSymbol));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"name": name});
            let out = tools::default_registry(ctx)
                .get("find_symbol")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "find_symbol")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "refs" => {
            let name = cmd.strip_prefix("refs").unwrap_or("").trim();
            if name.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageRefs));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"name": name});
            let out = tools::default_registry(ctx)
                .get("find_references")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "find_references")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "search" => {
            let q = cmd.strip_prefix("search").unwrap_or("").trim();
            if q.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageSearch));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"query": q});
            let out = tools::default_registry(ctx)
                .get("semantic_search")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "semantic_search")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "index" => {
            let sub = parts.next().unwrap_or("status");
            if sub == "rebuild" {
                let syms = tester_lang::index::rebuild_index(&ctx.profile)?;
                println!(
                    "{}",
                    i18n::tr(Msg::IndexRebuilt, &[("n", &syms.len().to_string())])
                );
            } else {
                let args = serde_json::json!({});
                let out = tools::default_registry(ctx)
                    .get("index_status")
                    .ok_or_else(|| {
                        anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "index_status")]))
                    })?
                    .execute(ctx, &args)?;
                println!("{out}");
            }
            Ok(SlashAction::Continue)
        }
        "map" | "list_files" => {
            let args = serde_json::json!({});
            let out = tools::default_registry(ctx)
                .get("project_map")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "project_map")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "show_file" => {
            let path = parts.next().unwrap_or("");
            if path.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageShowFile));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"path": path});
            let out = tools::default_registry(ctx)
                .get("show_file")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "show_file")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "convert" => {
            let path = parts.next().unwrap_or("");
            if path.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageConvert));
                return Ok(SlashAction::Continue);
            }
            let to = parts.next().unwrap_or("txt");
            let args = serde_json::json!({"path": path, "to": to});
            let out = tools::default_registry(ctx)
                .get("convert_document")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "convert_document")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "move_file" => {
            let from = parts.next().unwrap_or("");
            let to = parts.next().unwrap_or("");
            if from.is_empty() || to.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageMoveFile));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"from": from, "to": to});
            let out = tools::default_registry(ctx)
                .get("move_file")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "move_file")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "delete_file" => {
            let path = parts.next().unwrap_or("");
            if path.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageDeleteFile));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"path": path});
            let out = tools::default_registry(ctx)
                .get("delete_file")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "delete_file")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "create_directory" => {
            let path = parts.next().unwrap_or("");
            if path.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageCreateDirectory));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"path": path});
            let out = tools::default_registry(ctx)
                .get("create_directory")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "create_directory")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "move_directory" => {
            let from = parts.next().unwrap_or("");
            let to = parts.next().unwrap_or("");
            if from.is_empty() || to.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageMoveDirectory));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"from": from, "to": to});
            let out = tools::default_registry(ctx)
                .get("move_directory")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "move_directory")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        "delete_directory" => {
            let path = parts.next().unwrap_or("");
            if path.is_empty() {
                eprintln!("{}", i18n::t(Msg::UsageDeleteDirectory));
                return Ok(SlashAction::Continue);
            }
            let args = serde_json::json!({"path": path});
            let out = tools::default_registry(ctx)
                .get("delete_directory")
                .ok_or_else(|| {
                    anyhow::anyhow!(i18n::tr(Msg::ToolMissing, &[("name", "delete_directory")]))
                })?
                .execute(ctx, &args)?;
            println!("{out}");
            Ok(SlashAction::Continue)
        }
        other => {
            if let Some(out) = slash_ext::handle(ctx, cmd)? {
                println!("{out}");
                return Ok(SlashAction::Continue);
            }
            eprintln!("/{other}: {}", i18n::t(Msg::SessionUnknownCmd));
            Ok(SlashAction::Continue)
        }
    }
}
