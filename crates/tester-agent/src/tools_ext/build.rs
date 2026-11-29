use crate::tools::{Tool, ToolKind};
use crate::AgentContext;
use anyhow::Result;
use serde_json::{json, Value};

pub struct BuildProject;
impl Tool for BuildProject {
    fn name(&self) -> &str {
        "build_project"
    }
    fn description(&self) -> &str {
        "Auto-detect and run the project build command (cargo/npm/go/...)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "extra_args": {"type": "string"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let extra = args
            .get("extra_args")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if ctx.dry_run {
            let (bin, argv) = tester_build::detect(&ctx.profile.root)?;
            let cmd = format!("{bin} {} {extra}", argv.join(" "));
            ctx.audit.record("build_project", &cmd, "dry_run");
            return Ok(format!("dry-run: {cmd}"));
        }
        let summary = tester_build::run_build(&ctx.profile.root, extra)?;
        let status = summary
            .lines()
            .find(|l| l.starts_with("status:"))
            .map(|l| l.trim_start_matches("status:").trim())
            .unwrap_or("unknown");
        ctx.audit
            .record("build_project", "build", status);
        Ok(summary)
    }
}
