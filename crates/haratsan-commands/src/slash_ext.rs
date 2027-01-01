use anyhow::{Result, bail};
use haratsan_agent::{
    AgentContext, RestoreError, handle_mcp_slash, list_agents_for_slash, list_skills_for_slash,
};
use haratsan_core::config::{Config, haratsan_home};
use haratsan_core::i18n::{self, Msg};
use std::fs;
use std::path::Path;

fn exec_tool(ctx: &AgentContext, name: &str, args: serde_json::Value) -> Result<String> {
    haratsan_agent::tools::default_registry(ctx)
        .get(name)
        .ok_or_else(|| anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", name)])))?
        .execute(ctx, &args)
}

pub fn handle(ctx: &mut AgentContext, cmd: &str) -> Result<Option<String>> {
    let cmd = cmd.trim();
    let mut parts = cmd.split_whitespace();
    let name = parts.next().unwrap_or("");
    if name == "git" {
        let rest = cmd.strip_prefix("git").unwrap_or("").trim();
        return handle_git(ctx, rest);
    }
    match name {
        "plan_mode" => {
            let arg = parts.next();
            match arg {
                Some("on") | Some("1") | Some("true") => {
                    ctx.plan.set_enabled(true);
                    Ok(Some(i18n::t(Msg::PlanModeOn).into()))
                }
                Some("off") | Some("0") | Some("false") => {
                    ctx.plan.set_enabled(false);
                    Ok(Some(i18n::t(Msg::PlanModeOff).into()))
                }
                Some("approve") => {
                    ctx.plan.approve();
                    Ok(Some(i18n::t(Msg::PlanApproved).into()))
                }
                Some("reject") => {
                    ctx.plan.reject();
                    Ok(Some(i18n::t(Msg::PlanRejected).into()))
                }
                None => {
                    let on = ctx.plan.toggle();
                    Ok(Some(i18n::tr(
                        Msg::PlanModeToggle,
                        &[(
                            "state",
                            if on {
                                i18n::t(Msg::StateOn)
                            } else {
                                i18n::t(Msg::StateOff)
                            },
                        )],
                    )))
                }
                Some(other) => Ok(Some(i18n::tr(Msg::PlanModeUnknownArg, &[("arg", other)]))),
            }
        }
        "pending" => {
            let sub = parts.next().unwrap_or("list");
            match sub {
                "list" | "" => {
                    let items = ctx.pending.list();
                    if items.is_empty() {
                        Ok(Some(i18n::t(Msg::PendingEmpty).into()))
                    } else {
                        let mut s = format!("{}\n", i18n::t(Msg::PendingHeader));
                        for (i, text) in items {
                            s.push_str(&i18n::tr(
                                Msg::PendingItemLine,
                                &[
                                    ("i", &i.to_string()),
                                    ("text", &text.chars().take(120).collect::<String>()),
                                ],
                            ));
                        }
                        Ok(Some(s))
                    }
                }
                "delete" => {
                    let n: usize = parts
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("{}", i18n::t(Msg::UsagePendingDelete)))?
                        .parse()?;
                    if ctx.pending.delete(n) {
                        Ok(Some(i18n::tr(
                            Msg::PendingDeleted,
                            &[("n", &n.to_string())],
                        )))
                    } else {
                        Ok(Some(i18n::tr(
                            Msg::PendingNotFound,
                            &[("n", &n.to_string())],
                        )))
                    }
                }
                "clear" => {
                    ctx.pending.clear();
                    Ok(Some(i18n::t(Msg::PendingCleared).into()))
                }
                other => Ok(Some(i18n::tr(Msg::UsagePending, &[("sub", other)]))),
            }
        }
        "mcp" => {
            let rest = cmd.strip_prefix("mcp").unwrap_or("").trim();
            Ok(Some(handle_mcp_slash(ctx, rest)))
        }
        "permissions" => {
            let rest = cmd.strip_prefix("permissions").unwrap_or("").trim();
            Ok(Some(haratsan_agent::handle_permissions(
                rest,
                &mut ctx.permissions,
            )))
        }
        "build" => {
            let (bin, argv) = haratsan_build::detect(&ctx.profile.root)?;
            let args = serde_json::json!({"extra_args": parts.collect::<Vec<_>>().join(" ")});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("build_project")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "build_project")])
                    )
                })?
                .execute(ctx, &args)?;
            Ok(Some(i18n::tr(
                Msg::BuildDetected,
                &[("bin", &bin), ("argv", &argv.join(" ")), ("out", &out)],
            )))
        }
        "shell" => {
            let command = cmd.strip_prefix("shell").unwrap_or("").trim();
            if command.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageShell).into()));
            }
            let args = serde_json::json!({"command": command});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("run_shell_command")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "run_shell_command")])
                    )
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "fetch" => {
            let url = parts.next().unwrap_or("");
            if url.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageFetch).into()));
            }
            let out = if url.starts_with("http://") || url.starts_with("https://") {
                exec_tool(ctx, "fetch_url", serde_json::json!({"url": url}))?
            } else {
                exec_tool(ctx, "git_fetch", serde_json::json!({"remote": url}))?
            };
            Ok(Some(out))
        }
        "web_search" => {
            let q = cmd.strip_prefix("web_search").unwrap_or("").trim();
            if q.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageWebSearch).into()));
            }
            let args = serde_json::json!({"query": q});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("web_search")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "web_search")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "browse" => {
            let url = parts.next().unwrap_or("");
            if url.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageBrowse).into()));
            }
            let args = serde_json::json!({"url": url});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("browse")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "browse")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "undo" => {
            let force = parts.next() == Some("force");
            match ctx.checkpoints.undo(force) {
                Ok(restored) => Ok(Some(i18n::tr(
                    Msg::UndoDone,
                    &[
                        ("turns", &restored.turns.len().to_string()),
                        ("written", &restored.written.len().to_string()),
                        ("removed", &restored.removed.len().to_string()),
                    ],
                ))),
                Err(RestoreError::Nothing) => Ok(Some(i18n::t(Msg::UndoNothing).into())),
                Err(err) => Err(anyhow::anyhow!("{err}")),
            }
        }
        "redo" => {
            let force = parts.next() == Some("force");
            match ctx.checkpoints.redo(force) {
                Ok(restored) => Ok(Some(i18n::tr(
                    Msg::RedoDone,
                    &[
                        ("turns", &restored.turns.len().to_string()),
                        ("written", &restored.written.len().to_string()),
                        ("removed", &restored.removed.len().to_string()),
                    ],
                ))),
                Err(RestoreError::Nothing) => Ok(Some(i18n::t(Msg::RedoNothing).into())),
                Err(err) => Err(anyhow::anyhow!("{err}")),
            }
        }
        "rewind" => match parts.next() {
            None => {
                let turns = ctx.checkpoints.list();
                if turns.is_empty() {
                    Ok(Some(i18n::t(Msg::RewindListEmpty).into()))
                } else {
                    let mut s = format!("{}\n", i18n::t(Msg::RewindListHeader));
                    for t in turns {
                        s.push_str(&i18n::tr(
                            Msg::CheckpointLine,
                            &[
                                ("id", &t.id.to_string()),
                                ("prompt", &t.prompt),
                                ("n", &t.files.len().to_string()),
                            ],
                        ));
                    }
                    Ok(Some(s))
                }
            }
            Some(id_raw) => {
                let force = parts.next() == Some("force");
                let id: u64 = id_raw
                    .parse()
                    .map_err(|_| anyhow::anyhow!("{}", i18n::t(Msg::UsageRewindTurn)))?;
                match ctx.checkpoints.rewind(id, force) {
                    Ok(restored) => Ok(Some(i18n::tr(
                        Msg::RewindDone,
                        &[
                            ("id", &id.to_string()),
                            ("turns", &restored.turns.len().to_string()),
                            ("written", &restored.written.len().to_string()),
                            ("removed", &restored.removed.len().to_string()),
                        ],
                    ))),
                    Err(RestoreError::Nothing) => Ok(Some(i18n::t(Msg::UndoNothing).into())),
                    Err(err) => Err(anyhow::anyhow!("{err}")),
                }
            }
        },
        "review" => {
            let args = serde_json::json!({"auto": false});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("review_diff")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "review_diff")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "auto_review" => {
            let args = serde_json::json!({"auto": true});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("review_diff")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "review_diff")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "create_patch" => {
            let tests_only = parts.next() == Some("tests");
            let args = serde_json::json!({"tests_only": tests_only});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("create_patch")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "create_patch")])
                    )
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "skills" => {
            let names = list_skills_for_slash(&ctx.profile.root);
            Ok(Some(if names.is_empty() {
                i18n::t(Msg::NoSkills).into()
            } else {
                names.join("\n")
            }))
        }
        "knowledge" => {
            let action = parts.next().unwrap_or("list");
            let args = serde_json::json!({"action": action, "query": parts.next().unwrap_or("")});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("knowledge")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "knowledge")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "agents" => {
            let custom = list_agents_for_slash(&ctx.profile.root);
            let custom_line = if custom.is_empty() {
                i18n::t(Msg::ParenNone).into()
            } else {
                custom.join(", ")
            };
            Ok(Some(i18n::tr(
                Msg::AgentsSlashList,
                &[("custom", &custom_line)],
            )))
        }
        "tasks" => {
            let dir = ctx.profile.root.join(".haratsan").join("tasks");
            if !dir.is_dir() {
                return Ok(Some(i18n::t(Msg::NoTasks).into()));
            }
            let mut ids = Vec::new();
            for e in fs::read_dir(dir)? {
                let e = e?;
                ids.push(e.file_name().to_string_lossy().into_owned());
            }
            ids.sort();
            Ok(Some(ids.join("\n")))
        }
        "fork" => {
            let prompt = cmd.strip_prefix("fork").unwrap_or("").trim();
            if prompt.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageFork).into()));
            }
            let args = serde_json::json!({"agent": "explore", "task": prompt});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("run_agent")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "run_agent")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "graph" => {
            let name = parts.next().unwrap_or("");
            if name.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageGraph).into()));
            }
            let args = serde_json::json!({"name": name});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("graph_lookup")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "graph_lookup")])
                    )
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "duplicates" => {
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("find_duplicates")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "find_duplicates")])
                    )
                })?
                .execute(ctx, &serde_json::json!({}))?;
            Ok(Some(out))
        }
        "test_run" => {
            let filter = parts.next().unwrap_or("");
            let cmd = if filter.is_empty() {
                ctx.profile.test_command.clone()
            } else {
                format!("{} {filter}", ctx.profile.test_command)
            };
            let args = serde_json::json!({"command": cmd});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("run_shell_command")
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "{}",
                        i18n::tr(Msg::ToolMissing, &[("name", "run_shell_command")])
                    )
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "stats" => Ok(Some(render_stats(ctx))),
        "usage" => {
            let _ = ctx.audit.persist(&ctx.profile.root);
            Ok(Some(i18n::tr(
                Msg::UsageSlashAudit,
                &[
                    (
                        "audit",
                        &audit_summary(&ctx.profile.root, &ctx.audit.summary()),
                    ),
                    ("n", &ctx.checkpoints.list().len().to_string()),
                ],
            )))
        }
        "schedule" => Ok(Some(schedule_help(ctx))),
        "workflow" => {
            let sub = parts.next().unwrap_or("list");
            match sub {
                "list" | "" => Ok(Some(list_workflows(ctx)?)),
                "run" => {
                    let name = parts.next().unwrap_or("");
                    if name.is_empty() {
                        return Ok(Some(i18n::t(Msg::UsageWorkflowRun).into()));
                    }
                    let dry = parts.any(|p| p == "--dry-run" || p == "dry-run");
                    let path = haratsan_workflows::resolve_workflow(name);
                    let root = ctx.profile.root.clone();
                    let result = haratsan_workflows::run_workflow(&root, &path, dry, |prompt| {
                        Ok(haratsan_agent::run_one_shot(
                            ctx,
                            prompt,
                            haratsan_agent::RunOneShotOpts::resume(false),
                        )?
                        .final_text)
                    })?;
                    Ok(Some(i18n::tr(
                        Msg::WorkflowRunResult,
                        &[
                            ("name", &result.name),
                            ("ok", &result.steps_ok.to_string()),
                            ("fail", &result.steps_failed.to_string()),
                            ("log", &result.log),
                        ],
                    )))
                }
                other => Ok(Some(i18n::tr(Msg::UsageWorkflow, &[("sub", other)]))),
            }
        }
        "information" => Ok(Some(i18n::tr(
            Msg::AgentInfo,
            &[
                ("root", &ctx.profile.root.display().to_string()),
                ("lang", ctx.profile.language.as_str()),
                ("mode", ctx.mode.as_str()),
                ("n", &ctx.checkpoints.list().len().to_string()),
            ],
        ))),
        "init" => Ok(Some(run_init(ctx)?)),
        "doctor" => Ok(Some(run_doctor(ctx)?)),
        "mic" => Ok(Some(i18n::t(Msg::MicNeedTui).into())),
        "test_ui" => Ok(Some(run_ui(ctx, parts.next())?)),
        "providers" => Ok(Some(run_providers()?)),
        "workspace" => {
            let sub = parts.next().unwrap_or("list");
            match sub {
                "list" => Ok(Some(list_workspaces())),
                "create" => {
                    let name = parts.next().unwrap_or("ws");
                    Ok(Some(create_workspace(name)?))
                }
                "delete" => {
                    let name = parts
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("{}", i18n::t(Msg::UsageWorkspaceDelete)))?;
                    Ok(Some(delete_workspace(name)?))
                }
                _ => Ok(Some(i18n::t(Msg::UsageWorkspace).into())),
            }
        }
        "tools" => {
            let specs = haratsan_agent::tools::default_registry(ctx).specs();
            let mut names: Vec<_> = specs.into_iter().map(|s| s.name).collect();
            names.sort();
            Ok(Some(names.join("\n")))
        }
        _ => Ok(None),
    }
}

fn handle_git(ctx: &mut AgentContext, cmd: &str) -> Result<Option<String>> {
    if cmd.is_empty() {
        return Ok(Some(i18n::t(Msg::UsageGit).into()));
    }
    let mut parts = cmd.split_whitespace();
    let name = parts.next().unwrap_or("");
    match name {
        "commit" => {
            let message = cmd.strip_prefix("commit").unwrap_or("").trim();
            if message.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageCommit).into()));
            }
            let args = serde_json::json!({"message": message});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("git_commit")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "git_commit")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "push" => {
            let args = serde_json::json!({});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("git_push")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "git_push")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "pull" => {
            let args = serde_json::json!({});
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("git_pull")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "git_pull")]))
                })?
                .execute(ctx, &args)?;
            Ok(Some(out))
        }
        "status" => {
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("git_status")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "git_status")]))
                })?
                .execute(ctx, &serde_json::json!({}))?;
            Ok(Some(out))
        }
        "log" => {
            let out = haratsan_agent::tools::default_registry(ctx)
                .get("git_log")
                .ok_or_else(|| {
                    anyhow::anyhow!("{}", i18n::tr(Msg::ToolMissing, &[("name", "git_log")]))
                })?
                .execute(ctx, &serde_json::json!({}))?;
            Ok(Some(out))
        }
        "stash" => {
            let action = parts.next().unwrap_or("list");
            let args = serde_json::json!({"action": action});
            Ok(Some(exec_tool(ctx, "git_stash", args)?))
        }
        "merge" => {
            let branch = parts.next().unwrap_or("");
            if branch.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageMerge).into()));
            }
            Ok(Some(exec_tool(
                ctx,
                "git_merge",
                serde_json::json!({"branch": branch}),
            )?))
        }
        "rebase" => {
            let target = parts.next();
            let args = if let Some(t) = target {
                serde_json::json!({"target": t})
            } else {
                serde_json::json!({})
            };
            Ok(Some(exec_tool(ctx, "git_rebase", args)?))
        }
        "squash" => {
            let message = cmd.strip_prefix("squash").unwrap_or("").trim();
            let args = if message.is_empty() {
                serde_json::json!({})
            } else {
                serde_json::json!({"message": message})
            };
            Ok(Some(exec_tool(ctx, "git_squash", args)?))
        }
        "cherry_pick" => {
            let commit = parts.next().unwrap_or("");
            if commit.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageCherryPick).into()));
            }
            Ok(Some(exec_tool(
                ctx,
                "git_cherry_pick",
                serde_json::json!({"commit": commit}),
            )?))
        }
        "revert" => {
            let commit = parts.next().unwrap_or("");
            if commit.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageRevert).into()));
            }
            Ok(Some(exec_tool(
                ctx,
                "git_revert",
                serde_json::json!({"commit": commit}),
            )?))
        }
        "restore" => {
            let path = cmd.strip_prefix("restore").unwrap_or("").trim();
            if path.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageRestore).into()));
            }
            let staged = path.ends_with(" --staged");
            let path = path.trim_end_matches(" --staged").trim();
            Ok(Some(exec_tool(
                ctx,
                "git_restore",
                serde_json::json!({"path": path, "staged": staged}),
            )?))
        }
        "init" => Ok(Some(exec_tool(ctx, "git_init", serde_json::json!({}))?)),
        "bisect" => {
            let action = parts.next().unwrap_or("");
            if action.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageBisect).into()));
            }
            let rest = parts.collect::<Vec<_>>().join(" ");
            let mut args = serde_json::json!({"action": action});
            if !rest.is_empty() {
                if action == "run" {
                    args["cmd"] = serde_json::Value::String(rest);
                } else {
                    args["rev"] = serde_json::Value::String(rest);
                }
            }
            Ok(Some(exec_tool(ctx, "git_bisect", args)?))
        }
        "amend" => {
            let message = cmd.strip_prefix("amend").unwrap_or("").trim();
            let message = if message.is_empty() {
                "amend".to_string()
            } else {
                message.to_string()
            };
            Ok(Some(exec_tool(
                ctx,
                "git_commit",
                serde_json::json!({"message": message, "amend": true}),
            )?))
        }
        "show" => {
            let reference = parts.next().unwrap_or("HEAD");
            Ok(Some(exec_tool(
                ctx,
                "git_show",
                serde_json::json!({"ref": reference}),
            )?))
        }
        "add" => {
            let paths = cmd.strip_prefix("add").unwrap_or("").trim();
            if paths.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageAdd).into()));
            }
            Ok(Some(exec_tool(
                ctx,
                "git_add",
                serde_json::json!({"paths": paths}),
            )?))
        }
        "branch" => {
            let first = parts.next().unwrap_or("");
            let (create, name) = if first == "-b" {
                (true, parts.next().unwrap_or(""))
            } else {
                (false, first)
            };
            if name.is_empty() {
                return Ok(Some(i18n::t(Msg::UsageCheckoutBranch).into()));
            }
            Ok(Some(exec_tool(
                ctx,
                "git_checkout",
                serde_json::json!({"branch": name, "create": create}),
            )?))
        }
        "diff" => {
            let base = parts.next();
            let args = if let Some(b) = base {
                serde_json::json!({"base": b})
            } else {
                serde_json::json!({})
            };
            if haratsan_agent::tools::default_registry(ctx)
                .get("git_diff")
                .is_some()
            {
                Ok(Some(exec_tool(ctx, "git_diff", args)?))
            } else {
                Ok(Some(i18n::t(Msg::GitDiffUnavailable).into()))
            }
        }
        _ => Ok(Some(i18n::t(Msg::UsageGit).into())),
    }
}

fn audit_summary(root: &Path, fallback: &str) -> String {
    let rows = haratsan_core::db::audit_list(root).unwrap_or_default();
    if rows.is_empty() {
        return fallback.to_string();
    }
    let mut lines = vec![haratsan_core::i18n::tr(
        Msg::AuditHeader,
        &[("n", &rows.len().to_string())],
    )];
    for e in rows.iter().rev().take(12) {
        lines.push(format!("- {} {} -> {}", e.tool, e.target, e.result));
    }
    lines.join("\n")
}

fn render_stats(ctx: &AgentContext) -> String {
    let turns = ctx.checkpoints.list().len();
    i18n::tr(
        Msg::StatsReport,
        &[
            ("mode", ctx.mode.as_str()),
            ("plan", &ctx.plan.enabled().to_string()),
            ("pending", &ctx.pending.len().to_string()),
            ("turns", &turns.to_string()),
            (
                "audit",
                &audit_summary(&ctx.profile.root, &ctx.audit.summary()),
            ),
        ],
    )
}

fn schedule_help(ctx: &AgentContext) -> String {
    let dir = haratsan_home().join("schedules");
    let _ = fs::create_dir_all(&dir);
    let mut lines = vec![
        i18n::t(Msg::ScheduleHelpDrop).into(),
        i18n::t(Msg::ScheduleHelpExample).into(),
        i18n::tr(
            Msg::ScheduleDirLabel,
            &[("path", &dir.display().to_string())],
        ),
    ];
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            lines.push(i18n::tr(
                Msg::ScheduleListEntry,
                &[("name", &e.file_name().to_string_lossy())],
            ));
        }
    }
    let _ = ctx;
    lines.join("\n")
}

fn list_workflows(_ctx: &AgentContext) -> Result<String> {
    let dir = haratsan_workflows::workflows_dir();
    let _ = fs::create_dir_all(&dir);
    let mut names = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(if names.is_empty() {
        i18n::tr(Msg::NoWorkflowsIn, &[("dir", &dir.display().to_string())])
    } else {
        i18n::tr(
            Msg::WorkflowsInDir,
            &[
                ("dir", &dir.display().to_string()),
                ("list", &names.join("\n")),
            ],
        )
    })
}

fn run_doctor(ctx: &AgentContext) -> Result<String> {
    let report = haratsan_pipeline::doctor::run_doctor(&ctx.profile.root)?;
    let mut out = report.render_text();
    for (name, ok, detail) in haratsan_mic::doctor_lines() {
        out.push_str(&format!(
            "- {} {}: {}\n",
            if ok {
                i18n::t(Msg::DoctorOk)
            } else {
                i18n::t(Msg::DoctorFail)
            },
            name,
            detail
        ));
    }
    out.push_str(i18n::t(Msg::SysSectionBuild));
    out.push('\n');
    out.push_str(&format!(
        "  {:<17}: {}\n",
        i18n::t(Msg::SysLabelVersion),
        env!("CARGO_PKG_VERSION")
    ));
    Ok(out)
}

fn run_ui(ctx: &AgentContext, sub: Option<&str>) -> Result<String> {
    match sub {
        Some("init") => {
            if ctx.dry_run {
                return Ok(i18n::t(Msg::SecurityDryRunHint).into());
            }
            let root = &ctx.profile.root;
            haratsan_lang::adapter::scaffold_playwright(root)?;
            let config_path = root.join("playwright.config.ts");
            let e2e = root.join("e2e");
            Ok(format!(
                "{} {}\n{}: {}\n{}: {}",
                i18n::t(Msg::PlaywrightInit),
                root.display(),
                i18n::t(Msg::ConfigLabel),
                config_path.display(),
                i18n::t(Msg::TestsLabel),
                e2e.display(),
            ))
        }
        Some("doctor") => {
            let report = haratsan_pipeline::doctor::run_ui_doctor(&ctx.profile.root)?;
            Ok(report.render_text())
        }
        _ => Ok(i18n::t(Msg::UsageUi).into()),
    }
}

fn run_providers() -> Result<String> {
    let config = Config::load()?;
    let llm = &config.llm;
    if llm.providers.is_empty() {
        return Ok(i18n::t(Msg::ProvidersNone).into());
    }
    let active = llm.active_provider_id.as_str();
    let mut lines = Vec::new();
    for p in &llm.providers {
        let mark = if p.id == active { " *" } else { "" };
        lines.push(i18n::tr(
            Msg::ProvidersLine,
            &[
                ("id", &p.id),
                ("kind", &p.kind),
                ("url", &p.base_url),
                ("mark", mark),
            ],
        ));
    }
    Ok(lines.join("\n"))
}

fn run_init(ctx: &AgentContext) -> Result<String> {
    let root = &ctx.profile.root;
    let haratsan = root.join(".haratsan");
    fs::create_dir_all(haratsan.join("skills"))?;
    fs::create_dir_all(haratsan.join("knowledge"))?;
    fs::create_dir_all(haratsan.join("agents"))?;
    fs::create_dir_all(haratsan.join("tasks"))?;

    seed_contrib_skills(root, &haratsan.join("skills"));
    let agents = root.join("AGENTS.md");
    if !agents.exists() {
        fs::write(
            &agents,
            "# AGENTS\n\nDescribe project conventions for coding agents here.\n",
        )?;
    }
    let mem = haratsan.join("MEMORY.md");
    if !mem.exists() {
        fs::write(&mem, "# Memory\n\n")?;
    }
    Ok(i18n::tr(
        Msg::InitHaratsanDone,
        &[("root", &root.display().to_string())],
    ))
}

fn seed_contrib_skills(root: &Path, dest: &Path) {
    let candidates = [
        root.join("contrib").join("skills"),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("contrib")
            .join("skills"),
    ];
    for src_root in candidates {
        if !src_root.is_dir() {
            continue;
        }
        let Ok(entries) = fs::read_dir(&src_root) else {
            continue;
        };
        for ent in entries.flatten() {
            let skill_dir = ent.path();
            if !skill_dir.is_dir() {
                continue;
            }
            let skill_md = skill_dir.join("SKILL.md");
            if !skill_md.is_file() {
                continue;
            }
            let name = skill_dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if name.is_empty() {
                continue;
            }
            let out = dest.join(name);
            if out.join("SKILL.md").is_file() {
                continue;
            }
            let _ = fs::create_dir_all(&out);
            let _ = fs::copy(&skill_md, out.join("SKILL.md"));
        }
        break;
    }
}

fn workspaces_dir() -> std::path::PathBuf {
    haratsan_home().join("workspaces")
}

fn list_workspaces() -> String {
    let dir = workspaces_dir();
    let _ = fs::create_dir_all(&dir);
    let mut names = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    if names.is_empty() {
        i18n::t(Msg::NoWorkspaces).into()
    } else {
        names.join("\n")
    }
}

fn create_workspace(name: &str) -> Result<String> {
    if name.contains('/') || name.contains("..") {
        bail!("{}", i18n::t(Msg::ErrInvalidWorkspaceName));
    }
    let path = workspaces_dir().join(name);
    fs::create_dir_all(&path)?;
    Ok(i18n::tr(
        Msg::WorkspaceCreatedPath,
        &[("path", &path.display().to_string())],
    ))
}

fn delete_workspace(name: &str) -> Result<String> {
    if name.contains('/') || name.contains("..") {
        bail!("{}", i18n::t(Msg::ErrInvalidWorkspaceName));
    }
    let path = workspaces_dir().join(name);
    if path.is_dir() {
        fs::remove_dir_all(&path)?;
        Ok(i18n::tr(Msg::WorkspaceDeletedName, &[("name", name)]))
    } else {
        Ok(i18n::tr(Msg::WorkspaceMissing, &[("name", name)]))
    }
}
