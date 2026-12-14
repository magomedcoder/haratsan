use crate::recents::Recents;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use haratsan_core::i18n::{self, Msg};
use haratsan_lang::adapter;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, Paragraph};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub enum PickerAction {
    None,
    Cancel,
    Selected(PathBuf),
}

#[derive(Debug, Clone)]
enum Row {
    Recent(PathBuf),
    Parent,
    Dir(PathBuf, bool),
    Worktree(PathBuf),
}

pub struct PickerScreen {
    cwd: PathBuf,
    filter: String,
    selected: usize,
    rows: Vec<Row>,
    recents: Recents,
    status: String,
    show_recents: bool,
    worktree_mode: bool,
}

impl PickerScreen {
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn new(start: Option<PathBuf>) -> Self {
        let cwd = start
            .and_then(|p| {
                if p.is_file() {
                    p.parent().map(|x| x.to_path_buf())
                } else {
                    Some(p)
                }
            })
            .filter(|p| p.is_dir())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(home_dir);
        let cwd = cwd.canonicalize().unwrap_or(cwd);
        let mut s = Self {
            cwd,
            filter: String::new(),
            selected: 0,
            rows: Vec::new(),
            recents: Recents::load(),
            status: String::new(),
            show_recents: true,
            worktree_mode: false,
        };
        s.refresh_rows();
        s
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> PickerAction {
        match key.code {
            KeyCode::Esc => {
                if self.worktree_mode {
                    self.worktree_mode = false;
                    self.refresh_rows();
                    return PickerAction::None;
                }
                return PickerAction::Cancel;
            }
            KeyCode::Right => {
                self.enter_worktree_mode();
            }
            KeyCode::Char('+')
                if self.worktree_mode && !key.modifiers.contains(KeyModifiers::CONTROL) =>
            {
                self.create_worktree();
            }
            KeyCode::Char('n')
                if self.worktree_mode && key.modifiers.contains(KeyModifiers::CONTROL) =>
            {
                self.create_worktree();
            }
            KeyCode::Delete | KeyCode::Backspace
                if self.worktree_mode
                    && key.modifiers.contains(KeyModifiers::CONTROL)
                    && self.filter.is_empty() =>
            {
                self.remove_selected_worktree();
            }
            KeyCode::Delete if self.worktree_mode && self.filter.is_empty() => {
                self.remove_selected_worktree();
            }
            KeyCode::Left => {
                if self.worktree_mode {
                    self.worktree_mode = false;
                    self.refresh_rows();
                } else {
                    self.go_up();
                }
            }
            KeyCode::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
            }
            KeyCode::Down => {
                if self.selected + 1 < self.rows.len() {
                    self.selected += 1;
                }
            }
            KeyCode::Home => self.selected = 0,
            KeyCode::End => {
                if !self.rows.is_empty() {
                    self.selected = self.rows.len() - 1;
                }
            }
            KeyCode::PageUp => {
                self.selected = self.selected.saturating_sub(10);
            }
            KeyCode::PageDown => {
                if !self.rows.is_empty() {
                    self.selected = (self.selected + 10).min(self.rows.len() - 1);
                }
            }
            KeyCode::Backspace => {
                if !self.filter.is_empty() {
                    self.filter.pop();
                    self.refresh_rows();
                } else if self.worktree_mode {
                    self.worktree_mode = false;
                    self.refresh_rows();
                } else {
                    self.go_up();
                }
            }
            KeyCode::Enter => {
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    || key.modifiers.contains(KeyModifiers::ALT)
                {
                    return self.confirm_highlighted_or_cwd();
                }
                return self.activate_selected();
            }
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return self.confirm_highlighted_or_cwd();
            }
            KeyCode::Char(c)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                    && !key.modifiers.contains(KeyModifiers::SUPER) =>
            {
                self.filter.push(c);
                self.refresh_rows();
            }
            _ => {}
        }
        PickerAction::None
    }

    fn enter_worktree_mode(&mut self) {
        if git_common_dir(&self.cwd).is_none() {
            self.status = i18n::t(Msg::EmptyWorktrees).into();
            return;
        }
        self.worktree_mode = true;
        self.filter.clear();
        self.show_recents = false;
        self.refresh_rows();
    }

    fn create_worktree(&mut self) {
        let name = self.filter.trim().to_string();
        if name.is_empty() {
            self.status = i18n::t(Msg::PickerWorktreeNeedName).into();
            return;
        }
        let Some(root) = git_common_dir(&self.cwd) else {
            self.status = i18n::t(Msg::EmptyWorktrees).into();
            return;
        };
        let safe = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '/' || c == '.' {
                    c
                } else {
                    '-'
                }
            })
            .collect::<String>();
        let dest = root.parent().unwrap_or(&root).join(format!(
            "{}-{}",
            root.file_name().and_then(|s| s.to_str()).unwrap_or("wt"),
            safe.replace('/', "-")
        ));
        let output = Command::new("git")
            .args([
                "-C",
                &root.to_string_lossy(),
                "worktree",
                "add",
                "-b",
                &safe,
                &dest.to_string_lossy(),
            ])
            .output();
        match output {
            Ok(out) if out.status.success() => {
                self.filter.clear();
                self.status = i18n::tr(
                    Msg::PickerWorktreeCreated,
                    &[("path", &dest.display().to_string())],
                );
                self.refresh_rows();
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                self.status = i18n::tr(Msg::PickerWorktreeCreateFailed, &[("err", err.trim())]);
            }
            Err(err) => {
                self.status = i18n::tr(
                    Msg::PickerWorktreeCreateFailed,
                    &[("err", &err.to_string())],
                );
            }
        }
    }

    fn remove_selected_worktree(&mut self) {
        let Some(Row::Worktree(path)) = self.rows.get(self.selected).cloned() else {
            return;
        };
        let Some(root) = git_common_dir(&self.cwd) else {
            self.status = i18n::t(Msg::EmptyWorktrees).into();
            return;
        };
        if path.canonicalize().ok().as_ref() == root.canonicalize().ok().as_ref() {
            self.status = i18n::tr(
                Msg::PickerWorktreeRemoveFailed,
                &[("err", "cannot remove main worktree")],
            );
            return;
        }
        let output = Command::new("git")
            .args([
                "-C",
                &root.to_string_lossy(),
                "worktree",
                "remove",
                "--force",
                &path.to_string_lossy(),
            ])
            .output();
        match output {
            Ok(out) if out.status.success() => {
                self.status = i18n::tr(
                    Msg::PickerWorktreeRemoved,
                    &[("path", &path.display().to_string())],
                );
                self.refresh_rows();
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                self.status = i18n::tr(Msg::PickerWorktreeRemoveFailed, &[("err", err.trim())]);
            }
            Err(err) => {
                self.status = i18n::tr(
                    Msg::PickerWorktreeRemoveFailed,
                    &[("err", &err.to_string())],
                );
            }
        }
    }

    fn activate_selected(&mut self) -> PickerAction {
        let Some(row) = self.rows.get(self.selected).cloned() else {
            return self.select_path(self.cwd.clone());
        };
        match row {
            Row::Recent(path) | Row::Worktree(path) => self.select_path(path),
            Row::Parent => {
                self.go_up();
                PickerAction::None
            }
            Row::Dir(path, _) => {
                self.enter_dir(path);
                PickerAction::None
            }
        }
    }

    fn confirm_highlighted_or_cwd(&mut self) -> PickerAction {
        match self.rows.get(self.selected).cloned() {
            Some(Row::Recent(path)) | Some(Row::Dir(path, _)) | Some(Row::Worktree(path)) => {
                self.select_path(path)
            }
            _ => self.select_path(self.cwd.clone()),
        }
    }

    fn select_path(&mut self, path: PathBuf) -> PickerAction {
        let root = adapter::find_project_root(&path).unwrap_or_else(|_| path.clone());
        match haratsan_lang::discover::discover(&root) {
            Ok(profile) => {
                let word = if profile.supported {
                    i18n::t(Msg::SupportedWord)
                } else {
                    i18n::t(Msg::UnsupportedWord)
                };
                self.status = i18n::tr(
                    Msg::PickerOkStatus,
                    &[("path", profile.language.as_str()), ("word", word)],
                );
            }
            Err(err) => {
                self.status = i18n::tr(Msg::PickerWarnStatus, &[("err", &format!("{err:#}"))]);
            }
        }
        self.recents.push(&root);
        let _ = self.recents.save();
        PickerAction::Selected(root)
    }

    fn go_up(&mut self) {
        if let Some(parent) = self.cwd.parent() {
            self.cwd = parent.to_path_buf();
            self.filter.clear();
            self.show_recents = false;
            self.worktree_mode = false;
            self.refresh_rows();
        }
    }

    fn enter_dir(&mut self, path: PathBuf) {
        self.cwd = path;
        self.filter.clear();
        self.show_recents = false;
        self.worktree_mode = false;
        self.refresh_rows();
    }

    fn refresh_rows(&mut self) {
        let filter = self.filter.to_lowercase();
        let mut rows = Vec::new();

        if self.worktree_mode {
            let mut trees = list_worktrees(&self.cwd);
            if !filter.is_empty() {
                trees.retain(|p| p.to_string_lossy().to_lowercase().contains(&filter));
            }
            for p in trees {
                rows.push(Row::Worktree(p));
            }
            self.rows = rows;
            if self.selected >= self.rows.len() {
                self.selected = self.rows.len().saturating_sub(1);
            }
            self.status = i18n::t(Msg::PickerStatusWorktrees).into();
            return;
        }

        if self.show_recents && filter.is_empty() {
            for p in &self.recents.paths {
                rows.push(Row::Recent(p.clone()));
            }
        }

        if self.cwd.parent().is_some() {
            rows.push(Row::Parent);
        }

        let mut dirs = list_dirs(&self.cwd);
        if !filter.is_empty() {
            dirs.retain(|d| {
                d.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_lowercase().contains(&filter))
                    .unwrap_or(false)
            });
        }
        dirs.sort_by(|a, b| {
            let an = a.file_name().unwrap_or_default();
            let bn = b.file_name().unwrap_or_default();
            an.cmp(bn)
        });
        for d in dirs {
            let is_project = adapter::has_manifest(&d);
            rows.push(Row::Dir(d, is_project));
        }

        self.rows = rows;
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        self.status = if self.show_recents && filter.is_empty() && !self.recents.paths.is_empty() {
            i18n::t(Msg::PickerStatusRecents).into()
        } else if adapter::has_manifest(&self.cwd) {
            i18n::t(Msg::PickerStatusProject).into()
        } else {
            i18n::t(Msg::PickerStatusNav).into()
        };
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Min(3),
                Constraint::Length(1),
            ])
            .split(area);

        let filter_line = if self.filter.is_empty() {
            String::new()
        } else {
            format!("  {}: {}", i18n::t(Msg::PickerFilter), self.filter)
        };
        let title = if self.worktree_mode {
            i18n::t(Msg::TitleWorktrees)
        } else {
            i18n::t(Msg::TitleOpenProject)
        };
        let header = Paragraph::new(Line::from(vec![
            Span::styled(
                title.trim().to_string(),
                theme.accent_style().add_modifier(Modifier::BOLD),
            ),
            Span::styled(filter_line, theme.accent_style()),
        ]))
        .style(theme.base());
        frame.render_widget(header, chunks[0]);

        if self.rows.is_empty() && self.worktree_mode {
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(
                    i18n::t(Msg::EmptyWorktrees),
                    theme.muted(),
                )))
                .style(theme.base()),
                chunks[1],
            );
        } else {
            let items: Vec<ListItem> = self
                .rows
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    let selected = i == self.selected;
                    let mark = if selected { "›" } else { " " };
                    let (label, base_style) = match row {
                        Row::Recent(p) => (
                            format!("{mark}  * {}", short_path(p)),
                            theme.muted().add_modifier(Modifier::ITALIC),
                        ),
                        Row::Parent => (format!("{mark}  ../"), theme.base()),
                        Row::Worktree(p) => (
                            format!(
                                "{mark}  {}  {}",
                                short_path(p),
                                i18n::t(Msg::PickerWorktreeTag)
                            ),
                            theme.base(),
                        ),
                        Row::Dir(p, is_project) => {
                            let name = p
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("?")
                                .to_string();
                            if *is_project {
                                (
                                    format!("{mark}  {name}/  {}", i18n::t(Msg::PickerProjectTag)),
                                    theme.accent_style(),
                                )
                            } else {
                                (format!("{mark}  {name}/"), theme.base())
                            }
                        }
                    };
                    let style = if selected {
                        theme.selected_accent()
                    } else {
                        base_style
                    };
                    ListItem::new(label).style(style)
                })
                .collect();
            frame.render_widget(List::new(items).style(theme.base()), chunks[1]);
        }

        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(self.status.clone(), theme.muted())))
                .style(theme.base()),
            chunks[2],
        );
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

fn list_dirs(cwd: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(cwd) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            !name.starts_with('.')
                && name != "node_modules"
                && name != "target"
                && name != "dist"
                && name != "__pycache__"
        })
        .collect()
}

fn git_common_dir(cwd: &Path) -> Option<PathBuf> {
    let output = Command::new("git")
        .args(["-C", &cwd.to_string_lossy(), "rev-parse", "--show-toplevel"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let path = PathBuf::from(text.trim());
    if path.is_dir() { Some(path) } else { None }
}

fn list_worktrees(cwd: &Path) -> Vec<PathBuf> {
    let root = git_common_dir(cwd).unwrap_or_else(|| cwd.to_path_buf());
    let output = Command::new("git")
        .args([
            "-C",
            &root.to_string_lossy(),
            "worktree",
            "list",
            "--porcelain",
        ])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("worktree ") {
            let p = PathBuf::from(path);
            if p.is_dir() {
                out.push(p);
            }
        }
    }
    out
}

fn short_path(path: &Path) -> String {
    let home = home_dir();
    if let Ok(rest) = path.strip_prefix(&home) {
        format!("~/{}", rest.display())
    } else {
        path.display().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_dirs_skips_hidden() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("visible")).unwrap();
        std::fs::create_dir(dir.path().join(".hidden")).unwrap();
        std::fs::create_dir(dir.path().join("node_modules")).unwrap();
        let dirs = list_dirs(dir.path());
        assert_eq!(dirs.len(), 1);
        assert!(dirs[0].ends_with("visible"));
    }

    #[test]
    fn list_worktrees_empty_outside_git() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_worktrees(dir.path()).is_empty());
    }
}
