use crate::tools::{Tool, ToolKind, arg_str, arg_str_opt, truncate};
use crate::AgentContext;
use anyhow::{Result, bail};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use tester_agents::{continue_agent_llm, list_agents_report, list_custom_agents, run_agent_llm};
use tester_knowledge::{execute_knowledge_action, write_memory};
use tester_skills::{list_skills_meta, load_skill_with_arguments, list_skills};

pub fn list_skills_for_slash(root: &Path) -> Vec<String> {
    list_skills(root)
}

pub fn list_agents_for_slash(root: &Path) -> Vec<String> {
    list_custom_agents(root)
}

pub struct UseSkill;
impl Tool for UseSkill {
    fn name(&self) -> &str {
        "use_skill"
    }
    fn description(&self) -> &str {
        "Load a skill's SKILL.md instructions by name"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "arguments": {"type": "string"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let extra = arg_str_opt(args, "arguments").unwrap_or_default();
        let body = load_skill_with_arguments(&ctx.profile.root, &name, &extra)?;
        ctx.audit.record("use_skill", &name, "ok");
        Ok(body)
    }
}

pub struct Knowledge;
impl Tool for Knowledge {
    fn name(&self) -> &str {
        "knowledge"
    }
    fn description(&self) -> &str {
        "List/search/read knowledge bundles under .tester/knowledge"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["list", "search", "read"]},
                "bundle": {"type": "string"},
                "path": {"type": "string"},
                "query": {"type": "string"}
            },
            "required": ["action"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let action = arg_str(args, "action")?;
        execute_knowledge_action(
            &ctx.profile.root,
            &action,
            arg_str_opt(args, "bundle").as_deref(),
            arg_str_opt(args, "path").as_deref(),
            arg_str_opt(args, "query").as_deref(),
            20_000,
        )
    }
}

pub struct SaveMemory;
impl Tool for SaveMemory {
    fn name(&self) -> &str {
        "save_memory"
    }
    fn description(&self) -> &str {
        "Replace persistent MEMORY.md under .tester/"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"content": {"type": "string"}},
            "required": ["content"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let content = arg_str(args, "content")?;
        let summary = write_memory(&ctx.profile.root, &content, ctx.dry_run)?;
        if !ctx.dry_run {
            ctx.audit.record("save_memory", "MEMORY.md", "ok");
        }
        Ok(summary)
    }
}

pub struct RunAgent;
impl Tool for RunAgent {
    fn name(&self) -> &str {
        "run_agent"
    }
    fn description(&self) -> &str {
        "Run a named custom/builtin subagent task (explore|tests|docs|list)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "agent": {"type": "string"},
                "task": {"type": "string"}
            },
            "required": ["agent", "task"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let agent = arg_str(args, "agent")?;
        let task = arg_str(args, "task")?;
        if agent == "list" {
            return Ok(list_agents_report(&ctx.profile.root));
        }
        let record = run_agent_llm(&ctx.profile.root, ctx.llm.as_ref(), &agent, &task)?;
        ctx.audit.record("run_agent", &agent, "ok");
        Ok(format!(
            "[task {}]\n{}",
            record.id,
            truncate(&record.result, 16_000)
        ))
    }
}

pub struct ContinueAgent;
impl Tool for ContinueAgent {
    fn name(&self) -> &str {
        "continue_agent"
    }
    fn description(&self) -> &str {
        "Continue a finished subagent task by id with a follow-up message"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "task": {"type": "string"},
                "message": {"type": "string"}
            },
            "required": ["task", "message"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let task_id = arg_str(args, "task")?;
        let message = arg_str(args, "message")?;
        let record = continue_agent_llm(
            &ctx.profile.root,
            ctx.llm.as_ref(),
            &task_id,
            &message,
        )?;
        ctx.audit.record("continue_agent", &task_id, "ok");
        Ok(truncate(&record.result, 16_000))
    }
}

pub struct WriteDocument;
impl Tool for WriteDocument {
    fn name(&self) -> &str {
        "write_document"
    }
    fn description(&self) -> &str {
        "Write a markdown/text document under the project (docs helper)"
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"}
            },
            "required": ["path", "content"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::Write
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rel = arg_str(args, "path")?;
        let content = arg_str(args, "content")?;
        if rel.contains("..") {
            bail!("path escapes");
        }
        let abs = ctx.profile.root.join(&rel);
        if ctx.dry_run {
            return Ok(format!("dry-run: write {rel}"));
        }
        if let Some(p) = abs.parent() {
            fs::create_dir_all(p)?;
        }
        fs::write(&abs, content.as_bytes())?;
        ctx.audit.record("write_document", &rel, "ok");
        Ok(format!("wrote {rel}"))
    }
}

pub struct ListSkills;
impl Tool for ListSkills {
    fn name(&self) -> &str {
        "list_skills"
    }
    fn description(&self) -> &str {
        "List discovered skills from project and global skill directories"
    }
    fn parameters(&self) -> Value {
        json!({"type": "object", "properties": {}})
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, _args: &Value) -> Result<String> {
        let meta = list_skills_meta(&ctx.profile.root);
        ctx.audit.record("list_skills", "list", &format!("{}", meta.len()));
        Ok(if meta.is_empty() {
            "(no skills)".into()
        } else {
            meta.into_iter()
                .map(|m| match m.description {
                    Some(d) => format!("{} - {d}", m.name),
                    None => m.name,
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
    }
}
