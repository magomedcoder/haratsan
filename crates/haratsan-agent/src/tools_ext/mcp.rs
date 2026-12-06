use crate::AgentContext;
use crate::tools::{Tool, ToolKind};
use anyhow::Result;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

pub fn dynamic_tools(ctx: &AgentContext) -> Vec<Arc<dyn Tool>> {
    haratsan_mcp::discover_dynamic_tools(&ctx.config.mcp)
        .into_iter()
        .map(|d| Arc::new(McpTool::from_descriptor(d)) as Arc<dyn Tool>)
        .collect()
}

struct McpTool {
    exposed: String,
    server_name: String,
    url: String,
    headers: BTreeMap<String, String>,
    tool_name: String,
    description: String,
    parameters: Value,
    approval: String,
}

impl McpTool {
    fn from_descriptor(d: haratsan_mcp::DynamicToolDescriptor) -> Self {
        Self {
            exposed: d.exposed_name,
            server_name: d.server_name,
            url: d.url,
            headers: d.headers,
            tool_name: d.tool_name,
            description: d.description,
            parameters: d.parameters,
            approval: d.approval_mode,
        }
    }
}

impl Tool for McpTool {
    fn name(&self) -> &str {
        &self.exposed
    }
    fn description(&self) -> &str {
        &self.description
    }
    fn parameters(&self) -> Value {
        self.parameters.clone()
    }
    fn kind(&self) -> ToolKind {
        if self.approval == "never" {
            ToolKind::ReadOnly
        } else {
            ToolKind::Write
        }
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        if self.approval != "never"
            && !ctx
                .permissions
                .allow(self.kind(), &self.exposed, &args.to_string())
        {
            return Ok(haratsan_core::i18n::t(haratsan_core::i18n::Msg::McpToolDenied).to_string());
        }
        let out = haratsan_mcp::call_tool(
            &self.url,
            &self.headers,
            &self.tool_name,
            args.clone(),
            20_000,
        )?;
        ctx.audit.record(&self.exposed, &self.server_name, "ok");
        Ok(out)
    }
}

pub fn status_report(ctx: &AgentContext) -> String {
    haratsan_mcp::status_report(&ctx.config.mcp)
}

pub fn handle_mcp_slash(ctx: &mut AgentContext, rest: &str) -> String {
    haratsan_mcp::handle_mcp_slash(&mut ctx.config.mcp, rest)
}
