use crate::AgentContext;
use crate::tools::{Tool, ToolKind, arg_str};
use anyhow::Result;
use serde_json::{Value, json};

pub struct FetchUrl;
impl Tool for FetchUrl {
    fn name(&self) -> &str {
        "fetch_url"
    }
    fn description(&self) -> &str {
        "Fetch a URL as readable text"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string"},
                "max_chars": {"type": "integer"}
            },
            "required": ["url"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let url = arg_str(args, "url")?;
        let max = args
            .get("max_chars")
            .and_then(|v| v.as_u64())
            .unwrap_or(20_000) as usize;
        let out = haratsan_web::fetch_url(&url, max)?;
        ctx.audit.record("fetch_url", &url, "ok");
        Ok(out)
    }
}

pub struct Browse;
impl Tool for Browse {
    fn name(&self) -> &str {
        "browse"
    }
    fn description(&self) -> &str {
        "Open a web page by url; returns title + text excerpt + numbered links"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {"type": "string"},
                "part": {"type": "integer", "minimum": 1}
            },
            "required": ["url"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let url = arg_str(args, "url")?;
        let part = args.get("part").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let out = haratsan_web::browse_part(&url, part, 6_000)?;
        ctx.audit.record("browse", &url, "ok");
        Ok(out)
    }
}

pub struct WebSearch;
impl Tool for WebSearch {
    fn name(&self) -> &str {
        "web_search"
    }
    fn description(&self) -> &str {
        "Search the web via DuckDuckGo HTML; returns numbered results"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"query": {"type": "string"}},
            "required": ["query"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let query = arg_str(args, "query")?;
        let engine = ctx.config.web.search_url.as_deref();
        let out = haratsan_web::web_search(&query, engine, 20_000)?;
        let audit = if out.starts_with("(no results") {
            "empty"
        } else {
            "ok"
        };
        ctx.audit.record("web_search", &query, audit);
        Ok(out)
    }
}
