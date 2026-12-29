use haratsan_core::i18n::{self, Msg};

pub const SLASH_CMDS: &[&str] = &[
    "help",
    "mode",
    "plan_mode",
    "permissions",
    "pending",
    "compact",
    "undo",
    "redo",
    "rewind",
    "mcp",
    "build",
    "shell",
    "fetch",
    "browse",
    "web_search",
    "status",
    "log",
    "commit",
    "push",
    "pull",
    "stash",
    "merge",
    "rebase",
    "squash",
    "cherry_pick",
    "revert",
    "restore",
    "init_repo",
    "bisect",
    "amend",
    "show",
    "add",
    "information",
    "verbosity",
    "review",
    "auto_review",
    "create_patch",
    "skills",
    "knowledge",
    "agents",
    "tasks",
    "fork",
    "graph",
    "duplicates",
    "developer",
    "committer",
    "test",
    "stats",
    "usage",
    "schedule",
    "workflows",
    "workflow",
    "init",
    "doctor",
    "ui",
    "models",
    "providers",
    "workspace",
    "tools",
    "scan",
    "plan",
    "tests",
    "run",
    "clear",
    "audit",
    "exit",
    "grep",
    "symbol",
    "refs",
    "search",
    "index",
    "map",
    "list_files",
    "show_file",
    "modify_file",
    "convert",
    "move_file",
    "delete_file",
    "create_directory",
    "move_directory",
    "delete_directory",
    "manual",
    "recent",
    "session",
    "tab",
    "prune",
    "diff",
    "branch",
    "propose_plan",
    "security",
    "model",
    "wiki",
    "version",
    "update",
    "btw",
    "find",
    "voice",
];

pub fn slash_desc(cmd: &str) -> &'static str {
    match cmd {
        "help" => i18n::t(Msg::SlashHelp),
        "mode" => i18n::t(Msg::SlashMode),
        "permissions" => i18n::t(Msg::SlashPermissions),
        "compact" => i18n::t(Msg::SlashCompact),
        "undo" => i18n::t(Msg::SlashUndo),
        "redo" => i18n::t(Msg::SlashRedo),
        "rewind" => i18n::t(Msg::SlashRewind),
        "scan" => i18n::t(Msg::SlashScan),
        "plan" => i18n::t(Msg::SlashPlan),
        "run" => i18n::t(Msg::SlashRun),
        "clear" => i18n::t(Msg::SlashClear),
        "audit" => i18n::t(Msg::SlashAudit),
        "exit" => i18n::t(Msg::SlashExit),
        "grep" => i18n::t(Msg::SlashGrep),
        "symbol" => i18n::t(Msg::SlashSymbol),
        "refs" => i18n::t(Msg::SlashRefs),
        "search" => i18n::t(Msg::SlashSearch),
        "index" => i18n::t(Msg::SlashIndex),
        "map" => i18n::t(Msg::SlashMap),
        "list_files" => i18n::t(Msg::SlashListFiles),
        "show_file" => i18n::t(Msg::SlashShowFile),
        "convert" => i18n::t(Msg::SlashConvert),
        "move_file" => i18n::t(Msg::SlashMoveFile),
        "delete_file" => i18n::t(Msg::SlashDeleteFile),
        "create_directory" => i18n::t(Msg::SlashCreateDirectory),
        "move_directory" => i18n::t(Msg::SlashMoveDirectory),
        "delete_directory" => i18n::t(Msg::SlashDeleteDirectory),
        "manual" => i18n::t(Msg::SlashManual),
        "recent" => i18n::t(Msg::SlashRecent),
        "session" => i18n::t(Msg::SlashSession),
        "prune" => i18n::t(Msg::SlashPrune),
        "diff" => i18n::t(Msg::SlashDiff),
        "branch" => i18n::t(Msg::SlashBranch),
        "propose_plan" => i18n::t(Msg::SlashProposePlan),
        "security" => i18n::t(Msg::SlashSecurity),
        "model" => i18n::t(Msg::SlashModel),
        "wiki" => i18n::t(Msg::SlashWiki),
        "tests" => i18n::t(Msg::SlashTests),
        "init" => i18n::t(Msg::SlashInit),
        "doctor" => i18n::t(Msg::SlashDoctor),
        "ui" => i18n::t(Msg::SlashUi),
        "models" => i18n::t(Msg::SlashModels),
        "providers" => i18n::t(Msg::SlashProviders),
        "tools" => i18n::t(Msg::SlashTools),
        "workspace" => i18n::t(Msg::SlashWorkspace),
        "stats" => i18n::t(Msg::SlashStats),
        "graph" => i18n::t(Msg::SlashGraph),
        "duplicates" => i18n::t(Msg::SlashDuplicates),
        "plan_mode" => i18n::t(Msg::SlashPlanMode),
        "pending" => i18n::t(Msg::SlashPending),
        "version" => i18n::t(Msg::SlashVersion),
        "update" => i18n::t(Msg::SlashUpdate),
        "btw" => i18n::t(Msg::SlashBtw),
        "find" => i18n::t(Msg::SlashFind),
        "voice" => i18n::t(Msg::SlashVoice),
        "mcp" => i18n::t(Msg::SlashMcp),
        "build" => i18n::t(Msg::SlashBuild),
        "shell" => i18n::t(Msg::SlashShell),
        "fetch" => i18n::t(Msg::SlashFetch),
        "browse" => i18n::t(Msg::SlashBrowse),
        "web_search" => i18n::t(Msg::SlashWebSearch),
        "status" => i18n::t(Msg::SlashStatus),
        "log" => i18n::t(Msg::SlashLog),
        "commit" => i18n::t(Msg::SlashCommit),
        "push" => i18n::t(Msg::SlashPush),
        "pull" => i18n::t(Msg::SlashPull),
        "stash" => i18n::t(Msg::SlashStash),
        "merge" => i18n::t(Msg::SlashMerge),
        "rebase" => i18n::t(Msg::SlashRebase),
        "squash" => i18n::t(Msg::SlashSquash),
        "cherry_pick" => i18n::t(Msg::SlashCherryPick),
        "revert" => i18n::t(Msg::SlashRevert),
        "restore" => i18n::t(Msg::SlashRestore),
        "init_repo" => i18n::t(Msg::SlashInitRepo),
        "bisect" => i18n::t(Msg::SlashBisect),
        "amend" => i18n::t(Msg::SlashAmend),
        "show" => i18n::t(Msg::SlashShow),
        "add" => i18n::t(Msg::SlashAdd),
        "information" => i18n::t(Msg::SlashInformation),
        "verbosity" => i18n::t(Msg::SlashVerbosity),
        "review" => i18n::t(Msg::SlashReview),
        "auto_review" => i18n::t(Msg::SlashAutoReview),
        "create_patch" => i18n::t(Msg::SlashCreatePatch),
        "skills" => i18n::t(Msg::SlashSkills),
        "knowledge" => i18n::t(Msg::SlashKnowledge),
        "agents" => i18n::t(Msg::SlashAgents),
        "tasks" => i18n::t(Msg::SlashTasks),
        "fork" => i18n::t(Msg::SlashFork),
        "developer" => i18n::t(Msg::SlashDeveloper),
        "committer" => i18n::t(Msg::SlashCommitter),
        "test" => i18n::t(Msg::SlashTest),
        "usage" => i18n::t(Msg::SlashUsage),
        "schedule" => i18n::t(Msg::SlashSchedule),
        "workflows" => i18n::t(Msg::SlashWorkflows),
        "workflow" => i18n::t(Msg::SlashWorkflow),
        "modify_file" => i18n::t(Msg::SlashModifyFile),
        "tab" => i18n::t(Msg::SlashTab),
        _ => "",
    }
}

pub fn slash_args(cmd: &str) -> Option<Vec<(&'static str, &'static str)>> {
    Some(match cmd {
        "mode" => vec![("coding", "coding"), ("tests", "tests")],
        "permissions" => vec![
            ("auto", i18n::t(Msg::ArgAutoApprove)),
            ("prompt", i18n::t(Msg::ArgAskYn)),
            ("readonly", i18n::t(Msg::ArgDenyWrites)),
            ("dry-run", i18n::t(Msg::ArgNoWrites)),
            ("show", i18n::t(Msg::ArgCurrent)),
        ],
        "plan_mode" => vec![
            ("on", i18n::t(Msg::ArgEnable)),
            ("off", i18n::t(Msg::ArgDisable)),
            ("toggle", i18n::t(Msg::ArgFlip)),
            ("approve", i18n::t(Msg::ArgAcceptPlan)),
            ("reject", i18n::t(Msg::ArgRejectPlan)),
        ],
        "plan" | "propose_plan" | "tests" => vec![
            ("unit", "unit"),
            ("integration", "integration"),
            ("ui", "ui"),
            ("contract", "contract"),
            ("all", i18n::t(Msg::ArgAllKinds)),
        ],
        "pending" => vec![
            ("list", i18n::t(Msg::ArgQueue)),
            ("clear", i18n::t(Msg::ArgClearQueue)),
            ("delete", i18n::t(Msg::ArgDeleteN)),
        ],
        "stash" => vec![
            ("push", "stash push"),
            ("pop", "stash pop"),
            ("list", "stash list"),
        ],
        "wiki" => vec![
            ("sync", i18n::t(Msg::ArgDownload)),
            ("analyze", i18n::t(Msg::ArgAnalyzeCache)),
            ("run", i18n::t(Msg::ArgSyncAnalyze)),
            ("status", i18n::t(Msg::ArgStatus)),
            ("drift", i18n::t(Msg::WikiDriftHeader)),
            ("update", i18n::t(Msg::WikiUpdateWorking)),
            ("help", i18n::t(Msg::ArgUsage)),
            ("ui", i18n::t(Msg::ArgStatus)),
        ],
        "security" => vec![
            ("deep", "deep scan"),
            ("sarif", "SARIF"),
            ("github", "GitHub annotations"),
        ],
        "workspace" => vec![
            ("list", i18n::t(Msg::ArgList)),
            ("create", i18n::t(Msg::ArgCreateName)),
            ("delete", i18n::t(Msg::ArgDeleteName)),
        ],
        "verbosity" => vec![("show", "show"), ("info", "info"), ("debug", "debug")],
        "undo" | "redo" => vec![("force", i18n::t(Msg::ArgForceUndo))],
        "update" => vec![
            ("check", i18n::t(Msg::SlashVersion)),
            ("force", "reinstall latest"),
        ],
        "ui" => vec![
            ("init", "Playwright scaffold"),
            ("doctor", i18n::t(Msg::SlashDoctor)),
        ],
        "voice" => vec![
            ("on", i18n::t(Msg::ArgEnable)),
            ("off", i18n::t(Msg::ArgDisable)),
            ("status", i18n::t(Msg::ArgVoiceStatus)),
            ("devices", i18n::t(Msg::ArgDevices)),
        ],
        _ => return None,
    })
}

pub fn slash_arg_needs_more(cmd: &str, arg: &str) -> bool {
    matches!(
        (cmd, arg),
        ("wiki", "sync" | "run") | ("workspace", "create" | "delete") | ("pending", "delete")
    )
}

pub fn slash_cmd_name(text: &str) -> Option<&str> {
    let t = text.strip_prefix('/')?;
    let cmd = t.split_whitespace().next().unwrap_or("");
    if cmd.is_empty() { None } else { Some(cmd) }
}

pub fn slash_arg_query(text: &str) -> Option<(&str, &str)> {
    let t = text.strip_prefix('/')?;
    let (cmd, rest) = t.split_once(char::is_whitespace)?;
    if cmd.is_empty() || slash_args(cmd).is_none() {
        return None;
    }
    let rest = rest.trim_start();
    if rest.split_whitespace().nth(1).is_some() {
        return None;
    }
    let prefix = rest.split_whitespace().next().unwrap_or("");
    Some((cmd, prefix))
}

pub fn slash_args_filtered(cmd: &str, prefix: &str) -> Vec<(&'static str, &'static str)> {
    let Some(args) = slash_args(cmd) else {
        return Vec::new();
    };
    let p = prefix.to_ascii_lowercase();
    args.iter()
        .copied()
        .filter(|(v, _)| p.is_empty() || v.starts_with(&p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{SLASH_CMDS, slash_arg_query, slash_args, slash_args_filtered, slash_desc};

    #[test]
    fn every_slash_cmd_has_description() {
        for cmd in SLASH_CMDS {
            assert!(
                !slash_desc(cmd).is_empty(),
                "missing slash description for /{cmd}"
            );
        }
    }

    #[test]
    fn slash_filter_prefix() {
        let filtered: Vec<_> = SLASH_CMDS
            .iter()
            .copied()
            .filter(|c| c.starts_with("pl"))
            .collect();
        assert!(filtered.contains(&"plan"));
        assert!(filtered.contains(&"plan_mode"));
    }

    #[test]
    fn slash_args_mode_and_permissions() {
        assert!(slash_args("mode").is_some());
        assert!(slash_args("permissions").is_some());
        assert!(slash_args("help").is_none());
        let filtered = slash_args_filtered("mode", "t");
        assert_eq!(
            filtered.iter().map(|(v, _)| *v).collect::<Vec<_>>(),
            vec!["tests"]
        );
    }

    #[test]
    fn slash_arg_query_detects_param_palette() {
        assert!(slash_arg_query("/mode").is_none());
        assert_eq!(slash_arg_query("/mode "), Some(("mode", "")));
        assert_eq!(slash_arg_query("/mode co"), Some(("mode", "co")));
        assert!(slash_arg_query("/mode coding extra").is_none());
        assert!(slash_arg_query("/grep foo").is_none());
    }
}
