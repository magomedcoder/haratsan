use super::TuiOptions;
use super::event::Event;
use super::recents::Recents;
use super::screens::Screen;
use super::screens::language::{LanguageAction, LanguageScreen};
use super::screens::picker::{PickerAction, PickerScreen};
use super::screens::session::{SessionAction, SessionScreen};
use super::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use haratsan_agent::AskpassRequest;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::AgentMode;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct WorkspaceTab {
    pub path: PathBuf,
    pub session_id: String,
    pub title: String,
    pub pending: bool,
}

pub struct App {
    pub screen: Screen,
    pub should_quit: bool,
    pub dry_run: bool,
    pub session_id: Option<String>,
    pub mode: AgentMode,
    pub project: Option<PathBuf>,
    pub theme: Theme,
    pub tabs: Vec<WorkspaceTab>,
    pub tab_idx: usize,
    parked: Vec<Option<Box<SessionScreen>>>,
    ctrl_c_armed: Option<Instant>,
    external_editor: Option<String>,
    bell: bool,
    last_title: String,
    askpass_rx: Option<Receiver<AskpassRequest>>,
    server: Option<haratsan_server::Client>,
}

impl App {
    pub fn new(opts: TuiOptions, askpass_rx: Option<Receiver<AskpassRequest>>) -> Self {
        let mode = opts.mode.unwrap_or_else(|| {
            haratsan_core::config::Config::load()
                .map(|c| c.agent.mode)
                .unwrap_or_default()
        });
        let mut app = Self {
            screen: Screen::Picker(PickerScreen::new(None)),
            should_quit: false,
            dry_run: opts.dry_run,
            session_id: opts.session_id.clone(),
            mode,
            project: None,
            theme: Theme::default(),
            tabs: Vec::new(),
            tab_idx: 0,
            parked: Vec::new(),
            ctrl_c_armed: None,
            external_editor: None,
            bell: false,
            last_title: "haratsan".into(),
            askpass_rx,
            server: opts.server.clone(),
        };
        if haratsan_core::config::locale_needs_pick() {
            app.screen = Screen::Language(LanguageScreen::new(opts.path.clone()));
        } else if let Some(path) = opts.path {
            app.set_project(path);
        } else {
            app.screen = Screen::Picker(PickerScreen::new(None));
        }
        app.session_id = None;
        app
    }

    fn finish_language_pick(
        &mut self,
        locale: haratsan_core::i18n::Locale,
        pending: Option<PathBuf>,
    ) {
        haratsan_core::i18n::set_locale(locale);
        let _ = haratsan_core::config::persist_locale(locale.as_str());
        if let Some(path) = pending {
            self.set_project(path);
        } else {
            self.screen = Screen::Picker(PickerScreen::new(None));
        }
    }

    fn park_active_session(&mut self) {
        if let Screen::Session(session) = std::mem::replace(
            &mut self.screen,
            Screen::Picker(PickerScreen::new(self.project.clone())),
        ) {
            if self.tab_idx < self.parked.len() {
                self.parked[self.tab_idx] = Some(session);
            }
        }
    }

    fn activate_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        if matches!(self.screen, Screen::Session(_)) && idx == self.tab_idx {
            return;
        }
        self.park_active_session();
        self.tab_idx = idx;
        let path = self.tabs[idx].path.clone();
        let session_id = self.tabs[idx].session_id.clone();
        let screen = if let Some(parked) = self.parked.get_mut(idx).and_then(|s| s.take()) {
            parked
        } else {
            let sid = if session_id.is_empty() {
                None
            } else {
                Some(session_id)
            };
            Box::new(SessionScreen::open(
                path.clone(),
                self.dry_run,
                sid,
                self.mode,
                self.server.clone(),
            ))
        };
        self.sync_tab_meta(idx, &screen);
        self.project = Some(screen.root().to_path_buf());
        let _ = haratsan_agent::session_store::set_active(screen.root(), screen.session_id());
        self.screen = Screen::Session(screen);
    }

    fn sync_tab_meta(&mut self, idx: usize, screen: &SessionScreen) {
        if let Some(tab) = self.tabs.get_mut(idx) {
            tab.path = screen.root().to_path_buf();
            tab.session_id = screen.session_id().to_string();
            tab.title = screen.tab_title();
            tab.pending = screen.is_busy() || screen.pending_count() > 0;
        }
    }

    fn set_project(&mut self, path: PathBuf) {
        let mut recents = Recents::load();
        recents.push(&path);
        let _ = recents.save();
        let session = SessionScreen::open(
            path,
            self.dry_run,
            self.session_id.clone(),
            self.mode,
            self.server.clone(),
        );
        self.project = Some(session.root().to_path_buf());
        let session_id = session.session_id().to_string();
        let title = session.tab_title();
        let root = session.root().to_path_buf();

        if let Some(existing) = self
            .tabs
            .iter()
            .position(|t| t.path == root && t.session_id == session_id)
        {
            self.park_active_session();
            self.tab_idx = existing;
            if let Some(parked) = self.parked.get_mut(existing).and_then(|s| s.take()) {
                self.sync_tab_meta(existing, &parked);
                self.screen = Screen::Session(parked);
                return;
            }
            self.sync_tab_meta(existing, &session);
            self.screen = Screen::Session(Box::new(session));
            return;
        }

        self.park_active_session();
        self.tabs.push(WorkspaceTab {
            path: root,
            session_id,
            title,
            pending: false,
        });
        self.parked.push(None);
        self.tab_idx = self.tabs.len() - 1;
        self.screen = Screen::Session(Box::new(session));
    }

    fn open_new_session_tab(&mut self) {
        let Some(path) = self.project.clone().or_else(|| {
            if let Screen::Session(s) = &self.screen {
                Some(s.root().to_path_buf())
            } else {
                None
            }
        }) else {
            self.screen = Screen::Picker(PickerScreen::new(None));
            return;
        };
        match haratsan_agent::session_store::create(&path) {
            Ok((meta, _)) => {
                self.session_id = Some(meta.id);
                self.set_project(path);
                self.session_id = None;
            }
            Err(e) => {
                if let Screen::Session(s) = &mut self.screen {
                    s.push_status(i18n::tr(
                        Msg::SessionSwitchFailed,
                        &[("err", &format!("{e:#}"))],
                    ));
                }
            }
        }
    }

    pub fn window_title(&mut self) -> Option<String> {
        let title = match &self.screen {
            Screen::Session(s) if s.is_busy() => {
                i18n::tr(Msg::WinTitleBusy, &[("model", s.model_name())])
            }
            Screen::Session(_) => i18n::t(Msg::WinTitleIdle).into(),
            Screen::Picker(_) => i18n::t(Msg::WinTitlePicker).into(),
            Screen::Language(_) => "haratsan · language / язык".into(),
        };
        if title != self.last_title {
            self.last_title = title.clone();
            Some(title)
        } else {
            None
        }
    }

    pub fn take_external_editor(&mut self) -> Option<String> {
        self.external_editor.take()
    }

    pub fn apply_external_editor(&mut self, text: String) {
        if let Screen::Session(s) = &mut self.screen {
            s.apply_external_editor(text);
        }
    }

    pub fn status_notice(&mut self, msg: String) {
        if let Screen::Session(s) = &mut self.screen {
            s.push_status(msg);
        }
    }

    pub fn consume_bell(&mut self) -> bool {
        let b = self.bell;
        self.bell = false;
        b
    }

    pub fn cancel_active_job(&mut self) {
        if let Screen::Session(session) = &mut self.screen {
            session.cancel_job();
        }
        for session in self.parked.iter_mut().flatten() {
            session.cancel_job();
        }
    }

    fn tick_sessions(&mut self) {
        if let Some(rx) = &self.askpass_rx {
            if let Screen::Session(session) = &mut self.screen {
                session.poll_askpass(rx);
            }
            for session in self.parked.iter_mut().flatten() {
                session.poll_askpass(rx);
            }
        }

        let mut mic_action = SessionAction::None;
        let mut mic_editor = None;
        if let Screen::Session(session) = &mut self.screen {
            mic_action = session.tick();
            if let Some(i) = self.tabs.get_mut(self.tab_idx) {
                i.pending = session.is_busy() || session.pending_count() > 0;
                i.title = session.tab_title();
                i.session_id = session.session_id().to_string();
            }
            if session.consume_bell() {
                self.bell = true;
            }
            if session.wants_external_editor() {
                self.external_editor = Some(session.composer_text());
            }
            if matches!(mic_action, SessionAction::ExternalEditor) {
                mic_editor = Some(session.composer_text());
            }
        }
        if let Some(text) = mic_editor {
            self.external_editor = Some(text);
        }
        match mic_action {
            SessionAction::None | SessionAction::ExternalEditor => {}
            SessionAction::Quit => {
                self.cancel_active_job();
                self.should_quit = true;
            }
            SessionAction::OpenPicker => {
                self.park_active_session();
                self.screen = Screen::Picker(PickerScreen::new(self.project.clone()));
            }
            SessionAction::OpenPath(p) => self.set_project(p),
            SessionAction::NewSessionTab => self.open_new_session_tab(),
        }

        for (i, parked) in self.parked.iter_mut().enumerate() {
            if let Some(session) = parked {
                session.tick();
                if let Some(tab) = self.tabs.get_mut(i) {
                    tab.pending = session.is_busy() || session.pending_count() > 0;
                    tab.title = session.tab_title();
                }
                if session.consume_bell() {
                    self.bell = true;
                }
            }
        }
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Paste(s) => {
                if let Screen::Session(session) = &mut self.screen {
                    session.handle_paste(&s);
                } else if let Screen::Picker(picker) = &mut self.screen {
                    for c in s.chars() {
                        if !c.is_control() {
                            let _ = picker
                                .handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
                        }
                    }
                }
            }
            Event::Resize => {}
            Event::Tick => self.tick_sessions(),
        }
    }

    fn handle_workspace_keys(&mut self, key: KeyEvent) -> bool {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        if ctrl && matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            if self.tabs.is_empty() {
                return true;
            }
            let next = if key.code == KeyCode::BackTab || shift {
                if self.tab_idx == 0 {
                    self.tabs.len() - 1
                } else {
                    self.tab_idx - 1
                }
            } else {
                (self.tab_idx + 1) % self.tabs.len()
            };
            self.activate_tab(next);
            return true;
        }

        if ctrl && key.code == KeyCode::Char('t') {
            self.open_new_session_tab();
            return true;
        }

        if (ctrl && key.code == KeyCode::PageUp) || (alt && key.code == KeyCode::Char(',')) {
            if self.tab_idx > 0 {
                self.activate_tab(self.tab_idx - 1);
            }
            return true;
        }
        if (ctrl && key.code == KeyCode::PageDown) || (alt && key.code == KeyCode::Char('.')) {
            if self.tab_idx + 1 < self.tabs.len() {
                self.activate_tab(self.tab_idx + 1);
            }
            return true;
        }
        if alt && key.code == KeyCode::Insert {
            self.park_active_session();
            self.screen = Screen::Picker(PickerScreen::new(self.project.clone()));
            return true;
        }
        if alt && key.code == KeyCode::Delete {
            if !self.tabs.is_empty() {
                if let Screen::Session(session) = &mut self.screen {
                    session.cancel_job();
                }
                self.tabs.remove(self.tab_idx);
                if self.tab_idx < self.parked.len() {
                    self.parked.remove(self.tab_idx);
                }
                if self.tabs.is_empty() {
                    self.project = None;
                    self.screen = Screen::Picker(PickerScreen::new(None));
                    self.tab_idx = 0;
                } else {
                    self.tab_idx = self.tab_idx.min(self.tabs.len() - 1);
                    let idx = self.tab_idx;
                    self.tab_idx = usize::MAX;
                    self.activate_tab(idx);
                }
            }
            return true;
        }
        false
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::SHIFT)
            && key.code == KeyCode::Char('c')
        {
            let now = Instant::now();
            if let Some(t) = self.ctrl_c_armed {
                if now.duration_since(t) < Duration::from_millis(800) {
                    self.cancel_active_job();
                    self.should_quit = true;
                    return;
                }
            }
            self.ctrl_c_armed = Some(now);
            if let Screen::Session(session) = &mut self.screen {
                match session.handle_key(key) {
                    SessionAction::Quit => {
                        self.cancel_active_job();
                        self.should_quit = true;
                    }
                    SessionAction::OpenPicker => {
                        self.park_active_session();
                        self.screen = Screen::Picker(PickerScreen::new(self.project.clone()));
                    }
                    SessionAction::None => {}
                    SessionAction::ExternalEditor => {
                        self.external_editor = Some(session.composer_text());
                    }
                    SessionAction::OpenPath(p) => self.set_project(p),
                    SessionAction::NewSessionTab => self.open_new_session_tab(),
                }
            } else {
                self.should_quit = true;
            }
            return;
        }

        if !matches!(self.screen, Screen::Language(_)) && self.handle_workspace_keys(key) {
            return;
        }

        match &mut self.screen {
            Screen::Language(lang) => {
                let pending = lang.pending_path.clone();
                match lang.handle_key(key) {
                    LanguageAction::None => {}
                    LanguageAction::Quit => self.should_quit = true,
                    LanguageAction::Chosen(locale) => self.finish_language_pick(locale, pending),
                }
            }
            Screen::Picker(picker) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('o') {
                    return;
                }
                match picker.handle_key(key) {
                    PickerAction::None => {}
                    PickerAction::Cancel => {
                        if !self.tabs.is_empty() {
                            let idx = self.tab_idx.min(self.tabs.len() - 1);
                            self.tab_idx = usize::MAX;
                            self.activate_tab(idx);
                        } else {
                            self.should_quit = true;
                        }
                    }
                    PickerAction::Selected(path) => self.set_project(path),
                }
            }
            Screen::Session(session) => {
                let action = session.handle_key(key);
                self.mode = session.mode();
                match action {
                    SessionAction::None => {}
                    SessionAction::Quit => {
                        self.cancel_active_job();
                        self.should_quit = true;
                    }
                    SessionAction::OpenPicker => {
                        self.park_active_session();
                        self.screen = Screen::Picker(PickerScreen::new(self.project.clone()));
                    }
                    SessionAction::ExternalEditor => {
                        self.external_editor = Some(session.composer_text());
                    }
                    SessionAction::OpenPath(p) => self.set_project(p),
                    SessionAction::NewSessionTab => self.open_new_session_tab(),
                }
            }
        }
    }
}
