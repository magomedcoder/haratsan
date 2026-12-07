use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::TestKind;
use haratsan_lang::discover::discover;
use haratsan_pipeline::plan::build_plan_with;
use haratsan_pipeline::plan_store::{load_plan, save_plan};
use haratsan_pipeline::repair::load_state as load_repair_state;
use haratsan_pipeline::tests_run::{
    TestsRunStage, TestsRunState, load_tests_run_opt, save_tests_run,
};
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

#[derive(Debug)]
pub struct TestsOverlay {
    root: PathBuf,
    stages: Vec<Stage>,
    body: String,
    scroll: u16,
    kind: TestKind,
}

impl TestsOverlay {
    pub fn open(root: &Path, kind: TestKind) -> Self {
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
                detail: "e / a".into(),
            },
        ];
        let mut body = String::new();

        match discover(root) {
            Ok(profile) => {
                stages[0].status = StageStatus::Ok;
                stages[0].detail = format!(
                    "{} / {} · {}",
                    profile.language.as_str(),
                    profile.package_name,
                    profile.test_command
                );
                stages[1].status = StageStatus::Running;
                match Config::load() {
                    Ok(config) => {
                        let plan: anyhow::Result<_> = load_plan(root).or_else(|_| {
                            let p = build_plan_with(
                                &profile,
                                &config,
                                kind,
                                &haratsan_pipeline::plan::PlanOptions::default(),
                            )?;
                            save_plan(root, &p)?;
                            Ok(p)
                        });
                        match plan {
                            Ok(plan) => {
                                stages[1].status = StageStatus::Ok;
                                stages[1].detail = i18n::tr(
                                    Msg::TestsPlanSummary,
                                    &[
                                        ("n", &plan.items.len().to_string()),
                                        ("kind", kind.as_str()),
                                    ],
                                );
                                body.push_str(&stages[1].detail);
                                body.push('\n');
                                for (i, item) in plan.items.iter().take(24).enumerate() {
                                    body.push_str(&format!(
                                        "  {}. [{}] {}\n",
                                        i + 1,
                                        item.kind.as_str(),
                                        item.target_path.display()
                                    ));
                                }
                                if plan.items.len() > 24 {
                                    body.push_str(&format!("  ... +{}\n", plan.items.len() - 24));
                                }
                                let mut run = load_tests_run_opt(root)
                                    .unwrap_or_else(|| TestsRunState::new(kind));
                                run.kind = kind;
                                run.stage = TestsRunStage::Plan;
                                run.plan_items = plan.items.len();
                                if run.active_symbol.is_none() {
                                    run.active_symbol =
                                        plan.items.first().map(|i| i.gap.symbol.name.clone());
                                }
                                if let Ok(st) = load_repair_state(root) {
                                    run.active_symbol = Some(st.item_symbol);
                                    run.active_path = Some(st.draft.path.display().to_string());
                                    run.last_error = Some(st.error.chars().take(2_000).collect());
                                    run.stage = TestsRunStage::Failed;
                                    stages[3].status = StageStatus::Fail;
                                    stages[3].detail = run
                                        .active_symbol
                                        .clone()
                                        .unwrap_or_else(|| "failing".into());
                                    stages[4].status = StageStatus::Pending;
                                    stages[4].detail = "f".into();
                                }
                                let _ = save_tests_run(root, &run);
                                if let Some(sym) = &run.active_symbol {
                                    body.push_str(&format!("\nactive: {sym}\n"));
                                }
                                if let Some(err) = &run.last_error {
                                    body.push_str(&format!(
                                        "last_error: {}\n",
                                        err.chars().take(240).collect::<String>()
                                    ));
                                }
                            }
                            Err(e) => {
                                stages[1].status = StageStatus::Fail;
                                stages[1].detail = format!("{e:#}");
                                body.push_str(&format!("plan error: {e:#}\n"));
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
                body.push_str(&format!("scan error: {e:#}\n"));
            }
        }

        if body.trim().is_empty() {
            body = i18n::t(Msg::TestsNoPlan).into();
        }

        Self {
            root: root.to_path_buf(),
            stages,
            body,
            scroll: 0,
            kind,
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
        if let Some(run) = load_tests_run_opt(&self.root) {
            prompt.push_str("\n\n# Shared tests run state\n");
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
                let _ = save_tests_run(&self.root, &{
                    let mut s = load_tests_run_opt(&self.root)
                        .unwrap_or_else(|| TestsRunState::new(self.kind));
                    s.stage = TestsRunStage::Generate;
                    s.kind = self.kind;
                    s
                });
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsGeneratePrompt)))
            }
            KeyCode::Char('t') => {
                let _ = save_tests_run(&self.root, &{
                    let mut s = load_tests_run_opt(&self.root)
                        .unwrap_or_else(|| TestsRunState::new(self.kind));
                    s.stage = TestsRunStage::Run;
                    s.kind = self.kind;
                    s
                });
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsRunPrompt)))
            }
            KeyCode::Char('f') => {
                let _ = save_tests_run(&self.root, &{
                    let mut s = load_tests_run_opt(&self.root)
                        .unwrap_or_else(|| TestsRunState::new(self.kind));
                    s.stage = TestsRunStage::Repair;
                    s.kind = self.kind;
                    s
                });
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsFixFailedPrompt)))
            }
            KeyCode::Char('a') | KeyCode::Char('e') | KeyCode::Enter => {
                OverlayAction::TestsRunAgent(self.agent_prompt(i18n::t(Msg::TestsPipelinePrompt)))
            }
            KeyCode::PageUp | KeyCode::Up => {
                self.scroll = self.scroll.saturating_sub(3);
                OverlayAction::None
            }
            KeyCode::PageDown | KeyCode::Down => {
                self.scroll = self.scroll.saturating_add(3);
                OverlayAction::None
            }
            _ => OverlayAction::None,
        }
    }
}
