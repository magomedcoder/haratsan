use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::diff::{
    DiffLineKind, FileDiff, annotate, apply_line_selection, parse_unified, split_pairs,
    write_selected,
};
use haratsan_core::i18n::{self, Msg};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffScope {
    Turn,
    Working,
    Branch,
    Committed,
}

impl DiffScope {
    fn next(self) -> Self {
        match self {
            Self::Turn => Self::Working,
            Self::Working => Self::Branch,
            Self::Branch => Self::Committed,
            Self::Committed => Self::Turn,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Turn => "turn",
            Self::Working => "working",
            Self::Branch => "branch",
            Self::Committed => "committed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiffView {
    Unified,
    Split,
}

#[derive(Debug)]
pub struct DiffOverlay {
    pub title: String,
    root: PathBuf,
    scope: DiffScope,
    view: DiffView,
    files: Vec<FileDiff>,
    file_idx: usize,
    line_idx: usize,
    scroll: u16,
    selected: HashSet<usize>,
    focus_tree: bool,
    status: String,
    findings: Vec<(String, String)>,
}

impl DiffOverlay {
    pub fn from_git(root: &Path) -> Self {
        let mut overlay = Self {
            title: i18n::t(Msg::DiffTitle).into(),
            root: root.to_path_buf(),
            scope: DiffScope::Working,
            view: DiffView::Unified,
            files: Vec::new(),
            file_idx: 0,
            line_idx: 0,
            scroll: 0,
            selected: HashSet::new(),
            focus_tree: true,
            status: String::new(),
            findings: Vec::new(),
        };
        overlay.reload();
        overlay
    }

    fn git_text(&self, args: &[&str]) -> String {
        Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_else(|_| i18n::t(Msg::DiffUnavailable).into())
    }

    fn reload(&mut self) {
        self.files = match self.scope {
            DiffScope::Turn => last_turn_files(&self.root),
            DiffScope::Working => parse_unified(&self.git_text(&["diff", "HEAD"])),
            DiffScope::Branch => {
                let base = merge_base(&self.root).unwrap_or_else(|| "HEAD".into());
                parse_unified(&self.git_text(&["diff", &format!("{base}...HEAD")]))
            }
            DiffScope::Committed => parse_unified(&self.git_text(&["show", "--format=", "HEAD"])),
        };
        if self.files.is_empty() {
            self.status = i18n::t(Msg::DiffClean).into();
        } else {
            self.status.clear();
        }
        self.file_idx = self.file_idx.min(self.files.len().saturating_sub(1));
        self.line_idx = 0;
        self.scroll = 0;
        self.selected.clear();
        self.title = format!("{} · {}", i18n::t(Msg::DiffTitle), self.scope.label());
        self.load_findings();
    }

    fn load_findings(&mut self) {
        self.findings.clear();
        let Ok(profile) = haratsan_lang::discover::discover(&self.root) else {
            return;
        };
        let Ok(cfg) = haratsan_core::config::Config::load() else {
            return;
        };
        let Ok(report) =
            haratsan_security::scan_with_config(&profile, &cfg.security, Some(cfg.security.deep))
        else {
            return;
        };
        for file in &self.files {
            for f in &report.findings {
                let p = f.path.to_string_lossy();
                if p == file.path || p.ends_with(&file.path) || file.path.ends_with(p.as_ref()) {
                    self.findings.push((
                        file.path.clone(),
                        format!(
                            "[{}] {}:{} {}",
                            f.severity.as_str(),
                            f.path.display(),
                            f.start_line,
                            f.title
                        ),
                    ));
                }
            }
        }
    }

    fn current_file(&self) -> Option<&FileDiff> {
        self.files.get(self.file_idx)
    }

    fn current_lines(&self) -> Vec<haratsan_core::diff::DiffLine> {
        self.current_file()
            .map(|f| annotate(&f.old, &f.new))
            .unwrap_or_default()
    }

    fn can_edit(&self) -> bool {
        matches!(self.scope, DiffScope::Turn | DiffScope::Working)
    }

    fn apply_selection(&mut self, reject_selected: bool) {
        if !self.can_edit() {
            self.status = i18n::t(Msg::DiffReadonlyScope).into();
            return;
        }
        let Some(file) = self.current_file().cloned() else {
            return;
        };
        let selected = if self.selected.is_empty() {
            let mut all = HashSet::new();
            for (i, line) in annotate(&file.old, &file.new).iter().enumerate() {
                if matches!(line.kind, DiffLineKind::Add | DiffLineKind::Del) {
                    all.insert(i);
                }
            }
            all
        } else {
            self.selected.clone()
        };
        if write_selected(&self.root, &file, &selected, reject_selected).is_ok() {
            self.status = if reject_selected {
                i18n::t(Msg::DiffRejected).into()
            } else {
                i18n::t(Msg::DiffApplied).into()
            };
            self.reload();
        } else {
            self.status = i18n::t(Msg::DiffUnavailable).into();
        }
        let _ = apply_line_selection;
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(28), Constraint::Percentage(72)])
            .split(area);
        let tree: Vec<Line> = if self.files.is_empty() {
            vec![Line::from(Span::styled(
                i18n::t(Msg::DiffClean),
                theme.muted(),
            ))]
        } else {
            self.files
                .iter()
                .enumerate()
                .map(|(i, f)| {
                    let mark = if i == self.file_idx { "› " } else { "  " };
                    let style = if i == self.file_idx {
                        theme.accent_style()
                    } else {
                        theme.base()
                    };
                    Line::from(Span::styled(format!("{mark}{}", f.path), style))
                })
                .collect()
        };
        frame.render_widget(
            Paragraph::new(tree).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(i18n::t(Msg::DiffFiles))
                    .border_style(theme.border_block(self.focus_tree))
                    .style(theme.base()),
            ),
            chunks[0],
        );

        let mut body = if let Some(file) = self.current_file() {
            match self.view {
                DiffView::Unified => annotate(&file.old, &file.new)
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| {
                        let selected = self.selected.contains(&i);
                        let cursor = i == self.line_idx;
                        let mut style = match line.kind {
                            DiffLineKind::Add => theme.diff_added(),
                            DiffLineKind::Del => theme.diff_removed(),
                            DiffLineKind::Hunk => theme.info_style(),
                            _ => theme.base(),
                        };
                        if selected || cursor {
                            style = theme.accent_style();
                        }
                        let mark = if selected { "●" } else { " " };
                        Line::from(Span::styled(format!("{mark}{}", line.text), style))
                    })
                    .collect(),
                DiffView::Split => split_pairs(&file.old, &file.new)
                    .into_iter()
                    .map(|(l, r)| {
                        Line::from(vec![
                            Span::styled(format!("{l:<40}"), theme.diff_removed()),
                            Span::styled(" │ ", theme.faint()),
                            Span::styled(r, theme.diff_added()),
                        ])
                    })
                    .collect(),
            }
        } else {
            vec![Line::from(self.status.clone())]
        };
        if let Some(file) = self.current_file() {
            let hits: Vec<_> = self
                .findings
                .iter()
                .filter(|(p, _)| p == &file.path)
                .map(|(_, t)| t.clone())
                .collect();
            if !hits.is_empty() {
                body.insert(
                    0,
                    Line::from(Span::styled("security:", theme.warning_style())),
                );
                for (i, hit) in hits.into_iter().enumerate() {
                    body.insert(i + 1, Line::from(Span::styled(hit, theme.warning_style())));
                }
            }
        }
        let chrome = i18n::tr(Msg::DiffOverlayChrome, &[("title", self.title.trim())]);
        frame.render_widget(
            Paragraph::new(body)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(chrome)
                        .border_style(theme.border_block(!self.focus_tree))
                        .style(theme.base()),
                ),
            chunks[1],
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc => OverlayAction::Close,
            KeyCode::Tab => {
                self.focus_tree = !self.focus_tree;
                OverlayAction::None
            }
            KeyCode::Char('1') => {
                self.scope = DiffScope::Turn;
                self.reload();
                OverlayAction::None
            }
            KeyCode::Char('2') => {
                self.scope = DiffScope::Working;
                self.reload();
                OverlayAction::None
            }
            KeyCode::Char('3') => {
                self.scope = DiffScope::Branch;
                self.reload();
                OverlayAction::None
            }
            KeyCode::Char('4') => {
                self.scope = DiffScope::Committed;
                self.reload();
                OverlayAction::None
            }
            KeyCode::Char('s') | KeyCode::Char('S') => {
                self.scope = self.scope.next();
                self.reload();
                OverlayAction::None
            }
            KeyCode::Char('u') => {
                self.view = DiffView::Unified;
                OverlayAction::None
            }
            KeyCode::Char('v') => {
                self.view = DiffView::Split;
                OverlayAction::None
            }
            KeyCode::Char(' ') => {
                if !self.focus_tree {
                    if !self.selected.insert(self.line_idx) {
                        self.selected.remove(&self.line_idx);
                    }
                }
                OverlayAction::None
            }
            KeyCode::Char('r') => {
                self.apply_selection(true);
                OverlayAction::None
            }
            KeyCode::Char('a') => {
                self.apply_selection(false);
                OverlayAction::None
            }
            KeyCode::PageUp | KeyCode::Up => {
                if self.focus_tree {
                    self.file_idx = self.file_idx.saturating_sub(1);
                    self.line_idx = 0;
                    self.selected.clear();
                } else {
                    self.line_idx = self.line_idx.saturating_sub(1);
                    self.scroll = self.scroll.saturating_sub(1);
                }
                OverlayAction::None
            }
            KeyCode::PageDown | KeyCode::Down => {
                if self.focus_tree {
                    if self.file_idx + 1 < self.files.len() {
                        self.file_idx += 1;
                    }
                    self.line_idx = 0;
                    self.selected.clear();
                } else {
                    let max = self.current_lines().len().saturating_sub(1);
                    self.line_idx = (self.line_idx + 1).min(max);
                    self.scroll = self.scroll.saturating_add(1);
                }
                OverlayAction::None
            }
            KeyCode::Enter => {
                self.focus_tree = false;
                OverlayAction::None
            }
            _ => OverlayAction::None,
        }
    }
}

fn last_turn_files(root: &Path) -> Vec<FileDiff> {
    let cp_dir = haratsan_core::store::project_path(root, "checkpoints");
    let cps = haratsan_agent::Checkpoints::new(root, Some(cp_dir));
    cps.last_turn_files()
        .into_iter()
        .map(|(path, old, new)| haratsan_core::diff::file_diff(&path, &old, &new))
        .filter(|f| f.old != f.new)
        .collect()
}

fn merge_base(root: &Path) -> Option<String> {
    for candidate in ["origin/main", "origin/master", "main", "master"] {
        let out = Command::new("git")
            .args(["merge-base", "HEAD", candidate])
            .current_dir(root)
            .output()
            .ok()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}
