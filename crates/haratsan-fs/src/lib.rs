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

    pub fn read_text(&self, rel: &str) -> Result<String> {
        let abs = self.resolve(rel)?;
        Ok(std::fs::read_to_string(&abs)?)
    }

    pub fn write_file(&self, rel: &str, content: &str, create_parents: bool) -> Result<()> {
        let abs = self.resolve(rel)?;
        prepare_parent(&abs, create_parents)?;
        std::fs::write(&abs, content)?;
        Ok(())
    }

    pub fn modify_file(&self, rel: &str, spec: ModifySpec) -> Result<String> {
        let abs = self.resolve(rel)?;
        let text = if abs.is_file() {
            std::fs::read_to_string(&abs)?
        } else if matches!(
            &spec,
            ModifySpec::LineRange { .. } | ModifySpec::ReplaceOnce { .. }
        ) {
            bail!("no such file: {rel}");
        } else {
            String::new()
        };
        let new_text = match spec {
            ModifySpec::LineRange {
                start_line,
                end_line,
                replacement,
            } => apply_line_range(&text, start_line, end_line, &replacement)?,
            ModifySpec::ReplaceOnce { old, new } => {
                if !text.contains(&old) {
                    bail!("fragment not found in {rel}");
                }
                text.replacen(&old, &new, 1)
            }
        };
        if let Some(parent) = abs.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&abs, &new_text)?;
        Ok(new_text)
    }

    pub fn move_path(
        &self,
        from_rel: &str,
        to_rel: &str,
        overwrite: bool,
        parents: bool,
    ) -> Result<()> {
        let from = self.resolve(from_rel)?;
        let to = self.resolve(to_rel)?;
        if !from.exists() {
            bail!("no such file: {from_rel}");
        }
        if !from.is_file() {
            bail!("not a regular file: {from_rel}");
        }
        if to.exists() {
            if !to.is_file() {
                bail!("destination exists and is not a file: {to_rel}");
            }
            if !overwrite {
                bail!("destination already exists (pass overwrite=true): {to_rel}");
            }
        }
        prepare_parent(&to, parents)?;
        if overwrite && to.exists() {
            std::fs::remove_file(&to)?;
        }
        std::fs::rename(&from, &to)?;
        Ok(())
    }

    pub fn delete_path(&self, rel: &str) -> Result<()> {
        let abs = self.resolve(rel)?;
        if !abs.exists() {
            bail!("no such file: {rel}");
        }
        if !abs.is_file() {
            bail!("not a regular file: {rel}");
        }
        std::fs::remove_file(&abs)?;
        Ok(())
    }

    pub fn create_dir(&self, rel: &str, parents: bool) -> Result<()> {
        let abs = self.resolve(rel)?;
        if abs.exists() {
            bail!("already exists: {rel}");
        }
        prepare_parent(&abs, parents)?;
        std::fs::create_dir(&abs)?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum ModifySpec {
    LineRange {
        start_line: usize,
        end_line: usize,
        replacement: String,
    },
    ReplaceOnce {
        old: String,
        new: String,
    },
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

fn prepare_parent(abs: &Path, parents: bool) -> Result<()> {
    let Some(parent) = abs.parent() else {
        return Ok(());
    };
    if parent.exists() {
        return Ok(());
    }
    if parents {
        std::fs::create_dir_all(parent)?;
        Ok(())
    } else {
        bail!("parent directory missing: {}", parent.display())
    }
}

fn split_trailing_newline(text: &str) -> (Vec<String>, bool) {
    let trailing = text.ends_with('\n');
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    (lines, trailing)
}

fn join_lines(lines: &[String], trailing_newline: bool) -> String {
    let mut out = lines.join("\n");
    if trailing_newline && !out.is_empty() {
        out.push('\n');
    }
    out
}

fn apply_line_range(
    text: &str,
    start_line: usize,
    end_line: usize,
    replacement: &str,
) -> Result<String> {
    if start_line == 0 {
        bail!("start_line must be >= 1");
    }
    let (mut lines, trailing) = split_trailing_newline(text);
    if start_line > lines.len().saturating_add(1) {
        bail!(
            "start_line {start_line} out of range (file has {} lines)",
            lines.len()
        );
    }
    if end_line < start_line.saturating_sub(1) {
        bail!("end_line must be >= start_line - 1");
    }
    if end_line > lines.len() && end_line != start_line.saturating_sub(1) {
        bail!(
            "end_line {end_line} out of range (file has {} lines)",
            lines.len()
        );
    }
    let start = start_line - 1;
    let end = end_line;
    let repl: Vec<String> = replacement.lines().map(str::to_string).collect();
    lines.splice(start..end, repl);
    Ok(join_lines(&lines, trailing))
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
    fn modify_line_range() {
        let dir = TempDir::new().unwrap();
        let fs = WorkspaceFs::new(dir.path().to_path_buf());
        fs.write_file("a.txt", "one\ntwo\nthree\n", true).unwrap();
        fs.modify_file(
            "a.txt",
            ModifySpec::LineRange {
                start_line: 2,
                end_line: 2,
                replacement: "TWO".into(),
            },
        )
        .unwrap();
        assert_eq!(fs.read_text("a.txt").unwrap(), "one\nTWO\nthree\n");
    }

    #[test]
    fn modify_line_range_insert_at_eof() {
        let dir = TempDir::new().unwrap();
        let fs = WorkspaceFs::new(dir.path().to_path_buf());
        fs.write_file("a.txt", "one\n", true).unwrap();
        fs.modify_file(
            "a.txt",
            ModifySpec::LineRange {
                start_line: 2,
                end_line: 1,
                replacement: "two".into(),
            },
        )
        .unwrap();
        assert_eq!(fs.read_text("a.txt").unwrap(), "one\ntwo\n");
    }

    #[test]
    fn modify_line_range_rejects_zero_start() {
        let dir = TempDir::new().unwrap();
        let fs = WorkspaceFs::new(dir.path().to_path_buf());
        fs.write_file("a.txt", "x\n", true).unwrap();
        let err = fs
            .modify_file(
                "a.txt",
                ModifySpec::LineRange {
                    start_line: 0,
                    end_line: 1,
                    replacement: "y".into(),
                },
            )
            .unwrap_err();
        assert!(err.to_string().contains("start_line"));
    }

    #[test]
    fn git_add_no_repo_is_noop() {
        let dir = TempDir::new().unwrap();
        git_add(dir.path(), "file.txt").unwrap();
    }
}
