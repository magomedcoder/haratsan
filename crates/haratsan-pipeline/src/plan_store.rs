use anyhow::Result;
use haratsan_core::model::TestPlan;
use std::path::Path;

pub fn save_plan(root: &Path, plan: &TestPlan) -> Result<()> {
    haratsan_core::db::pipeline_state_set(root, "plan", &serde_json::to_string(plan)?)
}

pub fn load_plan(root: &Path) -> Result<TestPlan> {
    let body = haratsan_core::db::pipeline_state_get(root, "plan")?
        .ok_or_else(|| anyhow::anyhow!("no saved coverage plan"))?;
    Ok(serde_json::from_str(&body)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_and_load_roundtrip() {
        let home = tempfile::tempdir().unwrap();
        haratsan_core::config::with_haratsan_home(home.path(), || {
            let dir = tempfile::tempdir().unwrap();
            let plan = TestPlan {
                items: vec![],
                warnings: vec!["none".into()],
            };
            save_plan(dir.path(), &plan).unwrap();
            let loaded = load_plan(dir.path()).unwrap();
            assert_eq!(loaded.items.len(), plan.items.len());
            assert_eq!(loaded.warnings, plan.warnings);
        });
    }
}
