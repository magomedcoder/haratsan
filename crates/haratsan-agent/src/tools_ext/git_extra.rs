use crate::AgentContext;
use crate::tools::{Tool, ToolKind, arg_str, arg_str_opt, truncate};
use anyhow::Result;
use serde_json::{Value, json};

fn platform_root(ctx: &AgentContext) -> &std::path::Path {
    &ctx.profile.root
}

macro_rules! git_ro {
    ($name:ident, $tool:expr, $desc:expr, $build:expr) => {
        pub struct $name;
        impl Tool for $name {
            fn name(&self) -> &str {
                $tool
            }
            fn description(&self) -> &str {
                $desc
            }
            fn parameters(&self) -> Value {
                json!({"type":"object","properties":{"max_chars":{"type":"integer"},"ref":{"type":"string"},"n":{"type":"integer"}}})
            }
            fn kind(&self) -> ToolKind {
                ToolKind::ReadOnly
            }
            fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
                let max = args.get("max_chars").and_then(|v| v.as_u64()).unwrap_or(20_000) as usize;
                let out = ($build)(ctx, args)?;
                ctx.audit.record($tool, ".", "ok");
                Ok(truncate(&out, max))
            }
        }
    };
}

git_ro!(
    GitLog,
    "git_log",
    "git log --oneline",
    |ctx: &AgentContext, args: &Value| {
        let n = args.get("n").and_then(|v| v.as_u64()).unwrap_or(20);
        haratsan_git::log(platform_root(ctx), n)
    }
);

git_ro!(
    GitShow,
    "git_show",
    "git show <ref>",
    |ctx: &AgentContext, args: &Value| {
        let r = arg_str_opt(args, "ref").unwrap_or_else(|| "HEAD".into());
        haratsan_git::show(platform_root(ctx), &r)
    }
);

pub struct GitAdd;
impl Tool for GitAdd {
    fn name(&self) -> &str {
        "git_add"
    }
    fn description(&self) -> &str {
        "git add paths (never commits)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"paths": {"type": "string", "description": "space-separated paths or ." }},
            "required": ["paths"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let paths = arg_str(args, "paths")?;
        if ctx.dry_run {
            return Ok(format!("dry-run: git add {paths}"));
        }
        let path_refs: Vec<&str> = paths.split_whitespace().collect();
        let out = haratsan_git::add(platform_root(ctx), &path_refs)?;
        ctx.audit.record("git_add", &paths, "ok");
        Ok(if out.trim().is_empty() {
            format!("staged: {paths}")
        } else {
            out
        })
    }
}

pub struct GitCommit;
impl Tool for GitCommit {
    fn name(&self) -> &str {
        "git_commit"
    }
    fn description(&self) -> &str {
        "git commit -m (requires explicit message; never auto-commits elsewhere)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "message": {"type": "string"},
                "amend": {"type": "boolean"}
            },
            "required": ["message"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let message = arg_str(args, "message")?;
        let amend = args.get("amend").and_then(|v| v.as_bool()).unwrap_or(false);
        if ctx.dry_run {
            return Ok(format!("dry-run: git commit -m {message:?}"));
        }
        let out = haratsan_git::commit(platform_root(ctx), &message, amend)?;
        ctx.audit.record("git_commit", &message, "ok");
        Ok(out)
    }
}

pub struct GitPush;
impl Tool for GitPush {
    fn name(&self) -> &str {
        "git_push"
    }
    fn description(&self) -> &str {
        "git push"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "remote": {"type": "string"},
                "branch": {"type": "string"},
                "force_with_lease": {"type": "boolean"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let remote = arg_str_opt(args, "remote").unwrap_or_else(|| "origin".into());
        let branch = arg_str_opt(args, "branch");
        let lease = args
            .get("force_with_lease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if ctx.dry_run {
            return Ok(format!("dry-run: git push {remote}"));
        }
        let out = haratsan_git::push(platform_root(ctx), &remote, branch.as_deref(), lease)?;
        ctx.audit.record("git_push", ".", "ok");
        Ok(out)
    }
}

pub struct GitPull;
impl Tool for GitPull {
    fn name(&self) -> &str {
        "git_pull"
    }
    fn description(&self) -> &str {
        "git pull"
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"remote":{"type":"string"},"rebase":{"type":"boolean"}}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let remote = arg_str_opt(args, "remote").unwrap_or_else(|| "origin".into());
        let rebase = args
            .get("rebase")
            .and_then(|v| v.as_bool())
            .unwrap_or(ctx.config.git.auto_rebase);
        if ctx.dry_run {
            return Ok(format!("dry-run: git pull {remote}"));
        }
        let out = haratsan_git::pull(platform_root(ctx), &remote, rebase)?;
        ctx.audit.record("git_pull", &remote, "ok");
        Ok(out)
    }
}

pub struct GitFetch;
impl Tool for GitFetch {
    fn name(&self) -> &str {
        "git_fetch"
    }
    fn description(&self) -> &str {
        "git fetch"
    }
    fn parameters(&self) -> Value {
        json!({"type":"object","properties":{"remote":{"type":"string"}}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let remote = arg_str_opt(args, "remote").unwrap_or_else(|| "origin".into());
        if ctx.dry_run {
            return Ok(format!("dry-run: git fetch {remote}"));
        }
        let out = haratsan_git::fetch(platform_root(ctx), &remote)?;
        ctx.audit.record("git_fetch", &remote, "ok");
        Ok(out)
    }
}

pub struct GitStash;
impl Tool for GitStash {
    fn name(&self) -> &str {
        "git_stash"
    }
    fn description(&self) -> &str {
        "git stash push|pop|list"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "description": "push|pop|list"},
                "message": {"type": "string"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let action = arg_str_opt(args, "action").unwrap_or_else(|| "list".into());
        if ctx.dry_run && action != "list" {
            return Ok(format!("dry-run: git stash {action}"));
        }
        let msg = arg_str_opt(args, "message");
        let out = haratsan_git::stash(platform_root(ctx), &action, msg.as_deref())?;
        ctx.audit.record("git_stash", &action, "ok");
        Ok(out)
    }
}

pub struct GitBranchCreate;
impl Tool for GitBranchCreate {
    fn name(&self) -> &str {
        "git_checkout"
    }
    fn description(&self) -> &str {
        "git checkout / switch (-b to create)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "branch": {"type": "string"},
                "create": {"type": "boolean"}
            },
            "required": ["branch"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let branch = arg_str(args, "branch")?;
        let create = args
            .get("create")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if ctx.dry_run {
            return Ok(format!("dry-run: checkout {branch}"));
        }
        let out = haratsan_git::checkout(platform_root(ctx), &branch, create)?;
        ctx.audit.record("git_checkout", &branch, "ok");
        Ok(out)
    }
}

pub struct GitMerge;
impl Tool for GitMerge {
    fn name(&self) -> &str {
        "git_merge"
    }
    fn description(&self) -> &str {
        "git merge branch into HEAD (--ff-only unless merge_commit)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "branch": {"type": "string"},
                "merge_commit": {"type": "boolean"}
            },
            "required": ["branch"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let branch = arg_str(args, "branch")?;
        let merge_commit = args
            .get("merge_commit")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if ctx.dry_run {
            return Ok(format!("dry-run: git merge {branch}"));
        }
        let out = haratsan_git::merge(platform_root(ctx), &branch, merge_commit)?;
        ctx.audit.record("git_merge", &branch, "ok");
        Ok(if out.trim().is_empty() {
            format!("merged '{branch}'")
        } else {
            out
        })
    }
}

pub struct GitRebase;
impl Tool for GitRebase {
    fn name(&self) -> &str {
        "git_rebase"
    }
    fn description(&self) -> &str {
        "git rebase onto target (default: origin/main or main/master)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"target": {"type": "string"}}
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let target = match arg_str_opt(args, "target") {
            Some(t) => t,
            None => haratsan_git::find_base_ref(platform_root(ctx))?,
        };
        if ctx.dry_run {
            return Ok(format!("dry-run: git rebase {target}"));
        }
        let out = haratsan_git::rebase(platform_root(ctx), &target)?;
        ctx.audit.record("git_rebase", &target, "ok");
        Ok(if out.trim().is_empty() {
            format!("rebased onto {target}")
        } else {
            out
        })
    }
}

pub struct GitSquash;
impl Tool for GitSquash {
    fn name(&self) -> &str {
        "git_squash"
    }
    fn description(&self) -> &str {
        "Squash branch commits since merge-base with main/master (refuses on main/master)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"message": {"type": "string"}}
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let message = arg_str_opt(args, "message").unwrap_or_else(|| "squash".into());
        let branch = haratsan_git::current_branch(platform_root(ctx))?;
        if ctx.dry_run {
            let base_ref = haratsan_git::find_base_ref(platform_root(ctx))?;
            return Ok(format!("dry-run: squash onto {base_ref} as {message:?}"));
        }
        let out = haratsan_git::squash(platform_root(ctx), &message)?;
        ctx.audit.record("git_squash", &branch, "ok");
        Ok(out)
    }
}

pub struct GitCherryPick;
impl Tool for GitCherryPick {
    fn name(&self) -> &str {
        "git_cherry_pick"
    }
    fn description(&self) -> &str {
        "git cherry-pick <commit>"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"commit": {"type": "string"}},
            "required": ["commit"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let commit = arg_str(args, "commit")?;
        if ctx.dry_run {
            return Ok(format!("dry-run: git cherry-pick {commit}"));
        }
        let out = haratsan_git::cherry_pick(platform_root(ctx), &commit)?;
        ctx.audit.record("git_cherry_pick", &commit, "ok");
        Ok(if out.trim().is_empty() {
            format!("cherry-picked {commit}")
        } else {
            out
        })
    }
}

pub struct GitRevert;
impl Tool for GitRevert {
    fn name(&self) -> &str {
        "git_revert"
    }
    fn description(&self) -> &str {
        "git revert --no-edit <commit>"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"commit": {"type": "string"}},
            "required": ["commit"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let commit = arg_str(args, "commit")?;
        if ctx.dry_run {
            return Ok(format!("dry-run: git revert {commit}"));
        }
        let out = haratsan_git::revert(platform_root(ctx), &commit)?;
        ctx.audit.record("git_revert", &commit, "ok");
        Ok(if out.trim().is_empty() {
            format!("reverted {commit}")
        } else {
            out
        })
    }
}

pub struct GitRestore;
impl Tool for GitRestore {
    fn name(&self) -> &str {
        "git_restore"
    }
    fn description(&self) -> &str {
        "git restore path (or --staged)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "staged": {"type": "boolean"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let path = arg_str(args, "path")?;
        let staged = args
            .get("staged")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if ctx.dry_run {
            return Ok(format!("dry-run: git restore {path}"));
        }
        let out = haratsan_git::restore(platform_root(ctx), &path, staged)?;
        ctx.audit.record("git_restore", &path, "ok");
        Ok(if out.trim().is_empty() {
            if staged {
                format!("unstaged '{path}'")
            } else {
                format!("restored '{path}'")
            }
        } else {
            out
        })
    }
}

pub struct GitInit;
impl Tool for GitInit {
    fn name(&self) -> &str {
        "git_init"
    }
    fn description(&self) -> &str {
        "git init in workspace root"
    }
    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, _args: &Value) -> Result<String> {
        if ctx.dry_run {
            return Ok("dry-run: git init".into());
        }
        let out = haratsan_git::init(platform_root(ctx))?;
        ctx.audit.record("git_init", ".", "ok");
        Ok(if out.trim().is_empty() {
            format!(
                "initialized repository under {}",
                ctx.profile.root.display()
            )
        } else {
            out
        })
    }
}

pub struct GitBisect;
impl Tool for GitBisect {
    fn name(&self) -> &str {
        "git_bisect"
    }
    fn description(&self) -> &str {
        "git bisect start|good|bad|reset|run (optional rev or cmd)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "description": "start|good|bad|reset|run"},
                "rev": {"type": "string"},
                "cmd": {"type": "string"}
            },
            "required": ["action"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let action = arg_str(args, "action")?;
        let rev = arg_str_opt(args, "rev");
        let cmd = arg_str_opt(args, "cmd");
        if ctx.dry_run && action != "reset" {
            return Ok(format!("dry-run: git bisect {action}"));
        }
        let out =
            haratsan_git::bisect(platform_root(ctx), &action, rev.as_deref(), cmd.as_deref())?;
        ctx.audit.record("git_bisect", &action, "ok");
        Ok(truncate(&out, 20_000))
    }
}

pub struct GitAbort;
impl Tool for GitAbort {
    fn name(&self) -> &str {
        "git_abort"
    }
    fn description(&self) -> &str {
        "Abort in-progress rebase|merge|cherry-pick|revert (git <op> --abort)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "operation": {
                    "type": "string",
                    "description": "rebase|merge|cherry-pick|revert"
                }
            },
            "required": ["operation"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let operation = arg_str(args, "operation")?;
        if ctx.dry_run {
            return Ok(format!("dry-run: git {operation} --abort"));
        }
        let out = haratsan_git::abort(platform_root(ctx), &operation)?;
        ctx.audit.record("git_abort", &operation, "ok");
        Ok(out)
    }
}
