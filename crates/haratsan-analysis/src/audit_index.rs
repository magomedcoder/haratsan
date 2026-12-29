use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

static COUNTS: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalysisAuditSnapshot {
    pub counts: HashMap<String, u64>,
}

pub fn record(tool: &str) {
    if let Ok(mut guard) = COUNTS.lock() {
        let map = guard.get_or_insert_with(HashMap::new);
        *map.entry(tool.to_string()).or_default() += 1;
    }
}

pub fn snapshot() -> AnalysisAuditSnapshot {
    let counts = COUNTS
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default();
    AnalysisAuditSnapshot { counts }
}

pub fn persist(workspace: &Path) -> anyhow::Result<()> {
    let snap = snapshot();
    let path = haratsan_core::store::project_path(workspace, "analysis_audit.json");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(&snap)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_counts() {
        record("find_symbol");
        record("find_symbol");
        record("lexical_search");
        let s = snapshot();
        assert!(s.counts.get("find_symbol").copied().unwrap_or(0) >= 2);
    }
}
