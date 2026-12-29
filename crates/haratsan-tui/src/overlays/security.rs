use super::OverlayAction;
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::{self, Msg};
use haratsan_lang::discover::discover;
use haratsan_security::model::{Finding, SecurityReport, Severity};
use haratsan_security::{draft_patch, exit_code, explain, scan_with_config};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    List,
    Explain,
    Diff,
    Review,
}

#[derive(Debug)]
pub struct SecurityOverlay {
    root: PathBuf,
    report: Option<SecurityReport>,
    selected: usize,
    view: View,
    text: String,
    scroll: u16,
    title: String,
    fail_on: Severity,
    deep: bool,
    last_diff: String,
    last_finding_id: String,
}

impl SecurityOverlay {
    pub fn scan(root: &Path, deep: bool) -> Self {
        let fail_on = Severity::High;
        let (report, text) = match (discover(root), haratsan_core::config::Config::load()) {
            (Ok(profile), Ok(mut cfg)) => {
                if deep {
                    cfg.security.deep = true;
                }
                match scan_with_config(&profile, &cfg.security, Some(cfg.security.deep)) {
                    Ok(report) => {
                        let text = Self::list_text(&report, fail_on);
                        (Some(report), text)
                    }
                    Err(e) => (
                        None,
                        i18n::tr(Msg::SecScanFailed, &[("err", &format!("{e:#}"))]),
                    ),
                }
            }
            (Err(e), _) | (_, Err(e)) => (
                None,
                i18n::tr(Msg::SecScanFailed, &[("err", &format!("{e:#}"))]),
            ),
        };
        Self {
            root: root.to_path_buf(),
            report,
            selected: 0,
            view: View::List,
            text,
            scroll: 0,
            title: i18n::t(Msg::SecurityOverlayTitle).into(),
            fail_on,
            deep,
            last_diff: String::new(),
            last_finding_id: String::new(),
        }
    }

    fn list_text(report: &SecurityReport, fail_on: Severity) -> String {
        let n = report.above(fail_on).count();
        let mut out = String::new();
        out.push_str(&i18n::tr(
            Msg::SecurityFailOnLine,
            &[("level", fail_on.as_str()), ("n", &n.to_string())],
        ));
        out.push('\n');
        let gate = if exit_code(report, fail_on) != 0 {
            i18n::tr(Msg::SecurityWouldFailCi, &[("level", fail_on.as_str())])
        } else {
            i18n::tr(Msg::SecurityWouldPassCi, &[("level", fail_on.as_str())])
        };
        out.push_str(&gate);
        out.push_str("\n\n");
        if report.findings.is_empty() {
            out.push_str(i18n::t(Msg::SecurityNoFindings));
            out.push('\n');
            return out;
        }
        for (i, f) in report.findings.iter().enumerate() {
            out.push_str(&format!(
                "{:>2}. [{:<8}] {}  {}:{}  {}\n",
                i + 1,
                f.severity.as_str(),
                f.id,
                f.path.display(),
                f.start_line,
                f.title
            ));
        }
        out
    }

    fn selected_finding(&self) -> Option<&Finding> {
        self.report.as_ref()?.findings.get(self.selected)
    }

    fn show_explain(&mut self) {
        let Some(report) = &self.report else {
            return;
        };
        let Some(f) = report.findings.get(self.selected) else {
            return;
        };
        let id = f.id.clone();
        match explain(report, &id) {
            Ok(t) => {
                self.text = t;
                self.view = View::Explain;
                self.scroll = 0;
                self.last_finding_id = id;
            }
            Err(e) => {
                self.text = format!("{e:#}");
            }
        }
    }

    fn draft_selected(&mut self, apply: bool) -> OverlayAction {
        let finding = match self.selected_finding().cloned() {
            Some(f) => f,
            None => return OverlayAction::None,
        };
        let profile = match discover(&self.root) {
            Ok(p) => p,
            Err(e) => {
                self.text = i18n::tr(Msg::SecurityPatchDraftFailed, &[("err", &format!("{e:#}"))]);
                return OverlayAction::None;
            }
        };
        match draft_patch(&profile, &finding, None, apply) {
            Ok(draft) => {
                self.last_diff = draft.diff.clone();
                self.last_finding_id = draft.finding_id.clone();
                if draft.applied {
                    self.rescan();
                    return OverlayAction::SecurityStatus(i18n::tr(
                        Msg::SecurityPatchApplied,
                        &[("id", &draft.finding_id)],
                    ));
                }
                let mut body = String::new();
                body.push_str(i18n::t(Msg::SecurityPatchDryRunHint));
                body.push_str(&format!("\nnote: {}\n\n", draft.note));
                body.push_str(&draft.diff);
                self.text = body;
                self.view = View::Diff;
                self.scroll = 0;
                OverlayAction::None
            }
            Err(e) => {
                self.text = i18n::tr(Msg::SecurityPatchDraftFailed, &[("err", &format!("{e:#}"))]);
                self.view = View::Explain;
                OverlayAction::None
            }
        }
    }

    fn rescan(&mut self) {
        *self = Self::scan(&self.root, self.deep);
    }

    fn show_review(&mut self) {
        if self.last_diff.trim().is_empty() {
            let _ = self.draft_selected(false);
        }
        let mut body = String::from("review\n");
        if let Some(f) = self.selected_finding() {
            body.push_str(&format!(
                "{} {}:{} {}\n",
                f.id,
                f.path.display(),
                f.start_line,
                f.title
            ));
            body.push_str(&f.detail);
            body.push('\n');
        }
        body.push('\n');
        body.push_str(&self.last_diff);
        if let Some(report) = &self.report {
            body.push_str("\nremaining findings:\n");
            for f in report.findings.iter().take(8) {
                body.push_str(&format!(
                    "  [{}] {}:{} {}\n",
                    f.severity.as_str(),
                    f.path.display(),
                    f.start_line,
                    f.title
                ));
            }
        }
        self.text = body;
        self.view = View::Review;
        self.scroll = 0;
    }

    fn export_sarif(&mut self) {
        let Some(report) = &self.report else {
            return;
        };
        let path = haratsan_core::store::project_path(&self.root, "security.sarif");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::write(&path, haratsan_security::render_sarif(report)) {
            Ok(()) => {
                self.text = format!(
                    "wrote {}\n\n{}",
                    path.display(),
                    Self::list_text(report, self.fail_on)
                );
            }
            Err(e) => self.text = format!("{e:#}"),
        }
        self.view = View::List;
    }

    fn cycle_fail_on(&mut self) {
        self.fail_on = match self.fail_on {
            Severity::Critical => Severity::High,
            Severity::High => Severity::Medium,
            Severity::Medium => Severity::Low,
            Severity::Low => Severity::Info,
            Severity::Info => Severity::Critical,
        };
        if let Some(report) = &self.report {
            self.text = Self::list_text(report, self.fail_on);
            self.view = View::List;
            self.scroll = 0;
        }
    }

    fn footer(&self) -> &'static str {
        match self.view {
            View::List => i18n::t(Msg::SecurityOverlayFooterList),
            View::Explain => i18n::t(Msg::SecurityOverlayFooterExplain),
            View::Diff | View::Review => i18n::t(Msg::SecurityOverlayFooterDiff),
        }
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let mut lines: Vec<Line> = Vec::new();
        if self.view == View::List {
            for (i, l) in self.text.lines().enumerate() {
                let is_item = l.chars().next().is_some_and(|c| c.is_ascii_digit())
                    || l.trim_start()
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_digit());
                let finding_idx = if is_item {
                    l.trim_start()
                        .split_once('.')
                        .and_then(|(n, _)| n.trim().parse::<usize>().ok())
                        .map(|n| n.saturating_sub(1))
                } else {
                    None
                };
                let selected = finding_idx == Some(self.selected);
                let style = if selected {
                    theme.accent_style()
                } else if l.contains("critical") || l.contains("FAIL") {
                    theme.error_style()
                } else if l.contains("high") || l.contains("PASS") {
                    theme.warning_style()
                } else if i < 3 {
                    theme.info_style()
                } else {
                    theme.base()
                };
                let prefix = if selected { "› " } else { "  " };
                lines.push(Line::from(Span::styled(format!("{prefix}{l}"), style)));
            }
        } else {
            for l in self.text.lines() {
                let style = if l.starts_with('+') && !l.starts_with("+++") {
                    theme.diff_added()
                } else if l.starts_with('-') && !l.starts_with("---") {
                    theme.diff_removed()
                } else if l.starts_with('#') {
                    theme.info_style()
                } else {
                    theme.base()
                };
                lines.push(Line::from(Span::styled(l.to_string(), style)));
            }
        }
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(self.footer(), theme.muted())));

        let deep = if self.deep { " deep" } else { "" };
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((self.scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(" {}{deep} Esc ", self.title.trim()))
                        .border_style(theme.border_block(true))
                        .style(theme.base()),
                ),
            area,
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                if self.view != View::List {
                    if let Some(report) = &self.report {
                        self.text = Self::list_text(report, self.fail_on);
                    }
                    self.view = View::List;
                    self.scroll = 0;
                    OverlayAction::None
                } else {
                    OverlayAction::Close
                }
            }
            KeyCode::Enter if self.view == View::List => {
                self.show_explain();
                OverlayAction::None
            }
            KeyCode::Char('p') => self.draft_selected(false),
            KeyCode::Char('v') => {
                self.show_review();
                OverlayAction::None
            }
            KeyCode::Char('s') => {
                self.export_sarif();
                OverlayAction::None
            }
            KeyCode::Char('a') => {
                if self.view == View::Diff || !self.last_finding_id.is_empty() {
                    self.draft_selected(true)
                } else {
                    OverlayAction::None
                }
            }
            KeyCode::Char('f') if self.view == View::List => {
                self.cycle_fail_on();
                OverlayAction::None
            }
            KeyCode::Up if self.view == View::List => {
                self.selected = self.selected.saturating_sub(1);
                OverlayAction::None
            }
            KeyCode::Down if self.view == View::List => {
                let max = self
                    .report
                    .as_ref()
                    .map(|r| r.findings.len().saturating_sub(1))
                    .unwrap_or(0);
                if self.selected < max {
                    self.selected += 1;
                }
                OverlayAction::None
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_sub(5);
                OverlayAction::None
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_add(5);
                OverlayAction::None
            }
            KeyCode::Up => {
                self.scroll = self.scroll.saturating_sub(5);
                OverlayAction::None
            }
            KeyCode::Down => {
                self.scroll = self.scroll.saturating_add(5);
                OverlayAction::None
            }
            _ => OverlayAction::None,
        }
    }
}
