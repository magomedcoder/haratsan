use anyhow::Result;
use haratsan_core::model::TestKind;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TestsRunStage {
    #[default]
    Idle,
    Scan,
    Plan,
    Generate,
    Run,
    Repair,
    Eval,
    Done,
    Failed,
}

impl TestsRunStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Scan => "scan",
            Self::Plan => "plan",
            Self::Generate => "generate",
            Self::Run => "run",
            Self::Repair => "repair",
            Self::Eval => "eval",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestsRunState {
    pub kind: TestKind,
    pub stage: TestsRunStage,
    pub active_symbol: Option<String>,
    pub active_path: Option<String>,
    pub last_error: Option<String>,
    pub plan_items: usize,
    pub note: String,
}

impl Default for TestsRunState {
    fn default() -> Self {
        Self {
            kind: TestKind::Unit,
            stage: TestsRunStage::Idle,
            active_symbol: None,
            active_path: None,
            last_error: None,
            plan_items: 0,
            note: String::new(),
        }
    }
}

impl TestsRunState {
    pub fn new(kind: TestKind) -> Self {
        Self {
            kind,
            ..Self::default()
        }
    }

    pub fn prompt_context(&self) -> String {
        let mut lines = vec![
            format!("tests_run.stage={}", self.stage.as_str()),
            format!("tests_run.kind={}", self.kind.as_str()),
        ];
        if let Some(sym) = &self.active_symbol {
            lines.push(format!("tests_run.active_symbol={sym}"));
        }
        if let Some(path) = &self.active_path {
            lines.push(format!("tests_run.active_path={path}"));
        }
        if self.plan_items > 0 {
            lines.push(format!("tests_run.plan_items={}", self.plan_items));
        }
        if let Some(err) = &self.last_error {
            let clipped: String = err.chars().take(800).collect();
            lines.push(format!("tests_run.last_error={clipped}"));
        }
        if !self.note.is_empty() {
            lines.push(format!("tests_run.note={}", self.note));
        }
        lines.join("\n")
    }
}

fn load_tests_run(root: &Path) -> Result<TestsRunState> {
    let Some(body) = haratsan_core::db::pipeline_state_get(root, "tests_run")? else {
        anyhow::bail!("no tests run state");
    };
    Ok(serde_json::from_str(&body)?)
}

pub fn load_tests_run_opt(root: &Path) -> Option<TestsRunState> {
    load_tests_run(root).ok()
}

pub fn save_tests_run(root: &Path, state: &TestsRunState) -> Result<()> {
    haratsan_core::db::pipeline_state_set(root, "tests_run", &serde_json::to_string(state)?)
}

pub fn update_tests_run(
    root: &Path,
    mut f: impl FnMut(&mut TestsRunState),
) -> Result<TestsRunState> {
    let mut state = load_tests_run_opt(root).unwrap_or_default();
    f(&mut state);
    save_tests_run(root, &state)?;
    Ok(state)
}
