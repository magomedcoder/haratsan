use crate::AgentContext;
use crate::tools::{Tool, ToolKind, arg_str_opt};
use anyhow::Result;
use serde_json::{Value, json};

pub struct CreatePatch;
impl Tool for CreatePatch {
    fn name(&self) -> &str {
        "create_patch"
    }
    fn description(&self) -> &str {
        "Create a unified diff patch of the working tree (optionally only tests/)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "tests_only": {"type": "boolean"},
                "path": {"type": "string"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let tests_only = args
            .get("tests_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let path = arg_str_opt(args, "path");
        let out = haratsan_review::create_patch(&ctx.profile.root, tests_only, path.as_deref())?;
        ctx.audit.record("create_patch", ".", "ok");
        Ok(out)
    }
}

pub struct ReviewDiff;
impl Tool for ReviewDiff {
    fn name(&self) -> &str {
        "review_diff"
    }
    fn description(&self) -> &str {
        "LLM review of git diff: summary + risks + suggestions"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "base": {"type": "string"},
                "auto": {"type": "boolean", "description": "shorter auto-review style"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let base = arg_str_opt(args, "base");
        let auto = args.get("auto").and_then(|v| v.as_bool()).unwrap_or(false);
        let out = haratsan_review::review_diff(
            &ctx.profile.root,
            ctx.llm.as_ref(),
            base.as_deref(),
            auto,
        )?;
        ctx.audit
            .record("review_diff", if auto { "auto" } else { "full" }, "ok");
        Ok(out)
    }
}
