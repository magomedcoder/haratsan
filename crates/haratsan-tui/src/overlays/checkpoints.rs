use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_agent::Checkpoints;
use haratsan_core::diff::unified;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::store::project_path;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct CheckpointOverlay {
    root: PathBuf,
    turns: Vec<(u64, String, usize)>,
    selected: usize,
    preview: String,
    scroll: u16,
}

impl CheckpointOverlay {
    pub fn open(root: &Path) -> Self {
        let dir = project_path(root, "checkpoints");
        let store = Checkpoints::new(root, Some(dir));
        let turns = store
            .list()
            .into_iter()
            .rev()
            .map(|t| (t.id, t.prompt, t.files.len()))
            .collect::<Vec<_>>();
        let mut overlay = Self {
            root: root.to_path_buf(),
            turns,
            selected: 0,
            preview: String::new(),
            scroll: 0,
        };
        overlay.refresh_preview();
        overlay
    }

    fn store(&self) -> Checkpoints {
        Checkpoints::new(&self.root, Some(project_path(&self.root, "checkpoints")))
    }

    fn refresh_preview(&mut self) {
        let Some((id, prompt, _)) = self.turns.get(self.selected) else {
            self.preview = i18n::t(Msg::RewindListEmpty).into();
            return;
        };
        let files = self.store().turn_files(*id);
        let mut text = format!("#{id}  {prompt}\n\n");
        if files.is_empty() {
            text.push_str("(no file deltas)\n");
        }
        for (path, old, new) in files.into_iter().take(8) {
            let diff = unified(&path, &old, &new);
            text.push_str(&diff);
            text.push('\n');
        }
        self.preview = text;
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let mut lines = Vec::new();
        for (i, (id, prompt, n)) in self.turns.iter().enumerate() {
            let mark = if i == self.selected { "›" } else { " " };
            let style = if i == self.selected {
                theme.accent_style()
            } else {
                theme.base()
            };
            lines.push(Line::from(Span::styled(
                format!("{mark} #{id}  {prompt}  ({n} files)"),
                style,
            )));
        }
        lines.push(Line::from(Span::raw("")));
        for l in self.preview.lines() {
            let style = if l.starts_with('+') && !l.starts_with("+++") {
                theme.diff_added()
            } else if l.starts_with('-') && !l.starts_with("---") {
                theme.diff_removed()
            } else {
                theme.muted()
            };
            lines.push(Line::from(Span::styled(l.to_string(), style)));
        }
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            i18n::t(Msg::CheckpointOverlayFooter),
            theme.muted(),
        )));
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(i18n::t(Msg::CheckpointOverlayTitle))
                        .border_style(theme.border_block(true))
                        .style(theme.raised()),
                ),
            area,
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => OverlayAction::Close,
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                self.refresh_preview();
                OverlayAction::None
            }
            KeyCode::Down => {
                if !self.turns.is_empty() {
                    self.selected = (self.selected + 1).min(self.turns.len() - 1);
                }
                self.refresh_preview();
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
            KeyCode::Enter => {
                if let Some((id, _, _)) = self.turns.get(self.selected) {
                    OverlayAction::RestoreCheckpoint(*id)
                } else {
                    OverlayAction::Close
                }
            }
            _ => OverlayAction::None,
        }
    }
}
