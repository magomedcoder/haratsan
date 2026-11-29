use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

pub fn overwrite_default() -> bool {
    false
}

pub fn resolve_workspace_path(workspace: &Path, rel: &str) -> Result<PathBuf> {
    let rel = rel.trim();
    if rel.is_empty() {
        bail!("empty path");
    }
    if Path::new(rel)
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        bail!("path escapes workspace: {rel}");
    }
    let candidate = workspace.join(rel);
    let root = workspace
        .canonicalize()
        .unwrap_or_else(|_| workspace.to_path_buf());
    let abs = if candidate.exists() {
        candidate.canonicalize().unwrap_or(candidate)
    } else {
        candidate
    };
    if !abs.starts_with(&root) && abs != root {
        bail!("path escapes workspace: {rel}");
    }
    Ok(workspace.join(rel))
}
