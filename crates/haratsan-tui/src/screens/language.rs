use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::Locale;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum LanguageAction {
    None,
    Quit,
    Chosen(Locale),
}

/// First-launch language picker. Labels are bilingual on purpose (locale not chosen yet).
pub struct LanguageScreen {
    selected: usize,
    /// Path to open after locale is chosen (from CLI), if any.
    pub pending_path: Option<PathBuf>,
}

impl LanguageScreen {
    pub fn new(pending_path: Option<PathBuf>) -> Self {
        Self {
            selected: 0,
            pending_path,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> LanguageAction {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => LanguageAction::Quit,
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
                LanguageAction::None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.selected < 1 {
                    self.selected += 1;
                }
                LanguageAction::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let locale = if self.selected == 0 {
                    Locale::En
                } else {
                    Locale::Ru
                };
                LanguageAction::Chosen(locale)
            }
            KeyCode::Char('1') => LanguageAction::Chosen(Locale::En),
            KeyCode::Char('2') => LanguageAction::Chosen(Locale::Ru),
            _ => LanguageAction::None,
        }
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Length(2),
                Constraint::Min(1),
            ])
            .split(area);

        let title = Paragraph::new(Line::from(vec![Span::styled(
            "Language / Язык",
            theme.accent_style().add_modifier(Modifier::BOLD),
        )]))
        .style(theme.base());
        frame.render_widget(title, chunks[0]);

        let hint = Paragraph::new(Line::from(Span::styled(
            "↑↓ Enter · 1 English · 2 Русский · Esc quit",
            theme.muted(),
        )))
        .style(theme.base());
        frame.render_widget(hint, chunks[1]);

        self.draw_option(frame, chunks[2], theme, 0, "English");
        self.draw_option(frame, chunks[3], theme, 1, "Русский");
    }

    fn draw_option(
        &self,
        frame: &mut Frame<'_>,
        area: Rect,
        theme: &Theme,
        idx: usize,
        label: &str,
    ) {
        let selected = self.selected == idx;
        let mark = if selected { "›" } else { " " };
        let style = if selected {
            theme.selected_accent()
        } else {
            theme.base()
        };
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(format!("{mark}  {label}"), style)))
                .style(theme.base()),
            area,
        );
    }
}
