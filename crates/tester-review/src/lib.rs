use anyhow::Result;
use regex::Regex;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunkDecision {
    Approve,
    Reject,
    Skip,
}
use tester_providers::Llm;

const PATCH_CAP: usize = 40_000;
const DIFF_REVIEW_CAP: usize = 24_000;

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    format!("{}\n... truncated ({max} chars)", &s[..max])
}

fn git_diff_output(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git").args(args).current_dir(root).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn create_patch(root: &Path, tests_only: bool, path: Option<&str>) -> Result<String> {
    let mut argv = vec!["diff", "--"];
    if let Some(p) = path {
        argv.push(p);
    } else if tests_only {
        for cand in ["tests", "test", "src/test", "__tests__"] {
            if root.join(cand).exists() {
                argv.push(cand);
            }
        }
        if argv.len() == 2 {
            argv.push(".");
        }
    } else {
        argv.push(".");
    }
    let text = git_diff_output(root, &argv)?;
    Ok(if text.trim().is_empty() {
        "(clean working tree)".into()
    } else {
        truncate(&text, PATCH_CAP)
    })
}

fn collect_review_diff(root: &Path, base: Option<&str>) -> Result<String> {
    if let Some(b) = base {
        git_diff_output(root, &["diff", &format!("{b}...HEAD")])
    } else {
        git_diff_output(root, &["diff", "HEAD"])
    }
}

pub fn review_diff(root: &Path, llm: &dyn Llm, base: Option<&str>, auto: bool) -> Result<String> {
    review_diff_with(root, base, auto, |system, user| llm.complete(system, user))
}

pub fn review_diff_with(
    root: &Path,
    base: Option<&str>,
    auto: bool,
    complete: impl Fn(&str, &str) -> Result<String>,
) -> Result<String> {
    let text = collect_review_diff(root, base)?;
    if text.trim().is_empty() {
        return Ok("(no diff to review)".into());
    }
    let clipped = truncate(&sanitize_secrets(&text), DIFF_REVIEW_CAP);
    let system = if auto {
        "You are a terse code reviewer. List blockers then nits. Markdown."
    } else {
        "You are a thorough code reviewer. Summarize intent, risks, test gaps, and concrete fixes. Markdown."
    };
    let out = complete(system, &format!("Review this diff:\n\n{clipped}"))?;
    Ok(sanitize_secrets(&out))
}

pub fn parse_hunks_summary(diff: &str) -> Vec<String> {
    diff.lines()
        .filter(|l| l.starts_with("@@"))
        .map(str::trim)
        .map(ToString::to_string)
        .collect()
}

pub fn export_markdown(root: &Path, out_path: &Path) -> Result<String> {
    let raw = git_diff_output(root, &["diff", "HEAD"])?;
    let body = if raw.trim().is_empty() {
        "(no changes vs HEAD)".into()
    } else {
        sanitize_secrets(&raw)
    };
    let md = format!("# Export\n\n```diff\n{body}\n```\n");
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(out_path, &md)?;
    Ok(md)
}

pub fn sanitize_secrets(text: &str) -> String {
    let mut out = text.to_string();
    let patterns: &[(&str, &str)] = &[
        (
            r"(?i)(api[_-]?key|token|secret|password|passwd)\s*[:=]\s*\S{8,}",
            "$1=***",
        ),
        (r"ghp_[A-Za-z0-9]{20,}", "ghp_***"),
        (r"glpat-[A-Za-z0-9\-_]{20,}", "glpat-***"),
        (r"AKIA[0-9A-Z]{16}", "AKIA***"),
    ];
    for (pat, repl) in patterns {
        if let Ok(re) = Regex::new(pat) {
            out = re.replace_all(&out, *repl).into_owned();
        }
    }
    out
}
