use anyhow::{Result, bail};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

fn knowledge_root(root: &Path) -> std::path::PathBuf {
    root.join(".tester").join("knowledge")
}

fn memory_path(root: &Path) -> std::path::PathBuf {
    root.join(".tester").join("MEMORY.md")
}

pub fn knowledge_list(root: &Path) -> Result<String> {
    let kbase = knowledge_root(root);
    if !kbase.exists() {
        return Ok("(no knowledge bundles)".into());
    }
    let mut names = Vec::new();
    for e in fs::read_dir(&kbase)? {
        let e = e?;
        if e.file_type()?.is_dir() {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names.join("\n"))
}

pub fn knowledge_search(root: &Path, query: &str) -> Result<String> {
    let kbase = knowledge_root(root);
    let q = query.to_ascii_lowercase();
    let mut hits = Vec::new();
    if kbase.exists() {
        for entry in WalkDir::new(&kbase).into_iter().filter_map(|e| e.ok()) {
            if !entry.file_type().is_file() {
                continue;
            }
            if let Ok(text) = fs::read_to_string(entry.path()) {
                if text.to_ascii_lowercase().contains(&q) {
                    let rel = entry
                        .path()
                        .strip_prefix(&kbase)
                        .unwrap_or(entry.path())
                        .display()
                        .to_string();
                    hits.push(rel);
                }
            }
        }
    }
    Ok(if hits.is_empty() {
        "(no hits)".into()
    } else {
        hits.join("\n")
    })
}

pub fn knowledge_read(root: &Path, bundle: &str, path: &str, max_chars: usize) -> Result<String> {
    let kbase = knowledge_root(root);
    let full = if bundle.is_empty() {
        kbase.join(path)
    } else {
        kbase.join(bundle).join(path)
    };
    let text = fs::read_to_string(&full)?;
    Ok(truncate(&text, max_chars))
}

pub fn write_memory(root: &Path, content: &str, dry_run: bool) -> Result<String> {
    let path = memory_path(root);
    if dry_run {
        return Ok(format!(
            "dry-run: write {} chars to MEMORY.md",
            content.len()
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, content.as_bytes())?;
    Ok(format!("saved MEMORY.md ({} chars)", content.len()))
}

pub fn execute_knowledge_action(
    root: &Path,
    action: &str,
    bundle: Option<&str>,
    path: Option<&str>,
    query: Option<&str>,
    max_chars: usize,
) -> Result<String> {
    match action {
        "list" => knowledge_list(root),
        "search" => knowledge_search(root, query.unwrap_or_default()),
        "read" => {
            let bundle = bundle.unwrap_or_default();
            let path = path.unwrap_or("README.md");
            knowledge_read(root, bundle, path, max_chars)
        }
        other => bail!("unknown knowledge action: {other}"),
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i >= max {
            out.push_str("\n...(truncated)");
            break;
        }
        out.push(c);
    }
    out
}
