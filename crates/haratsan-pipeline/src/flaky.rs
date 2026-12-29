use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RunRec {
    path: String,
    ok: bool,
    ts_unix: u64,
}

fn runs_path(root: &Path) -> PathBuf {
    haratsan_core::store::project_path(root, "test-runs.jsonl")
}

fn quarantine_path(root: &Path) -> PathBuf {
    haratsan_core::store::project_path(root, "quarantine.json")
}

pub fn record_run(root: &Path, path: &str, ok: bool) -> Result<()> {
    let file = runs_path(root);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let rec = RunRec {
        path: path.into(),
        ok,
        ts_unix: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    };
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    writeln!(f, "{}", serde_json::to_string(&rec)?)?;
    Ok(())
}

fn load_runs(root: &Path) -> Vec<RunRec> {
    let Ok(text) = std::fs::read_to_string(runs_path(root)) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

pub fn is_flaky(root: &Path, path: &str) -> bool {
    let mut saw_pass = false;
    let mut saw_fail = false;
    let mut n = 0usize;
    for rec in load_runs(root).into_iter().rev() {
        if rec.path != path {
            continue;
        }
        if rec.ok {
            saw_pass = true;
        } else {
            saw_fail = true;
        }
        n += 1;
        if n >= 5 {
            break;
        }
    }
    n >= 2 && saw_pass && saw_fail
}

pub fn load_quarantine(root: &Path) -> BTreeSet<String> {
    let Ok(text) = std::fs::read_to_string(quarantine_path(root)) else {
        return BTreeSet::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

fn save_quarantine(root: &Path, set: &BTreeSet<String>) -> Result<()> {
    let path = quarantine_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(set)?)?;
    Ok(())
}

pub fn quarantine(root: &Path, path: &str) -> Result<()> {
    let mut set = load_quarantine(root);
    set.insert(path.to_string());
    save_quarantine(root, &set)
}

pub fn unquarantine(root: &Path, path: &str) -> Result<()> {
    let mut set = load_quarantine(root);
    set.remove(path);
    save_quarantine(root, &set)
}

pub fn is_quarantined(root: &Path, path: &str) -> bool {
    load_quarantine(root).contains(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mixed_pass_fail() {
        let home = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        haratsan_core::config::with_haratsan_home(home.path(), || {
            record_run(dir.path(), "tests/a.rs", true).unwrap();
            record_run(dir.path(), "tests/a.rs", false).unwrap();
            assert!(is_flaky(dir.path(), "tests/a.rs"));
            quarantine(dir.path(), "tests/a.rs").unwrap();
            assert!(is_quarantined(dir.path(), "tests/a.rs"));
            unquarantine(dir.path(), "tests/a.rs").unwrap();
            assert!(!is_quarantined(dir.path(), "tests/a.rs"));
        });
    }
}
