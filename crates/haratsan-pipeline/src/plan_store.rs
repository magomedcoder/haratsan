use anyhow::{Context, Result};
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::TestPlan;
use std::path::{Path, PathBuf};

fn plan_path(root: &Path) -> PathBuf {
    root.join(".haratsan").join("plan.json")
}

pub fn save_plan(root: &Path, plan: &TestPlan) -> Result<()> {
    let path = plan_path(root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(plan)?)
        .with_context(|| i18n::io_ctx(Msg::IoWrite, &path))?;
    Ok(())
}

pub fn load_plan(root: &Path) -> Result<TestPlan> {
    let path = plan_path(root);
    let text = std::fs::read_to_string(&path).with_context(|| i18n::io_ctx(Msg::IoRead, &path))?;
    Ok(serde_json::from_str(&text)?)
}
