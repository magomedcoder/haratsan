use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RunRec {
    path: String,
    ok: bool,
}

pub fn record_run(root: &Path, path: &str, ok: bool) -> Result<()> {
    let rec = RunRec {
        path: path.into(),
        ok,
    };
    haratsan_core::db::pipeline_log_append(root, "test_run", &serde_json::to_string(&rec)?)
}

fn load_runs(root: &Path) -> Vec<RunRec> {
    haratsan_core::db::pipeline_log_list(root, "test_run")
        .unwrap_or_default()
        .into_iter()
        .filter_map(|l| serde_json::from_str(&l).ok())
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
    haratsan_core::db::pipeline_state_get(root, "quarantine")
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_quarantine(root: &Path, set: &BTreeSet<String>) -> Result<()> {
    haratsan_core::db::pipeline_state_set(root, "quarantine", &serde_json::to_string(set)?)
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
