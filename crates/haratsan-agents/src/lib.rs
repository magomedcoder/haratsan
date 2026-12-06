use anyhow::{Result, bail};
use haratsan_providers::Llm;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_AGENT_DEPTH_LIMIT: u32 = 1;

const BUILTIN_AGENTS: &[&str] = &["explore", "tests", "docs"];

pub fn agents_md(root: &Path) -> Option<String> {
    for name in ["AGENTS.md", "agents.md", ".haratsan/AGENTS.md"] {
        let p = root.join(name);
        if p.is_file() {
            return fs::read_to_string(p).ok();
        }
    }
    None
}

pub fn list_custom_agents(root: &Path) -> Vec<String> {
    let dir = root.join(".haratsan").join("agents");
    let mut out = Vec::new();
    if dir.is_dir()
        && let Ok(rd) = fs::read_dir(&dir)
    {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".md") {
                out.push(name.trim_end_matches(".md").to_string());
            }
        }
    }
    out.sort();
    out
}

pub fn list_agents_report(root: &Path) -> String {
    let custom = list_custom_agents(root);
    let custom_line = if custom.is_empty() {
        "(none)".into()
    } else {
        custom.join(", ")
    };
    format!(
        "builtin: {}\ncustom: {custom_line}",
        BUILTIN_AGENTS.join(", ")
    )
}

#[derive(Debug, Clone)]
pub struct AgentTaskRecord {
    pub id: String,
    pub agent: String,
    pub task: String,
    pub result: String,
}

fn tasks_dir(root: &Path) -> PathBuf {
    root.join(".haratsan").join("tasks")
}

fn new_task_id() -> String {
    format!(
        "t{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    )
}

fn write_task(root: &Path, record: &AgentTaskRecord) -> Result<()> {
    let dir = tasks_dir(root);
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.json", record.id));
    let value = json!({
        "id": record.id,
        "agent": record.agent,
        "task": record.task,
        "result": record.result,
    });
    fs::write(path, serde_json::to_vec_pretty(&value)?)?;
    Ok(())
}

fn load_task(root: &Path, task_id: &str) -> Result<Value> {
    let path = tasks_dir(root).join(format!("{task_id}.json"));
    Ok(serde_json::from_slice(&fs::read(&path)?)?)
}

fn session_start_hook_note(root: &Path) -> Option<String> {
    let hook = root
        .join(".haratsan")
        .join("hooks")
        .join("session_start.sh");
    if !hook.is_file() {
        return None;
    }
    let out = Command::new("sh")
        .arg(&hook)
        .current_dir(root)
        .output()
        .ok()?;
    let mut note = format!(
        "Session hook {} ran (status {}).",
        hook.display(),
        out.status
    );
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !stdout.is_empty() {
        note.push_str(&format!("\nHook stdout:\n{stdout}"));
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !stderr.is_empty() {
        note.push_str(&format!("\nHook stderr:\n{stderr}"));
    }
    Some(note)
}

pub(crate) fn run_agent<F>(
    root: &Path,
    complete: &F,
    agent: &str,
    task: &str,
    depth_limit: Option<u32>,
) -> Result<AgentTaskRecord>
where
    F: Fn(&str, &str) -> Result<String>,
{
    let depth_limit = depth_limit.unwrap_or(DEFAULT_AGENT_DEPTH_LIMIT);
    if depth_limit == 0 {
        bail!("subagent depth limit exceeded (nested run_agent disabled)");
    }
    if agent == "list" {
        bail!("use list_agents_report for agent=list");
    }
    let agents_ctx = agents_md(root).unwrap_or_default();
    let hook_note = session_start_hook_note(root)
        .map(|n| format!("\n{n}\n"))
        .unwrap_or_default();
    let system = format!(
        "You are the '{agent}' subagent for this repo (depth budget: {depth_limit}).\n\
{agents_ctx}{hook_note}\n\
Do not delegate to other subagents when depth budget is 1.\n\
Complete the task; be concise."
    );
    let result = complete(&system, task)?;
    let record = AgentTaskRecord {
        id: new_task_id(),
        agent: agent.to_string(),
        task: task.to_string(),
        result,
    };
    write_task(root, &record)?;
    Ok(record)
}

pub fn run_agent_llm(
    root: &Path,
    llm: &dyn Llm,
    agent: &str,
    task: &str,
) -> Result<AgentTaskRecord> {
    run_agent_llm_depth(root, llm, agent, task, None)
}

pub(crate) fn run_agent_llm_depth(
    root: &Path,
    llm: &dyn Llm,
    agent: &str,
    task: &str,
    depth_limit: Option<u32>,
) -> Result<AgentTaskRecord> {
    run_agent(
        root,
        &|sys, user| llm.complete(sys, user),
        agent,
        task,
        depth_limit,
    )
}

pub(crate) fn continue_agent<F>(
    root: &Path,
    complete: &F,
    task_id: &str,
    message: &str,
) -> Result<AgentTaskRecord>
where
    F: Fn(&str, &str) -> Result<String>,
{
    let prev = load_task(root, task_id)?;
    let agent = prev
        .get("agent")
        .and_then(|v| v.as_str())
        .unwrap_or("explore");
    let prior = prev.get("result").and_then(|v| v.as_str()).unwrap_or("");
    let system = format!("You are the '{agent}' subagent continuing task {task_id}.");
    let prompt = format!("Prior result:\n{prior}\n\nFollow-up:\n{message}");
    let result = complete(&system, &prompt)?;
    let record = AgentTaskRecord {
        id: task_id.to_string(),
        agent: agent.to_string(),
        task: message.to_string(),
        result,
    };
    write_task(root, &record)?;
    Ok(record)
}

pub fn continue_agent_llm(
    root: &Path,
    llm: &dyn Llm,
    task_id: &str,
    message: &str,
) -> Result<AgentTaskRecord> {
    continue_agent(root, &|sys, user| llm.complete(sys, user), task_id, message)
}
