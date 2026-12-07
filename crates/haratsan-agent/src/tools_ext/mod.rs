pub(crate) mod build;
mod forge;
mod git_extra;
pub(crate) mod mcp;
mod review;
pub(crate) mod skills;
mod ssh;
mod web;

use crate::AgentContext;
use crate::tools::{Tool, ToolKind, ToolPack, packs};
use serde_json::Value;
use std::sync::Arc;

pub fn register_extra(tools: &mut Vec<Arc<dyn Tool>>, ctx: &AgentContext, packs: &[ToolPack]) {
    if packs::has_pack(packs, ToolPack::Web) {
        tools.push(Arc::new(web::FetchUrl));
        tools.push(Arc::new(web::Browse));
        tools.push(Arc::new(web::WebSearch));
    }
    if packs::has_pack(packs, ToolPack::Core) {
        tools.push(Arc::new(shell_stream::RunShellCommand));
    }
    if packs::has_pack(packs, ToolPack::Build) {
        tools.push(Arc::new(build::BuildProject));
    }
    if packs::has_pack(packs, ToolPack::GitRead) {
        tools.push(Arc::new(git_extra::GitLog));
        tools.push(Arc::new(git_extra::GitShow));
    }
    if packs::has_pack(packs, ToolPack::GitWrite) {
        tools.push(Arc::new(git_extra::GitAdd));
        tools.push(Arc::new(git_extra::GitCommit));
        tools.push(Arc::new(git_extra::GitPush));
        tools.push(Arc::new(git_extra::GitPull));
        tools.push(Arc::new(git_extra::GitFetch));
        tools.push(Arc::new(git_extra::GitStash));
        tools.push(Arc::new(git_extra::GitBranchCreate));
        tools.push(Arc::new(git_extra::GitMerge));
        tools.push(Arc::new(git_extra::GitRebase));
        tools.push(Arc::new(git_extra::GitSquash));
        tools.push(Arc::new(git_extra::GitCherryPick));
        tools.push(Arc::new(git_extra::GitRevert));
        tools.push(Arc::new(git_extra::GitRestore));
        tools.push(Arc::new(git_extra::GitInit));
        tools.push(Arc::new(git_extra::GitBisect));
        tools.push(Arc::new(git_extra::GitAbort));
    }
    if packs::has_pack(packs, ToolPack::Forge) {
        tools.push(Arc::new(forge::CreatePullRequest));
        tools.push(Arc::new(forge::ListPullRequests));
        tools.push(Arc::new(forge::CreateIssue));
        tools.push(Arc::new(forge::CommentIssue));
        tools.push(Arc::new(forge::CloseIssue));
    }
    if packs::has_pack(packs, ToolPack::Review) {
        tools.push(Arc::new(review::CreatePatch));
        tools.push(Arc::new(review::ReviewDiff));
    }
    if packs::has_pack(packs, ToolPack::Skills) {
        tools.push(Arc::new(skills::UseSkill));
        tools.push(Arc::new(skills::Knowledge));
        tools.push(Arc::new(skills::SaveMemory));
        tools.push(Arc::new(skills::RunAgent));
        tools.push(Arc::new(skills::ContinueAgent));
        tools.push(Arc::new(skills::WriteDocument));
        tools.push(Arc::new(skills::ListSkills));
    }
    if packs::has_pack(packs, ToolPack::Ssh) {
        tools.push(Arc::new(ssh::UseSsh));
        tools.push(Arc::new(ssh::SshLogin));
        tools.push(Arc::new(ssh::SshCopy));
        tools.push(Arc::new(ssh::SshLogout));
        tools.push(Arc::new(ssh::SftpUpload));
        tools.push(Arc::new(ssh::SftpDownload));
    }
    if packs::has_pack(packs, ToolPack::Analysis) {
        tools.push(Arc::new(analysis_extra::Duplicates));
        tools.push(Arc::new(analysis_extra::Infill));
    }
    if packs::has_pack(packs, ToolPack::Mcp) && ctx.config.mcp.enabled {
        for t in mcp::dynamic_tools(ctx) {
            tools.push(t);
        }
    }
}

pub fn git_stage_enabled(ctx: &AgentContext) -> bool {
    ctx.config.git.auto_stage
}

pub fn git_add(ctx: &AgentContext, rel: &str) -> anyhow::Result<()> {
    haratsan_fs::git_add(&ctx.profile.root, rel)
}

mod shell_stream {
    use super::*;
    use crate::tools::{arg_str, arg_str_opt, truncate};
    use anyhow::{Result, bail};
    use serde_json::json;

    pub struct RunShellCommand;
    impl Tool for RunShellCommand {
        fn name(&self) -> &str {
            "run_shell_command"
        }
        fn description(&self) -> &str {
            "Run a shell command in the workspace (streamed to audit; capped output)"
        }
        fn parameters(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "command": {"type": "string"},
                    "cwd": {"type": "string"},
                    "timeout_seconds": {"type": "integer"}
                },
                "required": ["command"]
            })
        }
        fn kind(&self) -> ToolKind {
            ToolKind::Shell
        }
        fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
            let command = arg_str(args, "command")?;
            if command.trim().is_empty() {
                bail!("empty command");
            }
            let cwd = arg_str_opt(args, "cwd").unwrap_or_else(|| ".".into());
            let timeout = args
                .get("timeout_seconds")
                .and_then(|v| v.as_u64())
                .unwrap_or(120);
            if ctx.dry_run {
                ctx.audit.record("run_shell_command", &command, "dry_run");
                return Ok(format!("dry-run: {command}"));
            }
            let out = haratsan_shell::run_shell(&ctx.profile.root, &command, &cwd, timeout)?;
            let summary = format!(
                "cmd: {command}\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
                out.status,
                truncate(&out.stdout, 12_000),
                truncate(&out.stderr, 4_000)
            );
            ctx.audit
                .record("run_shell_command", &command, &format!("{}", out.status));
            Ok(summary)
        }
    }
}

mod analysis_extra {
    use super::*;
    use crate::tools::{arg_str, arg_str_opt, truncate};
    use anyhow::Result;
    use serde_json::json;

    pub struct Duplicates;
    impl Tool for Duplicates {
        fn name(&self) -> &str {
            "find_duplicates"
        }
        fn description(&self) -> &str {
            "Find duplicate file contents (by hash) under the project"
        }
        fn parameters(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "path": {"type": "string"},
                    "max": {"type": "integer"}
                }
            })
        }
        fn kind(&self) -> ToolKind {
            ToolKind::ReadOnly
        }
        fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
            let rel = arg_str_opt(args, "path").unwrap_or_else(|| ".".into());
            let max = args.get("max").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            let start = ctx.profile.root.join(&rel);
            let out = haratsan_analysis::find_duplicate_files(&start, max);
            let groups = out.lines().filter(|l| l.starts_with("duplicates")).count();
            ctx.audit
                .record("find_duplicates", &rel, &format!("{groups} groups"));
            Ok(out)
        }
    }

    pub struct Infill;
    impl Tool for Infill {
        fn name(&self) -> &str {
            "infill"
        }
        fn description(&self) -> &str {
            "Fill-in-the-middle: complete between prefix and suffix using the LLM"
        }
        fn parameters(&self) -> Value {
            json!({
                "type": "object",
                "properties": {
                    "prefix": {"type": "string"},
                    "suffix": {"type": "string"},
                    "path": {"type": "string"}
                },
                "required": ["prefix", "suffix"]
            })
        }
        fn kind(&self) -> ToolKind {
            ToolKind::ReadOnly
        }
        fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
            let prefix = arg_str(args, "prefix")?;
            let suffix = arg_str(args, "suffix")?;
            let path = arg_str_opt(args, "path").unwrap_or_default();
            let prompt = haratsan_analysis::infill_prompt(&prefix, &suffix, &path);
            let out = ctx.llm.complete(
                "You are a code infill engine. Output only the missing middle fragment.",
                &prompt,
            )?;
            ctx.audit.record("infill", &path, "ok");
            Ok(truncate(&out, 16_000))
        }
    }
}
