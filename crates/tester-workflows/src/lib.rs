use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use tester_core::config::tester_home;
use tester_shell::run_shell;

#[derive(Debug, Deserialize)]
struct WorkflowFile {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    jobs: Vec<Job>,

    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
struct Job {
    #[serde(default)]
    #[allow(dead_code)]
    name: Option<String>,
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
struct Step {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    prompt: Option<String>,
    #[serde(default)]
    cwd: Option<String>,

    #[serde(default, rename = "if")]
    if_cmd: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WorkflowResult {
    pub name: String,
    pub steps_ok: usize,
    pub steps_failed: usize,
    pub log: String,
}

pub fn workflows_dir() -> PathBuf {
    tester_home().join("workflows")
}

pub fn resolve_workflow(name_or_path: &str) -> PathBuf {
    let p = Path::new(name_or_path);
    if p.is_file() {
        return p.to_path_buf();
    }
    let dir = workflows_dir();
    for ext in ["", ".yml", ".yaml", ".toml"] {
        let cand = dir.join(format!("{name_or_path}{ext}"));
        if cand.is_file() {
            return cand;
        }
    }
    dir.join(name_or_path)
}

const STEP_TIMEOUT_SECS: u64 = 3600;
const IF_TIMEOUT_SECS: u64 = 300;

pub fn run_workflow<F>(
    project_root: &Path,
    path: &Path,
    dry_run: bool,
    mut run_prompt: F,
) -> Result<WorkflowResult>
where
    F: FnMut(&str) -> Result<String>,
{
    let raw = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let wf: WorkflowFile = if raw.trim_start().starts_with('{') {
        serde_json::from_str(&raw).context("parse workflow json")?
    } else {
        parse_loose_yaml(&raw).context("parse workflow")?
    };
    let name = wf.name.clone().unwrap_or_else(|| {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into()
    });
    let mut steps: Vec<&Step> = Vec::new();
    if !wf.jobs.is_empty() {
        for job in &wf.jobs {
            for s in &job.steps {
                steps.push(s);
            }
        }
    } else {
        for s in &wf.steps {
            steps.push(s);
        }
    }
    let mut log = String::new();
    let mut ok = 0usize;
    let mut failed = 0usize;
    for (i, step) in steps.iter().enumerate() {
        let label = step
            .name
            .clone()
            .unwrap_or_else(|| format!("step-{}", i + 1));
        if let Some(cond) = &step.if_cmd {
            let out = run_shell(project_root, cond, ".", IF_TIMEOUT_SECS)?;
            if !out.status.success() {
                log.push_str(&format!("skip {label} (if failed)\n"));
                continue;
            }
        }
        if dry_run {
            log.push_str(&format!(
                "dry-run {label}: cmd={:?} prompt={:?}\n",
                step.command, step.prompt
            ));
            ok += 1;
            continue;
        }
        if let Some(cmd) = &step.command {
            let cwd_rel = step.cwd.as_deref().unwrap_or(".");
            let out = run_shell(project_root, cmd, cwd_rel, STEP_TIMEOUT_SECS)
                .with_context(|| format!("run {label}"))?;
            let body = format!("{}\n{}", out.stdout, out.stderr);
            if out.status.success() {
                ok += 1;
                log.push_str(&format!("ok {label}\n"));
            } else {
                failed += 1;
                log.push_str(&format!("fail {label}: {body}\n"));
                break;
            }
        } else if let Some(prompt) = &step.prompt {
            match run_prompt(prompt) {
                Ok(text) => {
                    ok += 1;
                    log.push_str(&format!(
                        "ok {label}: {}\n",
                        text.chars().take(200).collect::<String>()
                    ));
                }
                Err(e) => {
                    failed += 1;
                    log.push_str(&format!("fail {label}: {e:#}\n"));
                    break;
                }
            }
        } else {
            bail!("step {label} has neither command nor prompt");
        }
    }
    Ok(WorkflowResult {
        name,
        steps_ok: ok,
        steps_failed: failed,
        log,
    })
}

fn parse_loose_yaml(raw: &str) -> Result<WorkflowFile> {
    let mut name = None;
    let mut steps = Vec::new();
    let mut cur: Option<Step> = None;
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(v) = t.strip_prefix("name:") {
            name = Some(v.trim().trim_matches('"').to_string());
            continue;
        }
        if t == "steps:" || t.starts_with("jobs:") {
            continue;
        }
        if t.starts_with("- ") {
            if let Some(s) = cur.take() {
                steps.push(s);
            }
            cur = Some(Step {
                name: None,
                command: None,
                prompt: None,
                cwd: None,
                if_cmd: None,
            });
            let rest = t.trim_start_matches("- ").trim();
            if let Some(v) = rest.strip_prefix("command:") {
                cur.as_mut().unwrap().command = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = rest.strip_prefix("prompt:") {
                cur.as_mut().unwrap().prompt = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = rest.strip_prefix("name:") {
                cur.as_mut().unwrap().name = Some(v.trim().trim_matches('"').into());
            }
            continue;
        }
        if let Some(s) = cur.as_mut() {
            if let Some(v) = t.strip_prefix("command:") {
                s.command = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = t.strip_prefix("prompt:") {
                s.prompt = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = t.strip_prefix("name:") {
                s.name = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = t.strip_prefix("if:") {
                s.if_cmd = Some(v.trim().trim_matches('"').into());
            } else if let Some(v) = t.strip_prefix("cwd:") {
                s.cwd = Some(v.trim().trim_matches('"').into());
            }
        }
    }
    if let Some(s) = cur {
        steps.push(s);
    }
    if steps.is_empty() {
        bail!("no steps parsed");
    }
    Ok(WorkflowFile {
        name,
        jobs: Vec::new(),
        steps,
    })
}
