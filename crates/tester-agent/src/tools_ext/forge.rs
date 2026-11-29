use crate::tools::{Tool, ToolKind, arg_str, arg_str_opt, truncate};
use crate::AgentContext;
use anyhow::{Result, anyhow};
use serde_json::{json, Value};

fn platform(ctx: &AgentContext) -> &str {
    ctx.config.git.platform.as_str()
}

pub struct CreatePullRequest;
impl Tool for CreatePullRequest {
    fn name(&self) -> &str {
        "create_pull_request"
    }
    fn description(&self) -> &str {
        "Create a PR/MR via gh or glab"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "title": {"type": "string"},
                "body": {"type": "string"},
                "base": {"type": "string"},
                "draft": {"type": "boolean"}
            },
            "required": ["title"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let title = arg_str(args, "title")?;
        let body = arg_str_opt(args, "body").unwrap_or_default();
        let base = arg_str_opt(args, "base");
        let draft = args.get("draft").and_then(|v| v.as_bool()).unwrap_or(false);
        let bin = match platform(ctx) {
            "gitlab" | "glab" => "glab",
            _ => "gh",
        };
        if ctx.dry_run {
            return Ok(format!("dry-run: {bin} pr create -t {title}"));
        }
        let text = tester_forge::create_pull_request(
            &ctx.profile.root,
            platform(ctx),
            &title,
            &body,
            base.as_deref(),
            draft,
        )?;
        ctx.audit.record("create_pull_request", &title, "ok");
        Ok(truncate(&text, 8_000))
    }
}

pub struct CreateIssue;
impl Tool for CreateIssue {
    fn name(&self) -> &str {
        "create_issue"
    }
    fn description(&self) -> &str {
        "Create a GitHub/GitLab issue via gh/glab"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "title": {"type": "string"},
                "body": {"type": "string"}
            },
            "required": ["title"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let title = arg_str(args, "title")?;
        let body = arg_str_opt(args, "body").unwrap_or_default();
        let bin = match platform(ctx) {
            "gitlab" | "glab" => "glab",
            _ => "gh",
        };
        if ctx.dry_run {
            return Ok(format!("dry-run: {bin} issue create -t {title}"));
        }
        let text = tester_forge::create_issue(&ctx.profile.root, platform(ctx), &title, &body)?;
        ctx.audit.record("create_issue", &title, "ok");
        Ok(truncate(&text, 4_000))
    }
}

pub struct CommentIssue;
impl Tool for CommentIssue {
    fn name(&self) -> &str {
        "comment_issue"
    }
    fn description(&self) -> &str {
        "Comment on a PR/MR or issue via gh/glab"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "number": {"type": "integer"},
                "body": {"type": "string"},
                "kind": {"type": "string", "description": "pr|issue"}
            },
            "required": ["number", "body"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let number = args
            .get("number")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| anyhow!("number required"))?;
        let body = arg_str(args, "body")?;
        let kind = arg_str_opt(args, "kind").unwrap_or_else(|| "pr".into());
        let bin = match platform(ctx) {
            "gitlab" | "glab" => "glab",
            _ => "gh",
        };
        if ctx.dry_run {
            return Ok(format!("dry-run: {bin} {kind} comment {number}"));
        }
        let text = tester_forge::comment_issue(
            &ctx.profile.root,
            platform(ctx),
            number,
            &body,
            &kind,
        )?;
        ctx.audit.record("comment_issue", &number.to_string(), "ok");
        Ok(text)
    }
}

pub struct CloseIssue;
impl Tool for CloseIssue {
    fn name(&self) -> &str {
        "close_issue"
    }
    fn description(&self) -> &str {
        "Close a PR/MR or issue via gh/glab"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "number": {"type": "integer"},
                "kind": {"type": "string", "description": "pr|issue"}
            },
            "required": ["number"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Shell
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let number = args
            .get("number")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| anyhow!("number required"))?;
        let kind = arg_str_opt(args, "kind").unwrap_or_else(|| "pr".into());
        let bin = match platform(ctx) {
            "gitlab" | "glab" => "glab",
            _ => "gh",
        };
        if ctx.dry_run {
            return Ok(format!("dry-run: {bin} {kind} close {number}"));
        }
        let text = tester_forge::close_issue(&ctx.profile.root, platform(ctx), number, &kind)?;
        ctx.audit.record("close_issue", &number.to_string(), "ok");
        Ok(text)
    }
}

pub struct ListPullRequests;
impl Tool for ListPullRequests {
    fn name(&self) -> &str {
        "list_pull_requests"
    }
    fn description(&self) -> &str {
        "List open PRs/MRs via gh or glab"
    }
    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, _args: &Value) -> Result<String> {
        if ctx.dry_run {
            return Ok("dry-run: list open pull requests".into());
        }
        let prs = tester_forge::list_prs(&ctx.profile.root, platform(ctx))?;
        ctx.audit.record("list_pull_requests", ".", "ok");
        if prs.is_empty() {
            return Ok("No open pull requests.".into());
        }
        let mut lines = Vec::new();
        for pr in prs {
            lines.push(format!("#{} {}", pr.number, pr.title));
        }
        Ok(truncate(&lines.join("\n"), 12_000))
    }
}
