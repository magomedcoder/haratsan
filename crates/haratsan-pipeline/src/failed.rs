use anyhow::Result;
use haratsan_core::model::TestKind;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailedTest {
    pub symbol: String,
    pub path: String,
    pub kind: TestKind,
    pub error: String,
    #[serde(default)]
    pub stack: String,
}

pub fn load_failed(root: &Path) -> Vec<FailedTest> {
    haratsan_core::db::pipeline_state_get(root, "failed")
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_failed(root: &Path, items: &[FailedTest]) -> Result<()> {
    haratsan_core::db::pipeline_state_set(root, "failed", &serde_json::to_string(items)?)
}

pub fn record_failure(root: &Path, item: FailedTest) -> Result<()> {
    let mut items = load_failed(root);
    items.retain(|f| f.path != item.path);
    items.insert(0, item);
    items.truncate(32);
    save_failed(root, &items)
}

pub fn clear_path(root: &Path, path: &str) -> Result<()> {
    let mut items = load_failed(root);
    items.retain(|f| f.path != path);
    save_failed(root, &items)
}

pub fn stack_from_error(error: &str) -> String {
    haratsan_pipeline_stack(error)
}

fn haratsan_pipeline_stack(error: &str) -> String {
    crate::debug::analyze_failure(error, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_clears_failure() {
        let home = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        haratsan_core::config::with_haratsan_home(home.path(), || {
            record_failure(
                dir.path(),
                FailedTest {
                    symbol: "parse".into(),
                    path: "tests/parse_unit.rs".into(),
                    kind: TestKind::Unit,
                    error: "assert failed".into(),
                    stack: "stack".into(),
                },
            )
            .unwrap();
            assert_eq!(load_failed(dir.path()).len(), 1);
            clear_path(dir.path(), "tests/parse_unit.rs").unwrap();
            assert!(load_failed(dir.path()).is_empty());
        });
    }
}
