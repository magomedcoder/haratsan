use anyhow::{Result, anyhow};
use haratsan_core::model::Draft;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct LastRepairState {
    pub root: PathBuf,
    pub draft: Draft,
    pub error: String,
    pub item_symbol: String,
    pub kind: haratsan_core::model::TestKind,
}

pub fn clear_state(root: &std::path::Path) -> Result<()> {
    haratsan_core::db::pipeline_state_delete(root, "last_repair")
}

pub fn save_state(root: &std::path::Path, state: &LastRepairState) -> Result<()> {
    haratsan_core::db::pipeline_state_set(root, "last_repair", &serde_json::to_string(state)?)
}

pub fn load_state(root: &std::path::Path) -> Result<LastRepairState> {
    let body = haratsan_core::db::pipeline_state_get(root, "last_repair")?.ok_or_else(|| {
        anyhow!(
            "{}",
            haratsan_core::i18n::tr(
                haratsan_core::i18n::Msg::ErrNoRepairState,
                &[("path", "~/.haratsan/haratsan.db")],
            )
        )
    })?;
    Ok(serde_json::from_str(&body)?)
}
