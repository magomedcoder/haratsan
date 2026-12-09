use super::{Tool, ToolKind, arg_str_opt, truncate};
use crate::AgentContext;
use anyhow::Result;
use haratsan_core::i18n::{self, Msg};
use serde_json::{Value, json};

pub struct GitStatus;
impl Tool for GitStatus {
    fn name(&self) -> &str {
        "git_status"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGitStatus)
    }
    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, _args: &Value) -> Result<String> {
        let out = haratsan_git::status(&ctx.profile.root)?;
        ctx.audit.record("git_status", ".", "ok");
        Ok(out)
    }
}

pub struct GitDiff;
impl Tool for GitDiff {
    fn name(&self) -> &str {
        "git_diff"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGitDiff)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "base": {"type": "string", "description": "ref для diff base...HEAD"},
                "max_chars": {"type": "integer"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let max = args
            .get("max_chars")
            .and_then(|v| v.as_u64())
            .unwrap_or(24_000) as usize;
        let out = if let Some(base) = arg_str_opt(args, "base") {
            haratsan_git::git(&ctx.profile.root, &["diff", &format!("{base}...HEAD")])?
        } else {
            haratsan_git::git(&ctx.profile.root, &["diff"])?
        };
        ctx.audit.record("git_diff", "ok", "");
        Ok(truncate(&out, max))
    }
}
