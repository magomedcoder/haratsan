use anyhow::{Result, anyhow};
use haratsan_core::model::{Draft, ItemStatus};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize)]
pub struct LastRepairState {
    pub root: PathBuf,
    pub draft: Draft,
    pub error: String,
    pub item_symbol: String,
    pub kind: haratsan_core::model::TestKind,
}

pub fn state_path(root: &std::path::Path) -> PathBuf {
    haratsan_core::store::project_path(root, "last_repair.json")
}

pub fn save_state(root: &std::path::Path, state: &LastRepairState) -> Result<()> {
    let path = state_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(state)?)?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
struct RepairHistoryEntry {
    pub ts_unix: u64,
    pub symbol: String,
    pub status: ItemStatus,
    pub error_preview: String,
}

fn history_path(root: &Path) -> PathBuf {
    haratsan_core::store::project_path(root, "repair-history.jsonl")
}

pub fn append_history(root: &Path, symbol: &str, status: ItemStatus, error: &str) -> Result<()> {
    let path = history_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let entry = RepairHistoryEntry {
        ts_unix: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        symbol: symbol.into(),
        status,
        error_preview: error.chars().take(500).collect(),
    };
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(f, "{}", serde_json::to_string(&entry)?)?;
    Ok(())
}

pub fn load_state(root: &std::path::Path) -> Result<LastRepairState> {
    let path = state_path(root);
    let text = std::fs::read_to_string(&path).map_err(|_| {
        anyhow!(
            "{}",
            haratsan_core::i18n::tr(
                haratsan_core::i18n::Msg::ErrNoRepairState,
                &[("path", &path.display().to_string())],
            )
        )
    })?;
    Ok(serde_json::from_str(&text)?)
}
