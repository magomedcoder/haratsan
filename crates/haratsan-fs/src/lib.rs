use anyhow::{Result, bail};
use haratsan_core::security::path_escapes_root;
use std::path::{Path, PathBuf};
use std::process::Command;

const DIAG_CAP: usize = 2000;

pub fn compress_output(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let head: String = s.chars().take(max).collect();
    format!("{head}\n... [truncated, {max} chars shown]")
}

#[derive(Debug, Clone)]
pub struct WorkspaceFs {
    pub root: PathBuf,
}

impl WorkspaceFs {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn resolve(&self, rel: &str) -> Result<PathBuf> {
        let path = PathBuf::from(rel);
        if path_escapes_root(&self.root, &path) {
            bail!("path escapes workspace root: {rel}");
        }
        Ok(self.root.join(path))
    }
}

pub fn git_add(root: &Path, rel: &str) -> Result<()> {
    let in_repo = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .current_dir(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !in_repo {
        return Ok(());
    }
    let status = Command::new("git")
        .args(["add", "--", rel])
        .current_dir(root)
        .status()?;
    if !status.success() {
        bail!("git add {rel} failed");
    }
    Ok(())
}

pub fn run_rust_diagnostics(root: &Path, rel: &str) -> Option<String> {
    if !rel.ends_with(".rs") {
        return None;
    }
    let cargo = root.join("Cargo.toml");
    if !cargo.is_file() {
        return None;
    }
    let out = Command::new("cargo")
        .args(["check", "-q"])
        .current_dir(root)
        .output()
        .ok()?;
    let mut text = String::from_utf8_lossy(&out.stderr).into_owned();
    if text.is_empty() {
        text = String::from_utf8_lossy(&out.stdout).into_owned();
    }
    if text.is_empty() {
        return Some("cargo check: ok".into());
    }
    let text = compress_output(&text, DIAG_CAP);
    Some(format!("\n--- diagnostics ---\n{text}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn resolve_rejects_parent() {
        let dir = TempDir::new().unwrap();
        let fs = WorkspaceFs::new(dir.path().to_path_buf());
        assert!(fs.resolve("../etc/passwd").is_err());
    }

    #[test]
    fn resolve_rejects_nested_escape() {
        let dir = TempDir::new().unwrap();
        let fs = WorkspaceFs::new(dir.path().to_path_buf());
        assert!(fs.resolve("foo/../../outside").is_err());
        assert!(fs.resolve("/etc/passwd").is_err());
    }

    #[test]
    fn compress_output_adds_note() {
        let s = "abcdef";
        assert_eq!(compress_output(s, 10), "abcdef");
        let long = "abcdefghij";
        let out = compress_output(long, 5);
        assert!(out.starts_with("abcde"));
        assert!(out.contains("truncated"));
    }

    #[test]
    fn git_add_no_repo_is_noop() {
        let dir = TempDir::new().unwrap();
        git_add(dir.path(), "file.txt").unwrap();
    }
}
