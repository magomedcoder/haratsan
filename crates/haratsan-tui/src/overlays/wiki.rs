use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::{self, Msg};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
enum StageMark {
    Ok,
    Missing,
}

#[derive(Debug)]
struct StageRow {
    name: Msg,
    mark: StageMark,
    detail: String,
}

#[derive(Debug)]
pub struct WikiOverlay {
    root: PathBuf,
    stages: Vec<StageRow>,
    scroll: u16,
}

impl WikiOverlay {
    pub fn from_root(root: &Path) -> Self {
        let mut stages = Vec::new();

        let sync = match haratsan_wiki::load_source(root) {
            Ok(Some(src)) => {
                let pages = haratsan_wiki::load_index(root)
                    .map(|i| i.pages.len())
                    .unwrap_or(0);
                StageRow {
                    name: Msg::WikiStageSync,
                    mark: StageMark::Ok,
                    detail: i18n::tr(
                        Msg::WikiStageDone,
                        &[("detail", &format!("{:?} · {pages} pages", src.kind))],
                    ),
                }
            }
            Ok(None) => StageRow {
                name: Msg::WikiStageSync,
                mark: StageMark::Missing,
                detail: i18n::t(Msg::WikiStageMissing).into(),
            },
            Err(e) => StageRow {
                name: Msg::WikiStageSync,
                mark: StageMark::Missing,
                detail: format!("{e:#}"),
            },
        };
        stages.push(sync);

        let scenarios = haratsan_wiki::load_scenarios(root).ok();
        let analyze = match &scenarios {
            Some(s) if !s.scenarios.is_empty() => StageRow {
                name: Msg::WikiStageAnalyze,
                mark: StageMark::Ok,
                detail: i18n::tr(
                    Msg::WikiStageDone,
                    &[("detail", &format!("{} scenarios", s.scenarios.len()))],
                ),
            },
            Some(_) => StageRow {
                name: Msg::WikiStageAnalyze,
                mark: StageMark::Missing,
                detail: "0 scenarios".into(),
            },
            None => StageRow {
                name: Msg::WikiStageAnalyze,
                mark: StageMark::Missing,
                detail: i18n::t(Msg::WikiStageMissing).into(),
            },
        };
        stages.push(analyze);

        let plan_n = haratsan_wiki::plan_items_from_wiki(root, None, 50)
            .map(|p| p.len())
            .unwrap_or(0);
        stages.push(StageRow {
            name: Msg::WikiStagePlan,
            mark: if plan_n > 0 {
                StageMark::Ok
            } else {
                StageMark::Missing
            },
            detail: if plan_n > 0 {
                i18n::tr(
                    Msg::WikiStageDone,
                    &[("detail", &format!("{plan_n} plan items"))],
                )
            } else {
                i18n::t(Msg::WikiStageMissing).into()
            },
        });

        stages.push(StageRow {
            name: Msg::WikiStageRun,
            mark: if plan_n > 0 {
                StageMark::Ok
            } else {
                StageMark::Missing
            },
            detail: if plan_n > 0 {
                i18n::tr(
                    Msg::WikiStageDone,
                    &[("detail", "ready - /wiki run <url|path>")],
                )
            } else {
                i18n::t(Msg::WikiStageMissing).into()
            },
        });

        Self {
            root: root.to_path_buf(),
            stages,
            scroll: 0,
        }
    }

    pub fn refresh(&mut self) {
        *self = Self::from_root(&self.root);
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let mut lines = vec![
            Line::from(Span::styled(self.root.display().to_string(), theme.muted())),
            Line::from(Span::raw("")),
        ];
        for s in &self.stages {
            let (glyph, style) = match s.mark {
                StageMark::Ok => ("✓", theme.info_style()),
                StageMark::Missing => ("·", theme.warning_style()),
            };
            lines.push(Line::from(Span::styled(
                format!(" {} {} - {}", glyph, i18n::t(s.name), s.detail),
                style,
            )));
        }
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            i18n::t(Msg::WikiOverlayFooter),
            theme.muted(),
        )));
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(i18n::t(Msg::WikiOverlayTitle))
                        .border_style(theme.border_block(true))
                        .style(theme.raised()),
                ),
            area,
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => OverlayAction::Close,
            KeyCode::Char('r') => {
                self.refresh();
                OverlayAction::None
            }
            KeyCode::Char('a') => OverlayAction::WikiAnalyze,
            KeyCode::Char('p') => OverlayAction::WikiPlan,
            KeyCode::Char('d') => OverlayAction::WikiDrift,
            KeyCode::Char('u') => OverlayAction::WikiUpdate,
            KeyCode::Enter => OverlayAction::WikiHelp,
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
