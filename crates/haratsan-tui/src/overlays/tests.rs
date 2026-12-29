use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::{Draft, TestKind};
use haratsan_lang::coverage;
use haratsan_lang::discover::discover;
use haratsan_pipeline::failed::{FailedTest, load_failed};
use haratsan_pipeline::flaky::{
    is_flaky, is_quarantined, load_quarantine, quarantine, unquarantine,
};
use haratsan_pipeline::plan::{PlanOptions, build_plan_with};
use haratsan_pipeline::plan_store::{load_plan, save_plan};
use haratsan_pipeline::repair::load_state as load_repair_state;
use haratsan_pipeline::tests_run::{
    TestsRunStage, TestsRunState, load_tests_run_opt, save_tests_run,
};
use haratsan_pipeline::validate::validate_draft;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageStatus {
    Pending,
    Running,
    Ok,
    Fail,
    Skip,
}

impl StageStatus {
    fn glyph(self) -> &'static str {
        match self {
            Self::Pending => i18n::t(Msg::TestsStatusPending),
            Self::Running => i18n::t(Msg::TestsStatusRunning),
            Self::Ok => i18n::t(Msg::TestsStatusOk),
            Self::Fail => i18n::t(Msg::TestsStatusFail),
            Self::Skip => i18n::t(Msg::TestsStatusSkip),
        }
    }
}

#[derive(Debug)]
struct Stage {
    name: Msg,
    status: StageStatus,
    detail: String,
}

#[derive(Debug, Clone)]
struct Row {
    symbol: String,
    path: String,
    kind: TestKind,
    failed: bool,
}

#[derive(Debug)]
pub struct TestsOverlay {
    root: PathBuf,
    stages: Vec<Stage>,
    body: String,
    rows: Vec<Row>,
    selected: usize,
    detail: String,
    scroll: u16,
    kind: TestKind,
}

impl TestsOverlay {
    pub fn open(root: &Path, kind: TestKind) -> Self {
        let mut overlay = Self {
            root: root.to_path_buf(),
            stages: Vec::new(),
            body: String::new(),
            rows: Vec::new(),
            selected: 0,
            detail: String::new(),
            scroll: 0,
            kind,
        };
        overlay.reload();
        overlay
    }

    fn reload(&mut self) {
        let mut stages = vec![
            Stage {
                name: Msg::TestsStageScan,
                status: StageStatus::Running,
                detail: String::new(),
            },
            Stage {
                name: Msg::TestsStagePlan,
                status: StageStatus::Pending,
                detail: String::new(),
            },
            Stage {
                name: Msg::TestsStageGenerate,
                status: StageStatus::Skip,
                detail: "g".into(),
            },
            Stage {
                name: Msg::TestsStageRun,
                status: StageStatus::Skip,
                detail: "t".into(),
            },
            Stage {
                name: Msg::TestsStageRepair,
                status: StageStatus::Skip,
                detail: "f".into(),
            },
            Stage {
                name: Msg::TestsStageEval,
                status: StageStatus::Skip,
                detail: "e".into(),
            },
        ];
        let mut body = String::new();
        let mut rows = Vec::new();

        match discover(&self.root) {
            Ok(profile) => {
                stages[0].status = StageStatus::Ok;
                stages[0].detail = format!(
                    "{} / {} · {}",
                    profile.language.as_str(),
                    profile.package_name,
                    profile.test_command
                );
                if self.kind == TestKind::Ui {
                    stages[0].detail.push_str(&format!(
                        " · ui={} ready={}",
                        profile.ui_framework.as_deref().unwrap_or("-"),
                        profile.ui_ready
                    ));
                }
                if self.kind == TestKind::Contract {
                    stages[0]
                        .detail
                        .push_str(&format!(" · contract={}", profile.capabilities.contract));
                }
                stages[1].status = StageStatus::Running;
                match Config::load() {
                    Ok(config) => {
                        let plan: anyhow::Result<_> = match load_plan(&self.root) {
                            Ok(p)
                                if self.kind == TestKind::All
                                    || p.items.iter().any(|i| i.kind == self.kind) =>
                            {
                                Ok(p)
                            }
                            _ => match build_plan_with(
                                &profile,
                                &config,
                                self.kind,
                                &PlanOptions::default(),
                            ) {
                                Ok(p) => match save_plan(&self.root, &p) {
                                    Ok(()) => Ok(p),
                                    Err(e) => Err(e),
                                },
                                Err(e) => Err(e),
                            },
                        };
                        match plan {
                            Ok(plan) => {
                                stages[1].status = StageStatus::Ok;
                                stages[1].detail = i18n::tr(
                                    Msg::TestsPlanSummary,
                                    &[
                                        ("n", &plan.items.len().to_string()),
                                        ("kind", self.kind.as_str()),
                                    ],
                                );
                                for item in plan.items.iter().take(40) {
                                    rows.push(Row {
                                        symbol: item.gap.symbol.name.clone(),
                                        path: item.target_path.display().to_string(),
                                        kind: item.kind,
                                        failed: false,
                                    });
                                }
                                let mut run = load_tests_run_opt(&self.root)
                                    .unwrap_or_else(|| TestsRunState::new(self.kind));
                                run.kind = self.kind;
                                run.stage = TestsRunStage::Plan;
                                run.plan_items = plan.items.len();
                                if run.active_symbol.is_none() {
                                    run.active_symbol =
                                        plan.items.first().map(|i| i.gap.symbol.name.clone());
                                }
                                if let Ok(st) = load_repair_state(&self.root) {
                                    run.active_symbol = Some(st.item_symbol);
                                    run.active_path = Some(st.draft.path.display().to_string());
                                    run.last_error = Some(st.error.chars().take(2_000).collect());
                                    run.stage = TestsRunStage::Failed;
                                    stages[3].status = StageStatus::Fail;
                                    stages[4].status = StageStatus::Pending;
                                }
                                let _ = save_tests_run(&self.root, &run);
                            }
                            Err(e) => {
                                stages[1].status = StageStatus::Fail;
                                stages[1].detail = format!("{e:#}");
                            }
                        }
                    }
                    Err(e) => {
                        stages[1].status = StageStatus::Fail;
                        stages[1].detail = format!("{e:#}");
                    }
                }
            }
            Err(e) => {
                stages[0].status = StageStatus::Fail;
                stages[0].detail = format!("{e:#}");
            }
        }

        let failed = load_failed(&self.root);
        if !failed.is_empty() {
            body.push_str("failed:\n");
            for f in &failed {
                if let Some(row) = rows
                    .iter_mut()
                    .find(|r| r.path == f.path || r.symbol == f.symbol)
                {
                    row.failed = true;
                } else {
                    rows.insert(
                        0,
                        Row {
                            symbol: f.symbol.clone(),
                            path: f.path.clone(),
                            kind: f.kind,
                            failed: true,
                        },
                    );
                }
                body.push_str(&format!(
                    "  ✗ [{}] {}  {}\n",
                    f.kind.as_str(),
                    f.symbol,
                    f.path
                ));
            }
        }

        let q = load_quarantine(&self.root);
        if !q.is_empty() {
            body.push_str("quarantine:\n");
            for p in &q {
                body.push_str(&format!("  {p}\n"));
            }
        }

        if rows.is_empty() && body.trim().is_empty() {
            body = i18n::t(Msg::TestsNoPlan).into();
        }

        self.stages = stages;
        self.body = body;
        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        self.refresh_detail();
    }

    fn selected_row(&self) -> Option<&Row> {
        self.rows.get(self.selected)
    }

    fn refresh_detail(&mut self) {
        let Some(row) = self.selected_row().cloned() else {
            self.detail.clear();
            return;
        };
        let mut text = format!("{}  [{}]  {}\n", row.symbol, row.kind.as_str(), row.path);
        if is_quarantined(&self.root, &row.path) {
            text.push_str("quarantined\n");
        }
        if is_flaky(&self.root, &row.path) {
            text.push_str("flaky: mixed pass/fail\n");
        }
        if let Some(fail) = load_failed(&self.root)
            .into_iter()
            .find(|f| f.path == row.path || f.symbol == row.symbol)
        {
            text.push_str(&fail.stack);
            text.push('\n');
            text.push_str(&fail.error.chars().take(800).collect::<String>());
        }
        self.detail = text;
        self.persist_active(&row);
    }

    fn persist_active(&self, row: &Row) {
        let _ = save_tests_run(&self.root, &{
            let mut s =
                load_tests_run_opt(&self.root).unwrap_or_else(|| TestsRunState::new(self.kind));
            s.kind = self.kind;
            s.active_symbol = Some(row.symbol.clone());
            s.active_path = Some(row.path.clone());
            s
        });
    }

    fn eval_coverage(&mut self) {
        let mut text = String::from("eval coverage\n");
        if let Some(path) = coverage::discover_coverage_file(&self.root) {
            match coverage::load_coverage(&path) {
                Ok(uncovered) => {
                    let n: usize = uncovered.values().map(|s| s.len()).sum();
                    text.push_str(&format!("{} · uncovered lines: {n}\n", path.display()));
                    if let Ok(plan) = load_plan(&self.root) {
                        for item in plan.items.iter().take(12) {
                            if item.gap.uncovered_lines > 0 {
                                text.push_str(&format!(
                                    "  {}  uncovered {}\n",
                                    item.gap.symbol.name, item.gap.uncovered_lines
                                ));
                            }
                        }
                    }
                }
                Err(e) => text.push_str(&format!("{e:#}\n")),
            }
        } else {
            text.push_str("no lcov/cobertura file found\n");
        }
        self.detail = text;
        let _ = save_tests_run(&self.root, &{
            let mut s =
                load_tests_run_opt(&self.root).unwrap_or_else(|| TestsRunState::new(self.kind));
            s.stage = TestsRunStage::Eval;
            s
        });
    }

    fn reproduce_selected(&mut self) {
        let error = self
            .selected_row()
            .and_then(|row| {
                load_failed(&self.root)
                    .into_iter()
                    .find(|f| f.path == row.path || f.symbol == row.symbol)
                    .map(|f: FailedTest| f.error)
            })
            .or_else(|| load_repair_state(&self.root).ok().map(|s| s.error))
            .unwrap_or_default();
        let Ok(profile) = discover(&self.root) else {
            return;
        };
        let Ok(config) = Config::load() else {
            return;
        };
        let frames = haratsan_core::stacktrace::parse_stacktrace(&error);
        let opts = PlanOptions {
            bug_text: Some(error),
            stack_frames: frames,
            reproduce_only: true,
            ..PlanOptions::default()
        };
        match build_plan_with(&profile, &config, self.kind, &opts) {
            Ok(plan) => {
                let _ = save_plan(&self.root, &plan);
                self.detail = format!("reproduce plan: {} item(s)", plan.items.len());
                self.reload();
            }
            Err(e) => self.detail = format!("{e:#}"),
        }
    }

    fn rerun_selected(&mut self) {
        let Some(row) = self.selected_row().cloned() else {
            return;
        };
        if is_quarantined(&self.root, &row.path) {
            self.detail = format!("quarantined: {}", row.path);
            return;
        }
        let Ok(profile) = discover(&self.root) else {
            return;
        };
        let Ok(config) = Config::load() else {
            return;
        };
        let content = std::fs::read_to_string(self.root.join(&row.path)).unwrap_or_default();
        let draft = Draft {
            path: row.path.clone().into(),
            content,
            kind: row.kind,
            symbol_name: row.symbol.clone(),
            filter_name: String::new(),
            append: false,
        };
        match validate_draft(&profile, &config, &draft) {
            Ok(result) => {
                let _ = haratsan_pipeline::flaky::record_run(&self.root, &row.path, result.ok);
                if result.ok {
                    let _ = haratsan_pipeline::failed::clear_path(&self.root, &row.path);
                    self.detail = format!("re-run ok: {}", result.command);
                } else {
                    let err = format!("{}\n{}", result.stdout, result.stderr);
                    let _ = haratsan_pipeline::failed::record_failure(
                        &self.root,
                        FailedTest {
                            symbol: row.symbol.clone(),
                            path: row.path.clone(),
                            kind: row.kind,
                            error: err.chars().take(2_000).collect(),
                            stack: haratsan_pipeline::failed::stack_from_error(&err),
                        },
                    );
                    self.detail = format!(
                        "re-run fail:\n{}",
                        err.chars().take(1_200).collect::<String>()
                    );
                }
                self.reload();
            }
            Err(e) => self.detail = format!("{e:#}"),
        }
    }

    fn stage_lines(&self, theme: &Theme) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        lines.push(Line::from(Span::styled(
            self.root.display().to_string(),
            theme.muted(),
        )));
        lines.push(Line::from(Span::raw("")));
        for s in &self.stages {
            let glyph = s.status.glyph();
            let style = match s.status {
                StageStatus::Ok => theme.info_style(),
                StageStatus::Fail => theme.error_style(),
                StageStatus::Running => theme.accent_style(),
                StageStatus::Skip | StageStatus::Pending => theme.muted(),
            };
            let detail = if s.detail.is_empty() {
                String::new()
            } else {
                format!(" - {}", s.detail.chars().take(72).collect::<String>())
            };
            lines.push(Line::from(Span::styled(
                format!(" {} {}{}", glyph, i18n::t(s.name), detail),
                style,
            )));
        }
        lines.push(Line::from(Span::raw("")));
        for l in self.body.lines() {
            lines.push(Line::from(Span::styled(l.to_string(), theme.base())));
        }
        lines.push(Line::from(Span::raw("")));
        for (i, row) in self.rows.iter().enumerate() {
            let mark = if i == self.selected { "›" } else { " " };
            let fail = if row.failed { "✗" } else { "·" };
            let style = if i == self.selected {
                theme.accent_style()
            } else if row.failed {
                theme.error_style()
            } else {
                theme.base()
            };
            lines.push(Line::from(Span::styled(
                format!(
                    "{mark} {fail} [{}] {}  {}",
                    row.kind.as_str(),
                    row.symbol,
                    row.path
                ),
                style,
            )));
        }
        if !self.detail.is_empty() {
            lines.push(Line::from(Span::raw("")));
            for l in self.detail.lines() {
                lines.push(Line::from(Span::styled(l.to_string(), theme.muted())));
            }
        }
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            i18n::t(Msg::TestsOverlayFooter),
            theme.muted(),
        )));
        lines
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let lines = self.stage_lines(theme);
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(
                            "{}[{}] ",
                            i18n::t(Msg::TestsOverlayTitle),
                            self.kind.as_str()
                        ))
                        .border_style(theme.border_block(true))
                        .style(theme.raised()),
                ),
            area,
        );
    }

    fn agent_prompt(&self, base: &str) -> String {
        let mut prompt = base.to_string();
        if let Some(row) = self.selected_row() {
            prompt.push_str(&format!(
                "\n\nSelected: symbol={} kind={} path={}\n",
                row.symbol,
                row.kind.as_str(),
                row.path
            ));
        }
        if let Some(run) = load_tests_run_opt(&self.root) {
            prompt.push_str("\n# Shared tests run state\n");
            prompt.push_str(&run.prompt_context());
            prompt.push('\n');
            prompt.push_str(
                "Continue this same tests run (do not start a parallel plan). Prefer active_symbol/path and last_error above.\n",
            );
        }
        prompt
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => OverlayAction::Close,
            KeyCode::Char('g') => {
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsGeneratePrompt)))
            }
            KeyCode::Char('t') => {
                self.rerun_selected();
                OverlayAction::None
            }
            KeyCode::Char('T') => {
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsRunPrompt)))
            }
            KeyCode::Char('f') => {
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsFixFailedPrompt)))
            }
            KeyCode::Char('r') => {
                self.reproduce_selected();
                OverlayAction::None
            }
            KeyCode::Char('e') | KeyCode::Char('a') => {
                self.eval_coverage();
                OverlayAction::None
            }
            KeyCode::Enter => {
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsPipelinePrompt)))
            }
            KeyCode::Char('Q') => {
                if let Some(row) = self.selected_row() {
                    let _ = quarantine(&self.root, &row.path);
                    self.reload();
                }
                OverlayAction::None
            }
            KeyCode::Char('u') => {
                if let Some(row) = self.selected_row() {
                    let _ = unquarantine(&self.root, &row.path);
                    self.reload();
                }
                OverlayAction::None
            }
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                self.refresh_detail();
                OverlayAction::None
            }
            KeyCode::Down => {
                if !self.rows.is_empty() {
                    self.selected = (self.selected + 1).min(self.rows.len() - 1);
                }
                self.refresh_detail();
                OverlayAction::None
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(3);
                OverlayAction::None
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(3);
                OverlayAction::None
            }
            _ => OverlayAction::None,
        }
    }
}
