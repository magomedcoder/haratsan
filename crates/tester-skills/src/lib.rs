use anyhow::Result;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use tester_core::config::tester_home;

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

pub fn skills_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![
        root.join(".tester").join("skills"),
        root.join("skills"),
        root.join(".agents").join("skills"),
        root.join(".cursor").join("skills"),
        root.join(".claude").join("skills"),
    ];
    dirs.push(tester_home().join("skills"));
    if let Some(h) = dirs_home() {
        dirs.push(h.join(".tester").join("skills"));
        dirs.push(h.join(".cursor").join("skills"));
    }
    dirs.retain(|d| d.is_dir() || d.parent().map(|p| p.exists()).unwrap_or(false));
    dirs.sort();
    dirs.dedup();
    dirs
}

pub fn find_skill(root: &Path, name: &str) -> Option<PathBuf> {
    for dir in skills_dirs(root) {
        let cand = dir.join(name).join("SKILL.md");
        if cand.is_file() {
            return Some(cand);
        }
        let cand = dir.join(format!("{name}.md"));
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillMeta {
    pub name: String,
    pub description: Option<String>,
}

fn parse_skill_frontmatter(body: &str) -> (Option<String>, Option<String>) {
    let trimmed = body.trim_start();
    if !trimmed.starts_with("---") {
        return (None, None);
    }
    let rest = trimmed.trim_start_matches("---").trim_start();
    let Some(end) = rest.find("\n---") else {
        return (None, None);
    };
    let block = &rest[..end];
    let mut name = None;
    let mut description = None;
    for line in block.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("name:") {
            name = Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        } else if let Some(v) = line.strip_prefix("description:") {
            description = Some(v.trim().trim_matches('"').trim_matches('\'').to_string());
        }
    }
    (name, description)
}

fn skill_meta_from_path(path: &Path, fallback_name: &str) -> SkillMeta {
    let (fm_name, description) = fs::read_to_string(path)
        .ok()
        .map(|t| parse_skill_frontmatter(&t))
        .unwrap_or((None, None));
    SkillMeta {
        name: fm_name.unwrap_or_else(|| fallback_name.to_string()),
        description,
    }
}

pub fn list_skills(root: &Path) -> Vec<String> {
    list_skills_meta(root)
        .into_iter()
        .map(|m| m.name)
        .collect()
}

pub fn list_skills_meta(root: &Path) -> Vec<SkillMeta> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for dir in skills_dirs(root) {
        if !dir.is_dir() {
            continue;
        }
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                let (key, skill_path, fallback) = if p.is_dir() && p.join("SKILL.md").is_file() {
                    let name = e.file_name().to_string_lossy().into_owned();
                    (name.clone(), p.join("SKILL.md"), name)
                } else if p.extension().and_then(|x| x.to_str()) == Some("md") {
                    let name = e
                        .file_name()
                        .to_string_lossy()
                        .trim_end_matches(".md")
                        .to_string();
                    (name.clone(), p, name)
                } else {
                    continue;
                };
                if !seen.insert(key) {
                    continue;
                }
                out.push(skill_meta_from_path(&skill_path, &fallback));
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn load_skill(root: &Path, name: &str) -> Result<String> {
    let path = find_skill(root, name)
        .ok_or_else(|| anyhow::anyhow!("skill not found: {name}"))?;
    Ok(fs::read_to_string(&path)?)
}

pub fn load_skill_with_arguments(root: &Path, name: &str, arguments: &str) -> Result<String> {
    let body = load_skill(root, name)?;
    Ok(if arguments.is_empty() {
        body
    } else {
        format!("{body}\n\n# Arguments\n{arguments}")
    })
}
