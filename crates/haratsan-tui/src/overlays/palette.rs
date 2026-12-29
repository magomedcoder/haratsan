use super::OverlayAction;
use crate::keybinds::Keybinds;
use crate::screens::slash_table::{SLASH_CMDS, slash_desc};
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::{self, Msg};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

#[derive(Debug)]
pub struct PaletteOverlay {
    query: String,
    selected: usize,
}

impl PaletteOverlay {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            selected: 0,
        }
    }

    fn items(&self) -> Vec<(String, String, PalettePick)> {
        let q = self.query.to_ascii_lowercase();
        let mut out = Vec::new();
        for cmd in SLASH_CMDS {
            let label = format!("/{cmd}");
            let desc = slash_desc(cmd).to_string();
            if q.is_empty() || label.contains(&q) || desc.to_ascii_lowercase().contains(&q) {
                out.push((label, desc, PalettePick::Slash((*cmd).to_string())));
            }
        }
        let binds = Keybinds::load();
        for (key, action) in binds.entries() {
            if q.is_empty() || key.to_ascii_lowercase().contains(&q) || action.contains(&q) {
                out.push((key, action.clone(), PalettePick::Keybind(action)));
            }
        }
        out
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let items = self.items();
        let mut lines = vec![Line::from(Span::styled(
            format!("> {}", self.query),
            theme.accent_style(),
        ))];
        if items.is_empty() {
            lines.push(Line::from(Span::styled(
                i18n::t(Msg::PopupNoMatches),
                theme.muted(),
            )));
        } else {
            for (i, (label, desc, _)) in items.iter().enumerate().take(16) {
                let style = if i == self.selected {
                    theme.accent_style()
                } else {
                    theme.base()
                };
                lines.push(Line::from(Span::styled(format!("{label}  {desc}"), style)));
            }
        }
        frame.render_widget(
            Paragraph::new(lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(i18n::t(Msg::PaletteTitle))
                    .border_style(theme.border_block(true))
                    .style(theme.base()),
            ),
            area,
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        let items = self.items();
        match key.code {
            KeyCode::Esc => OverlayAction::Close,
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                OverlayAction::None
            }
            KeyCode::Down => {
                if self.selected + 1 < items.len() {
                    self.selected += 1;
                }
                OverlayAction::None
            }
            KeyCode::Backspace => {
                self.query.pop();
                self.selected = 0;
                OverlayAction::None
            }
            KeyCode::Char(c) if !c.is_control() => {
                self.query.push(c);
                self.selected = 0;
                OverlayAction::None
            }
            KeyCode::Enter => {
                if let Some((_, _, pick)) = items.get(self.selected) {
                    match pick {
                        PalettePick::Slash(cmd) => OverlayAction::RunSlash(cmd.clone()),
                        PalettePick::Keybind(name) => OverlayAction::RunKeybind(name.clone()),
                    }
                } else {
                    OverlayAction::None
                }
            }
            _ => OverlayAction::None,
        }
    }
}

#[derive(Debug, Clone)]
enum PalettePick {
    Slash(String),
    Keybind(String),
}
