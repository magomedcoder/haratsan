use super::job::{
    Job, PermReq, SpawnAgentArgs, SpawnRemoteArgs, spawn_agent_job, spawn_remote_job,
};
use super::slash_table::{
    SLASH_CMDS, slash_arg_needs_more, slash_arg_query, slash_args, slash_args_filtered,
    slash_cmd_name, slash_desc,
};
use crate::clipboard;
use crate::composer::{PromptFrame, normalize_paste};
use crate::files::{
    AtIndex, active_at_needle, collect_at_index, extract_at_specs, list_at_candidates,
    preview_at_candidate, read_attach_snippet_with_symbols,
};
use crate::health::HealthProbe;
use crate::keybinds::{Action, Keybinds};
use crate::overlays::{
    BranchOverlay, ChatSessionsOverlay, CheckpointOverlay, DevicesOverlay, DiffOverlay,
    ManualOverlay, ModelOverlay, Overlay, OverlayAction, PaletteOverlay, PlanDecision, PlanOverlay,
    SecurityOverlay, SessionListOverlay, TestsOverlay, WikiOverlay,
};
use crate::popup::{Popup, PopupItem, draw_popup, place_above, popup_height};
use crate::theme::{Theme, truncate_middle};
use crate::transcript::TranscriptView;
use crate::width::{str_width, wrap_display};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use haratsan_agent::facade::{build_and_save_plan, build_plan};
use haratsan_agent::session_store::{self, PruneSpec};
use haratsan_agent::{
    ActivityMsg, AgentSession, AskpassRequest, PermissionMode, askpass_is_secret, compact_note,
    force_compact, open_context,
};
use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::{AgentMode, TestKind};
use haratsan_providers::{ChatMessage, Usage};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

const SPINNER: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

fn spinner_char(tick: u64) -> char {
    SPINNER[(tick as usize) % SPINNER.len()]
}

fn thinking_dots(tick: u64) -> &'static str {
    match (tick / 4) % 3 {
        0 => ".",
        1 => "..",
        _ => "...",
    }
}

fn thinking_line(tick: u64, label: &str) -> String {
    format!("{} {label}{}", spinner_char(tick), thinking_dots(tick))
}

fn mic_state_label(state: haratsan_mic::MicState) -> &'static str {
    match state {
        haratsan_mic::MicState::Idle => i18n::t(Msg::MicBadgeOn),
        haratsan_mic::MicState::Listen => i18n::t(Msg::MicStateListen),
        haratsan_mic::MicState::Think => i18n::t(Msg::MicStateThink),
    }
}

fn run_self_cli(args: &[&str]) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let out = Command::new(&exe)
        .args(args)
        .output()
        .map_err(|e| format!("{}: {e}", exe.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        if !stdout.is_empty() {
            Ok(stdout)
        } else if !stderr.is_empty() {
            Ok(stderr)
        } else {
            Ok(String::new())
        }
    } else if !stderr.is_empty() {
        Err(stderr)
    } else if !stdout.is_empty() {
        Err(stdout)
    } else {
        Err(format!("exit {}", out.status))
    }
}

#[derive(Debug, Clone)]
pub enum SessionAction {
    None,
    Quit,
    OpenPicker,
    ExternalEditor,
    OpenPath(PathBuf),
    NewSessionTab,
}

enum MicPrepareMsg {
    Progress(haratsan_mic::PrepareProgress),
    Done(haratsan_mic::PrepareReport),
}

fn mic_prepare_line(progress: &haratsan_mic::PrepareProgress) -> String {
    match progress {
        haratsan_mic::PrepareProgress::Stage { item } => {
            i18n::tr(Msg::MicPreparing, &[("item", item)])
        }
        haratsan_mic::PrepareProgress::Download {
            item,
            downloaded,
            total,
        } => {
            let done = haratsan_core::format::format_bytes(*downloaded);
            if let Some(total) = total.filter(|n| *n > 0) {
                let pct = ((*downloaded as f64 / total as f64) * 100.0).min(100.0) as u32;
                i18n::tr(
                    Msg::MicDownloadLine,
                    &[
                        ("item", item),
                        ("done", &done),
                        ("total", &haratsan_core::format::format_bytes(total)),
                        ("pct", &pct.to_string()),
                    ],
                )
            } else {
                i18n::tr(
                    Msg::MicDownloadLineUnknown,
                    &[("item", item), ("done", &done)],
                )
            }
        }
        haratsan_mic::PrepareProgress::Extract { item } => {
            i18n::tr(Msg::MicExtractLine, &[("item", item)])
        }
    }
}

pub struct SessionScreen {
    path: PathBuf,
    session_id: String,
    model: String,
    base_url: String,
    mode: AgentMode,
    perm_mode: Option<PermissionMode>,
    dry_run: bool,
    auto_approve: bool,
    prompt: PromptFrame,
    transcript: TranscriptView,
    status: String,
    status_error: bool,
    job: Option<Job>,
    slash_selected: usize,
    at_selected: usize,
    at_files: Vec<String>,
    pending_perm: Option<PermReq>,
    streaming_idx: Option<usize>,
    activity_label: String,
    activity_thinking: bool,
    overlay: Option<Overlay>,
    health: HealthProbe,
    tick_n: u64,
    esc_armed: Option<Instant>,
    ctrl_x_armed: Option<Instant>,
    ext_editor_pending: bool,
    bell_pending: bool,
    bell_on_done: bool,
    last_usage: Usage,
    plan_stash: String,
    wiki_rx: Option<Receiver<String>>,
    update_rx: Option<Receiver<String>>,
    pending_prompts: VecDeque<String>,
    plan_mode: bool,
    pending_askpass: Option<AskpassRequest>,
    askpass_secret: bool,
    at_index: Option<(Instant, AtIndex)>,
    shell_rx: Option<Receiver<String>>,
    btw_rx: Option<Receiver<Result<String, String>>>,
    review_rx: Option<Receiver<Result<String, String>>>,
    compact_note: Option<(String, String)>,
    last_findings: Vec<(String, String)>,
    find: Option<FindState>,
    mic: Option<haratsan_mic::MicHandle>,
    mic_partial: String,
    mic_prepare_rx: Option<Receiver<MicPrepareMsg>>,
    mic_prepare_launch: bool,
    mic_prepare_line: String,
    mic_action: SessionAction,
    keybinds: Keybinds,
    server: Option<haratsan_server::Client>,
    remote_rx: Option<Receiver<haratsan_server::ServerEvent>>,
    remote_askpass: Option<(String, String)>,
}

#[derive(Debug, Clone)]
struct FindState {
    query: String,
    matches: Vec<usize>,
    selected: usize,
}

impl SessionScreen {
    pub fn root(&self) -> &std::path::Path {
        &self.path
    }

    pub fn model_name(&self) -> &str {
        &self.model
    }

    pub fn mode(&self) -> AgentMode {
        self.mode
    }

    pub fn open(
        path: PathBuf,
        dry_run: bool,
        session_id: Option<String>,
        mode: AgentMode,
        server: Option<haratsan_server::Client>,
    ) -> Self {
        let mut screen = Self {
            path: path.clone(),
            session_id: String::new(),
            model: String::new(),
            base_url: String::new(),
            mode,
            perm_mode: None,
            dry_run,
            auto_approve: false,
            prompt: PromptFrame::default(),
            transcript: TranscriptView::new(),
            status: String::new(),
            status_error: false,
            job: None,
            slash_selected: 0,
            at_selected: 0,
            at_files: Vec::new(),
            pending_perm: None,
            streaming_idx: None,
            activity_label: String::new(),
            activity_thinking: true,
            overlay: None,
            health: HealthProbe::new(""),
            tick_n: 0,
            esc_armed: None,
            ctrl_x_armed: None,
            ext_editor_pending: false,
            bell_pending: false,
            bell_on_done: true,
            last_usage: Usage::default(),
            plan_stash: String::new(),
            wiki_rx: None,
            update_rx: None,
            pending_prompts: VecDeque::new(),
            plan_mode: false,
            pending_askpass: None,
            askpass_secret: false,
            at_index: None,
            shell_rx: None,
            btw_rx: None,
            review_rx: None,
            compact_note: None,
            last_findings: Vec::new(),
            find: None,
            mic: None,
            mic_partial: String::new(),
            mic_prepare_rx: None,
            mic_prepare_launch: false,
            mic_prepare_line: String::new(),
            mic_action: SessionAction::None,
            keybinds: Keybinds::load(),
            server: server.clone(),
            remote_rx: None,
            remote_askpass: None,
        };
        match open_context(&path, dry_run, false, true, None, Some(mode)) {
            Ok(ctx) => {
                screen.model = ctx.config.llm.model.clone();
                screen.base_url = ctx.config.llm.base_url().to_string();
                screen.auto_approve = ctx.config.run.agent_auto_approve;
                screen.mode = ctx.mode;
                screen.path = ctx.profile.root.clone();
                screen.health = HealthProbe::new(&screen.base_url);
                let loaded = if let Some(id) = session_id {
                    session_store::resolve_id(&id)
                        .and_then(|id| session_store::load(&id))
                        .and_then(|(meta, session)| {
                            session_store::set_active(&screen.path, &meta.id)?;
                            Ok((meta, session))
                        })
                } else {
                    session_store::open_for_workspace(&screen.path)
                };
                match loaded {
                    Ok((meta, session)) => {
                        screen.session_id = meta.id.clone();
                        screen.hydrate_from_session(&session);
                        let analysis = Config::load().map(|c| c.analysis).unwrap_or_default();
                        let idx = haratsan_analysis::index_service::IndexService::status(
                            &screen.path,
                            &analysis,
                        );
                        let mode = if dry_run {
                            i18n::t(Msg::SessionStatusDryRun)
                        } else if screen.auto_approve {
                            i18n::t(Msg::SessionStatusAuto)
                        } else {
                            i18n::t(Msg::SessionStatusBlocked)
                        };
                        let freshness = match idx.freshness.as_str() {
                            "fresh" => i18n::t(Msg::IndexFresh),
                            "stale" => i18n::t(Msg::IndexStale),
                            "building" => i18n::t(Msg::IndexBuilding),
                            "empty" => i18n::t(Msg::IndexEmpty),
                            other => other,
                        };
                        screen.status = i18n::tr(
                            Msg::SessionIndexStatus,
                            &[
                                ("id", &meta.id[..meta.id.len().min(8)]),
                                ("mode", mode),
                                ("freshness", freshness),
                                ("chunks", &idx.chunk_count.to_string()),
                            ],
                        );
                    }
                    Err(err) => {
                        screen.push_system(i18n::tr(
                            Msg::SessionOpenFailed,
                            &[("err", &format!("{err:#}"))],
                        ));
                        screen.status_error = true;
                    }
                }
                if screen.transcript.is_empty() {
                    screen.push_system(i18n::t(Msg::SessionWelcome).into());
                }
                if screen.model.trim().is_empty() {
                    screen.status = i18n::t(Msg::LlmUnavailable).into();
                    screen.status_error = true;
                    screen.open_model_overlay(None);
                }
                screen.update_ghost();
            }
            Err(err) => {
                screen.transcript.push(
                    "system",
                    format!("{}: {err:#}", i18n::t(Msg::SessionFailedOpen)),
                );
                screen.status = i18n::t(Msg::SessionFixHint).into();
                screen.status_error = true;
            }
        }
        screen.attach_remote();
        screen.spawn_update_check();
        screen
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
            || self.wiki_rx.is_some()
            || self.shell_rx.is_some()
            || self.btw_rx.is_some()
            || self.review_rx.is_some()
            || self.mic_prepare_rx.is_some()
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    pub fn tab_title(&self) -> String {
        let name = self
            .path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("session");
        if self.session_id.is_empty() {
            return name.to_string();
        }
        format!(
            "{name}·{}",
            &self.session_id[..self.session_id.len().min(6)]
        )
    }

    pub fn pending_count(&self) -> usize {
        self.pending_prompts.len()
    }

    pub fn cancel_job(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::SeqCst);
            if let Some((client, sid)) = &job.remote {
                let _ = client.cancel(sid);
            }
        }
    }

    pub fn consume_bell(&mut self) -> bool {
        let b = self.bell_pending;
        self.bell_pending = false;
        b
    }

    pub fn wants_external_editor(&mut self) -> bool {
        if self.ext_editor_pending {
            self.ext_editor_pending = false;
            true
        } else {
            false
        }
    }

    pub fn composer_text(&self) -> String {
        self.prompt.text.clone()
    }

    pub fn apply_external_editor(&mut self, text: String) {
        self.prompt.set_text(text);
        self.refresh_at_files();
        self.update_ghost();
    }

    pub fn push_status(&mut self, msg: String) {
        self.status = msg;
        self.status_error = false;
    }

    pub fn poll_askpass(&mut self, rx: &std::sync::mpsc::Receiver<AskpassRequest>) {
        if self.pending_askpass.is_some() {
            return;
        }
        if let Ok(req) = rx.try_recv() {
            self.askpass_secret = askpass_is_secret(&req.prompt);
            self.prompt.hide_input = self.askpass_secret;
            self.prompt.clear();
            self.status = req.prompt.clone();
            self.status_error = false;
            self.pending_askpass = Some(req);
        }
    }

    pub fn conn_glyph(&self) -> &str {
        self.health.state().glyph()
    }

    pub fn ctx_used(&self) -> u32 {
        self.last_usage.total()
    }

    pub fn badges(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        match self.mode {
            AgentMode::Tests => parts.push(i18n::t(Msg::BadgeTests).to_string()),
            AgentMode::Coding => {}
        }
        if self.job.is_some() {
            parts.push(self.job_badge());
        } else if self.pending_perm.is_some() {
            parts.push(i18n::t(Msg::BadgePerm).to_string());
        }
        if matches!(self.overlay, Some(Overlay::Plan(_))) {
            parts.push(i18n::t(Msg::BadgePlan).to_string());
        }
        parts.join(" ")
    }

    fn job_thinking(&self) -> bool {
        self.job.is_some() && self.activity_thinking && self.streaming_idx.is_none()
    }

    fn job_badge(&self) -> String {
        if self.job_thinking() {
            thinking_line(self.tick_n, i18n::t(Msg::BadgeThinking))
        } else {
            format!(
                "{} {}",
                spinner_char(self.tick_n),
                i18n::t(Msg::BadgeWorking)
            )
        }
    }

    fn transcript_thinking(&self) -> Option<String> {
        self.job_thinking()
            .then(|| thinking_line(self.tick_n, i18n::t(Msg::BadgeThinking)))
    }

    fn stt_caption_lines(&self, width: u16) -> Vec<String> {
        if !self.mic_prepare_line.is_empty() {
            return wrap_display(&self.mic_prepare_line, width.saturating_sub(1) as usize);
        }
        if self.mic.is_none() {
            return Vec::new();
        }
        let partial = self.mic_partial.trim();
        if partial.is_empty() {
            return Vec::new();
        }
        let text = format!("{}  {partial}", i18n::t(Msg::MicHeard));
        let mut lines = wrap_display(&text, width.saturating_sub(1) as usize);
        if lines.len() > 2 {
            lines.split_off(lines.len() - 2)
        } else {
            lines
        }
    }

    fn mic_bar_label(&self) -> Option<String> {
        if self.mic_prepare_rx.is_some() && self.mic.is_none() {
            if self.mic_prepare_line.is_empty() {
                return Some(i18n::tr(Msg::MicPreparing, &[("item", "...")]));
            }
            return Some(self.mic_prepare_line.clone());
        }
        let snap = self.mic.as_ref()?.snapshot();
        if self.job.is_some() {
            return Some(mic_state_label(haratsan_mic::MicState::Think).to_string());
        }
        Some(mic_state_label(snap.state).to_string())
    }

    pub fn handle_paste(&mut self, s: &str) {
        if self.overlay.is_some() || self.pending_perm.is_some() {
            return;
        }
        let s = normalize_paste(s);
        if s.is_empty() {
            return;
        }
        self.prompt.insert_str(&s);
        self.slash_selected = 0;
        self.refresh_at_files();
        self.update_ghost();
    }

    fn paste_from_clipboard(&mut self) -> bool {
        if let Some(s) = clipboard::read_paste() {
            self.handle_paste(&s);
            true
        } else {
            false
        }
    }

    fn hydrate_from_session(&mut self, session: &AgentSession) {
        self.transcript.clear();
        for msg in &session.messages {
            if msg.role == "system" {
                continue;
            }
            let role: &'static str = match msg.role.as_str() {
                "user" => "you",
                "assistant" => "assistant",
                "tool" => "tool",
                _ => "system",
            };
            let mut body = msg.content.clone().unwrap_or_default();
            if let Some(calls) = &msg.tool_calls {
                for c in calls {
                    if !body.is_empty() {
                        body.push('\n');
                    }
                    body.push_str(&format!("-> {}({})", c.function.name, c.function.arguments));
                }
            }
            if body.trim().is_empty() {
                continue;
            }
            self.transcript.push(role, body);
        }
    }

    fn attach_remote(&mut self) {
        let Some(client) = self.server.clone() else {
            return;
        };
        if self.session_id.is_empty() {
            return;
        }
        let _ = client.open_session(&self.path, Some(&self.session_id));
        let after = client.session(&self.session_id).map(|v| v.seq).unwrap_or(0);
        self.remote_rx = client.subscribe(&self.session_id, after).ok();
        if client
            .session(&self.session_id)
            .map(|v| v.busy)
            .unwrap_or(false)
            && self.job.is_none()
        {
            self.job = Some(spawn_remote_job(SpawnRemoteArgs {
                client,
                session_id: self.session_id.clone(),
                after,
                prompt: None,
            }));
            self.status = i18n::t(Msg::SessionRunning).into();
        }
    }

    fn poll_remote(&mut self) {
        if self.job.is_some() {
            if self.pending_askpass.is_none() && self.remote_askpass.is_none() {
                if let Some(job) = &self.job {
                    if let Ok(ask) = job.askpass_rx.try_recv() {
                        self.remote_askpass = Some((ask.id, ask.prompt.clone()));
                        self.askpass_secret = askpass_is_secret(&ask.prompt);
                        self.prompt.hide_input = self.askpass_secret;
                        self.prompt.clear();
                        self.status = ask.prompt;
                    }
                }
            }
            return;
        }
        let Some(rx) = &self.remote_rx else {
            return;
        };
        let mut started = false;
        while let Ok(ev) = rx.try_recv() {
            match ev {
                haratsan_server::ServerEvent::Started { .. } => started = true,
                haratsan_server::ServerEvent::User { text, .. } => {
                    self.transcript.push("you", text);
                }
                haratsan_server::ServerEvent::Askpass { id, prompt, .. }
                    if self.remote_askpass.is_none() && self.pending_askpass.is_none() =>
                {
                    self.remote_askpass = Some((id, prompt.clone()));
                    self.askpass_secret = askpass_is_secret(&prompt);
                    self.prompt.hide_input = self.askpass_secret;
                    self.prompt.clear();
                    self.status = prompt;
                }
                _ => {}
            }
        }
        if started {
            if let Some(client) = self.server.clone() {
                let after = client.session(&self.session_id).map(|v| v.seq).unwrap_or(0);
                self.job = Some(spawn_remote_job(SpawnRemoteArgs {
                    client,
                    session_id: self.session_id.clone(),
                    after: after.saturating_sub(8),
                    prompt: None,
                }));
                self.streaming_idx = None;
                self.activity_thinking = true;
                self.status = i18n::t(Msg::SessionRunning).into();
            }
        }
    }

    pub fn tick(&mut self) -> SessionAction {
        self.tick_n = self.tick_n.wrapping_add(1);
        self.health.tick();
        self.poll_remote();
        let wiki_done = match &self.wiki_rx {
            Some(rx) => match rx.try_recv() {
                Ok(msg) => Some(Some(msg)),
                Err(TryRecvError::Disconnected) => Some(None),
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };
        if let Some(maybe_msg) = wiki_done {
            self.wiki_rx = None;
            if let Some(msg) = maybe_msg {
                self.push_system(msg);
                self.status = i18n::t(Msg::StatusIdle).into();
                self.status_error = false;
            }
        }
        let update_done = match &self.update_rx {
            Some(rx) => match rx.try_recv() {
                Ok(msg) => Some(Some(msg)),
                Err(TryRecvError::Disconnected) => Some(None),
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };
        if let Some(maybe_msg) = update_done {
            self.update_rx = None;
            if let Some(msg) = maybe_msg {
                self.push_system(msg);
            }
        }
        let shell_done = match &self.shell_rx {
            Some(rx) => match rx.try_recv() {
                Ok(msg) => Some(msg),
                Err(TryRecvError::Disconnected) => Some(i18n::t(Msg::SessionThreadExit).into()),
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };
        if let Some(msg) = shell_done {
            self.shell_rx = None;
            self.push_system(msg);
            if self.job.is_none() {
                self.status = i18n::t(Msg::StatusIdle).into();
                self.status_error = false;
            }
        }
        let btw_done = match &self.btw_rx {
            Some(rx) => match rx.try_recv() {
                Ok(res) => Some(res),
                Err(TryRecvError::Disconnected) => {
                    Some(Err(i18n::t(Msg::SessionThreadExit).into()))
                }
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };
        if let Some(res) = btw_done {
            self.btw_rx = None;
            match res {
                Ok(text) => self.push_system(format!("btw: {text}")),
                Err(err) => {
                    self.push_system(i18n::tr(Msg::BtwFailed, &[("err", &err)]));
                    self.status_error = true;
                }
            }
            if self.job.is_none() && !self.status_error {
                self.status = i18n::t(Msg::StatusIdle).into();
            }
        }
        let review_done = match &self.review_rx {
            Some(rx) => match rx.try_recv() {
                Ok(res) => Some(res),
                Err(TryRecvError::Disconnected) => {
                    Some(Err(i18n::t(Msg::SessionThreadExit).into()))
                }
                Err(TryRecvError::Empty) => None,
            },
            None => None,
        };
        if let Some(res) = review_done {
            self.review_rx = None;
            match res {
                Ok(text) => self.push_system(format!("review: {text}")),
                Err(err) => {
                    self.push_system(i18n::tr(Msg::ReviewFailed, &[("err", &err)]));
                    self.status_error = true;
                }
            }
            if self.job.is_none() && !self.status_error {
                self.status = i18n::t(Msg::StatusIdle).into();
            }
        }
        if self.pending_perm.is_none() {
            if let Some(job) = &self.job {
                if let Ok(req) = job.perm_rx.try_recv() {
                    self.pending_perm = Some(req);
                    self.status = i18n::t(Msg::PermPrompt).into();
                    self.status_error = false;
                }
            }
        }

        self.poll_mic_prepare();
        self.poll_mic();

        let Some(job) = &self.job else {
            return std::mem::replace(&mut self.mic_action, SessionAction::None);
        };

        while let Ok(msg) = job.activity_rx.try_recv() {
            match msg {
                ActivityMsg::ModelTurn { label } => {
                    self.streaming_idx = None;
                    self.activity_label = label;
                    self.activity_thinking = true;
                }
                ActivityMsg::ToolStart {
                    name,
                    arguments,
                    label,
                } => {
                    self.streaming_idx = None;
                    self.activity_label = label;
                    self.activity_thinking = false;
                    let args = truncate_tool_args(&arguments, 120);
                    self.transcript.push("tool", format!("-> {name}({args})"));
                    self.transcript.stick_bottom = true;
                }
                ActivityMsg::ToolDiff { path, diff } => {
                    self.transcript.push("tool", format!("diff {path}\n{diff}"));
                    self.transcript.stick_bottom = true;
                }
                ActivityMsg::ToolFindings { path, text } => {
                    self.last_findings.retain(|(p, _)| p != &path);
                    self.last_findings.push((path, text.clone()));
                    self.transcript.push("tool", text);
                    self.transcript.stick_bottom = true;
                }
                ActivityMsg::Compact { done, remaining } => {
                    self.compact_note = Some((done, remaining));
                }
                ActivityMsg::Done { label } => {
                    self.activity_label = label;
                    self.activity_thinking = false;
                }
            }
        }

        if let Ok(buf) = job.stream_buf.lock() {
            if !buf.is_empty() {
                let text = buf.clone();
                drop(buf);
                if let Some(idx) = self.streaming_idx {
                    if let Some(e) = self.transcript.entries.get_mut(idx) {
                        e.text = text;
                        self.transcript.invalidate();
                    }
                } else {
                    self.transcript.push("assistant", text);
                    self.streaming_idx = Some(self.transcript.entries.len().saturating_sub(1));
                }
            }
        }

        let elapsed = job.started.elapsed().as_secs();
        let spin = spinner_char(self.tick_n);

        match job.rx.try_recv() {
            Ok(Ok(outcome)) => {
                let started = job.started;
                self.job = None;
                self.pending_perm = None;
                self.activity_label.clear();
                self.activity_thinking = true;
                let text = if outcome.final_text.trim().is_empty() {
                    i18n::t(Msg::SessionEmptyResponse).into()
                } else {
                    outcome.final_text
                };
                if let Some(idx) = self.streaming_idx.take() {
                    if let Some(e) = self.transcript.entries.get_mut(idx) {
                        e.text = text.clone();
                        self.transcript.invalidate();
                    }
                } else {
                    self.transcript.push("assistant", text.clone());
                }
                let tok = outcome.usage.total();
                self.last_usage = outcome.usage;
                let status = if outcome.cancelled {
                    i18n::t(Msg::SessionOutcomeCancelled)
                } else {
                    i18n::t(Msg::SessionOutcomeOk)
                };
                self.status = format!(
                    "{}tokens≈{tok}",
                    i18n::tr(
                        Msg::SessionOutcomeLine,
                        &[
                            ("turns", &outcome.turns.to_string()),
                            ("tools", &outcome.tool_calls.to_string()),
                            ("status", status),
                        ],
                    )
                );
                self.status_error = outcome.cancelled;
                if self.bell_on_done && started.elapsed() > Duration::from_secs(3) {
                    self.bell_pending = true;
                }
                self.transcript.stick_bottom = true;
                if let Some(next) = self.pending_prompts.pop_front() {
                    self.push_system(i18n::tr(
                        Msg::PendingRunningNext,
                        &[("n", &self.pending_prompts.len().to_string())],
                    ));
                    self.start_agent(next);
                }
            }
            Ok(Err(err)) => {
                self.job = None;
                self.pending_perm = None;
                self.streaming_idx = None;
                self.activity_label.clear();
                self.activity_thinking = true;
                let short: String = err.chars().take(120).collect();
                self.transcript
                    .push("system", format!("{}{short}", i18n::t(Msg::ErrorPrefix)));
                self.status = i18n::t(Msg::SessionError).into();
                self.status_error = true;
            }
            Err(TryRecvError::Empty) => {
                if self.pending_perm.is_none() && self.pending_askpass.is_none() {
                    let label = if self.activity_label.is_empty() {
                        i18n::t(Msg::SessionRunning).to_string()
                    } else {
                        self.activity_label.clone()
                    };
                    self.status = format!(
                        "{spin} {label}  {elapsed}s · {}",
                        i18n::t(Msg::SessionEscHint)
                    );
                    self.status_error = false;
                }
            }
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                self.pending_perm = None;
                self.activity_label.clear();
                self.activity_thinking = true;
                self.status = i18n::t(Msg::SessionThreadExit).into();
                self.status_error = true;
            }
        }
        std::mem::replace(&mut self.mic_action, SessionAction::None)
    }

    fn finish_askpass(&mut self, req: AskpassRequest, answer: Option<String>) {
        req.answer(answer);
        self.pending_askpass = None;
        self.askpass_secret = false;
        self.prompt.hide_input = false;
        if self.job.is_none() {
            self.status = i18n::t(Msg::StatusIdle).into();
            self.status_error = false;
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> SessionAction {
        if let Some((id, _)) = self.remote_askpass.take() {
            match key.code {
                KeyCode::Esc => {
                    if let Some(client) = &self.server {
                        let _ = client.askpass(&id, None);
                    }
                    self.askpass_secret = false;
                    self.prompt.hide_input = false;
                    return SessionAction::None;
                }
                KeyCode::Enter => {
                    let text = self.prompt.text.clone();
                    self.prompt.clear();
                    if let Some(client) = &self.server {
                        let _ = client.askpass(&id, Some(text));
                    }
                    self.askpass_secret = false;
                    self.prompt.hide_input = false;
                    return SessionAction::None;
                }
                _ => {
                    self.remote_askpass = Some((id, self.status.clone()));
                }
            }
        }
        if let Some(req) = self.pending_askpass.take() {
            match key.code {
                KeyCode::Esc => {
                    self.finish_askpass(req, None);
                    return SessionAction::None;
                }
                KeyCode::Enter => {
                    let text = self.prompt.text.clone();
                    self.prompt.clear();
                    self.finish_askpass(req, Some(text));
                    return SessionAction::None;
                }
                _ => {
                    self.pending_askpass = Some(req);
                }
            }
        }

        if let Some(req) = self.pending_perm.take() {
            let reply = match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    Some(haratsan_agent::ConfirmReply::AllowOnce)
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    Some(haratsan_agent::ConfirmReply::AllowSession)
                }
                KeyCode::Char('p') | KeyCode::Char('P') => {
                    Some(haratsan_agent::ConfirmReply::AllowProject)
                }
                KeyCode::Char('d') => Some(haratsan_agent::ConfirmReply::DenySession),
                KeyCode::Char('D') => Some(haratsan_agent::ConfirmReply::DenyProject),
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    Some(haratsan_agent::ConfirmReply::Deny)
                }
                _ => None,
            };
            if let Some(reply) = reply {
                let _ = req.reply.send(reply);
            } else {
                self.pending_perm = Some(req);
            }
            return SessionAction::None;
        }

        if let Some(overlay) = &mut self.overlay {
            if key.modifiers.is_empty()
                && matches!(
                    key.code,
                    KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown
                )
            {
                let up = matches!(key.code, KeyCode::Up | KeyCode::PageUp);
                if overlay.scroll_content(up) {
                    return SessionAction::None;
                }
            }
            let action = overlay.handle_key(key);
            return self.apply_overlay_action(action);
        }

        if self.find.is_some() {
            return self.handle_find_key(key);
        }

        let wants_paste = (key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('v') | KeyCode::Char('V')))
            || (key.code == KeyCode::Insert && key.modifiers.contains(KeyModifiers::SHIFT));
        if wants_paste {
            if self.paste_from_clipboard() {
                return SessionAction::None;
            }
            return SessionAction::None;
        }

        if self.job.is_some() && self.pending_askpass.is_none() {
            if self.handle_esc_sequence(key) {
                if let Some(job) = &self.job {
                    job.cancel.store(true, Ordering::SeqCst);
                }
                self.status = i18n::t(Msg::SessionCancelReq).into();
                return SessionAction::None;
            }
            if matches!(key.code, KeyCode::PageUp) {
                self.transcript.scroll_up(3);
                return SessionAction::None;
            }
            if matches!(key.code, KeyCode::PageDown) {
                self.transcript.scroll_down(3);
                return SessionAction::None;
            }
            if key.code == KeyCode::Enter && key.modifiers.contains(KeyModifiers::ALT) {
                return self.submit_composer_queued();
            }
            if key.code == KeyCode::Enter && !is_prompt_newline_key(&key) {
                return self.submit_composer_steer();
            }
        }

        if self.keybinds.matches(Action::CommandPalette, key) {
            self.overlay = Some(Overlay::Palette(PaletteOverlay::new()));
            return SessionAction::None;
        }

        if self.keybinds.matches(Action::ExpandFold, key) {
            let _ = self.transcript.toggle_last_fold();
            return SessionAction::None;
        }

        if self.keybinds.matches(Action::ProjectPicker, key) {
            return SessionAction::OpenPicker;
        }

        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('x') {
            self.ctrl_x_armed = Some(Instant::now());
            self.status = i18n::t(Msg::StatusOpenEditor).into();
            return SessionAction::None;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('e') {
            if self
                .ctrl_x_armed
                .map(|t| t.elapsed() < Duration::from_secs(30))
                .unwrap_or(false)
            {
                self.ctrl_x_armed = None;
                self.ext_editor_pending = true;
                return SessionAction::ExternalEditor;
            }
        }

        if self.at_active() {
            match key.code {
                KeyCode::Up => {
                    self.at_selected = self.at_selected.saturating_sub(1);
                    return SessionAction::None;
                }
                KeyCode::Down => {
                    if !self.at_files.is_empty() {
                        self.at_selected =
                            (self.at_selected + 1).min(self.at_files.len().saturating_sub(1));
                    }
                    return SessionAction::None;
                }
                KeyCode::Tab | KeyCode::Enter => {
                    if let Some(path) = self.at_files.get(self.at_selected).cloned() {
                        self.insert_at_path(&path);
                    }
                    return SessionAction::None;
                }
                KeyCode::BackTab if self.at_active() => {
                    if !self.at_files.is_empty() {
                        self.at_selected = if self.at_selected == 0 {
                            self.at_files.len() - 1
                        } else {
                            self.at_selected - 1
                        };
                    }
                    return SessionAction::None;
                }
                KeyCode::Esc => {
                    if let Some(idx) = self.prompt.text.rfind('@') {
                        self.prompt.text.truncate(idx);
                        self.prompt.cursor = self.prompt.text.len();
                        self.refresh_at_files();
                        self.update_ghost();
                    }
                    return SessionAction::None;
                }
                _ => {}
            }
        }

        if self.slash_arg_active() {
            match key.code {
                KeyCode::Up | KeyCode::BackTab => {
                    let n = self.slash_args_filtered_list().len();
                    if n > 0 {
                        self.slash_selected = if self.slash_selected == 0 {
                            n - 1
                        } else {
                            self.slash_selected - 1
                        };
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Down => {
                    let n = self.slash_args_filtered_list().len();
                    if n > 0 {
                        self.slash_selected = (self.slash_selected + 1) % n;
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Tab => {
                    if let Some((cmd, arg)) = self.slash_selected_arg() {
                        if slash_arg_needs_more(cmd, arg) {
                            self.prompt.set_text(format!("/{cmd} {arg} "));
                        } else {
                            self.prompt.set_text(format!("/{cmd} {arg}"));
                        }
                        self.slash_selected = 0;
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Esc => {
                    if let Some(cmd) = slash_cmd_name(&self.prompt.text) {
                        self.prompt.set_text(format!("/{cmd}"));
                    } else {
                        self.prompt.clear();
                    }
                    self.slash_selected = 0;
                    self.update_ghost();
                    return SessionAction::None;
                }
                _ => {}
            }
        } else if self.slash_cmd_active() {
            match key.code {
                KeyCode::Up | KeyCode::BackTab => {
                    let n = self.slash_filtered().len();
                    if n > 0 {
                        self.slash_selected = if self.slash_selected == 0 {
                            n - 1
                        } else {
                            self.slash_selected - 1
                        };
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Down => {
                    let n = self.slash_filtered().len();
                    if n > 0 {
                        self.slash_selected = (self.slash_selected + 1) % n;
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Tab => {
                    if let Some(cmd) = self.slash_filtered().get(self.slash_selected).copied() {
                        self.prompt.set_text(format!("/{cmd} "));
                        self.slash_selected = 0;
                    }
                    self.update_ghost();
                    return SessionAction::None;
                }
                KeyCode::Esc => {
                    self.prompt.text.clear();
                    self.prompt.cursor = 0;
                    self.slash_selected = 0;
                    self.update_ghost();
                    return SessionAction::None;
                }
                _ => {}
            }
        }

        if key.code == KeyCode::Esc {
            if self.handle_esc_sequence(key) {
                if self.prompt.text.is_empty() {
                    return SessionAction::Quit;
                }
                self.prompt.clear();
                self.refresh_at_files();
                self.update_ghost();
                return SessionAction::None;
            }
            return SessionAction::None;
        }

        if is_prompt_newline_key(&key) {
            self.prompt.insert_char('\n');
            self.update_ghost();
            return SessionAction::None;
        }

        if key.code == KeyCode::Enter {
            if self.slash_arg_active() {
                if let Some((cmd, arg)) = self.slash_selected_arg() {
                    if slash_arg_needs_more(cmd, arg) {
                        self.prompt.set_text(format!("/{cmd} {arg} "));
                        self.slash_selected = 0;
                        self.update_ghost();
                        return SessionAction::None;
                    }
                    self.prompt.set_text(format!("/{cmd} {arg}"));
                    return self.submit_composer();
                }
                return SessionAction::None;
            }
            if self.slash_cmd_active() {
                let filtered = self.slash_filtered();
                let exact = SLASH_CMDS
                    .iter()
                    .any(|c| self.prompt.text.trim() == format!("/{c}"));
                if !exact {
                    if let Some(cmd) = filtered.get(self.slash_selected).copied() {
                        if slash_args(cmd).is_some() {
                            self.prompt.set_text(format!("/{cmd} "));
                            self.slash_selected = 0;
                            self.update_ghost();
                            return SessionAction::None;
                        }
                        if filtered.len() == 1 || self.prompt.text.trim() == "/" {
                            self.prompt.set_text(format!("/{cmd}"));
                        } else if !self.prompt.text.contains(' ') {
                            self.prompt.set_text(format!("/{cmd} "));
                            return SessionAction::None;
                        }
                    }
                } else if let Some(cmd) = slash_cmd_name(self.prompt.text.trim()) {
                    if slash_args(cmd).is_some() {
                        self.prompt.set_text(format!("/{cmd} "));
                        self.slash_selected = 0;
                        self.update_ghost();
                        return SessionAction::None;
                    }
                }
            }
            return self.submit_composer();
        }

        if !self.slash_cmd_active()
            && !self.slash_arg_active()
            && !self.at_needle_open()
            && !self.at_active()
        {
            match key.code {
                KeyCode::PageUp => {
                    self.transcript.scroll_up(5);
                    return SessionAction::None;
                }
                KeyCode::PageDown => {
                    self.transcript.scroll_down(5);
                    return SessionAction::None;
                }
                KeyCode::Up if key.modifiers.is_empty() => {
                    if !self.prompt.handle_key(key) {
                        self.transcript.scroll_up(3);
                    } else {
                        self.slash_selected = 0;
                        self.refresh_at_files();
                        self.update_ghost();
                    }
                    return SessionAction::None;
                }
                KeyCode::Down if key.modifiers.is_empty() => {
                    if !self.prompt.handle_key(key) {
                        self.transcript.scroll_down(3);
                    } else {
                        self.slash_selected = 0;
                        self.refresh_at_files();
                        self.update_ghost();
                    }
                    return SessionAction::None;
                }
                _ => {}
            }
        }

        if self.prompt.handle_key(key) {
            self.slash_selected = 0;
            self.refresh_at_files();
            self.update_ghost();
            return SessionAction::None;
        }

        SessionAction::None
    }

    fn handle_esc_sequence(&mut self, key: KeyEvent) -> bool {
        if key.code != KeyCode::Esc {
            self.esc_armed = None;
            return false;
        }
        let now = Instant::now();
        if let Some(t) = self.esc_armed {
            if now.duration_since(t) < Duration::from_millis(800) {
                self.esc_armed = None;
                return true;
            }
        }
        self.esc_armed = Some(now);
        false
    }

    fn apply_overlay_action(&mut self, action: OverlayAction) -> SessionAction {
        match action {
            OverlayAction::None => SessionAction::None,
            OverlayAction::Close => {
                self.overlay = None;
                SessionAction::None
            }
            OverlayAction::SwitchSession(p) => {
                self.overlay = None;
                SessionAction::OpenPath(p)
            }
            OverlayAction::ResumeChatSession(id) => {
                self.overlay = None;
                self.switch_chat_session(Some(id));
                SessionAction::None
            }
            OverlayAction::NewChatSession => {
                self.overlay = None;
                self.switch_chat_session(None);
                SessionAction::None
            }
            OverlayAction::SwitchBranch(branch) => {
                let out = Command::new("git")
                    .args(["checkout", &branch])
                    .current_dir(&self.path)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .output();
                self.overlay = None;
                let msg = match out {
                    Ok(o) if o.status.success() => {
                        i18n::tr(Msg::GitCheckoutOk, &[("branch", &branch)])
                    }
                    Ok(o) => {
                        let err = String::from_utf8_lossy(&o.stderr);
                        let err = err.trim();
                        let err = if err.is_empty() {
                            o.status.to_string()
                        } else {
                            err.to_string()
                        };
                        i18n::tr(Msg::GitCheckoutFailed, &[("err", &err)])
                    }
                    Err(e) => i18n::tr(Msg::GitCheckoutError, &[("err", &e.to_string())]),
                };
                self.push_status(msg);
                SessionAction::None
            }
            OverlayAction::PlanDone(PlanDecision::Approve) => {
                let body = self.plan_stash.clone();
                self.overlay = None;
                if !body.is_empty() {
                    self.transcript
                        .push("you", i18n::t(Msg::ProposePlanApproved));
                    self.start_agent(body);
                }
                SessionAction::None
            }
            OverlayAction::PlanDone(PlanDecision::Edit) => {
                self.overlay = None;
                if !self.plan_stash.is_empty() {
                    self.prompt.set_text(self.plan_stash.clone());
                }
                self.ext_editor_pending = true;
                SessionAction::ExternalEditor
            }
            OverlayAction::PlanDone(_) => {
                self.overlay = None;
                SessionAction::None
            }
            OverlayAction::TestsRunAgent(prompt) => {
                self.overlay = None;
                if self.mode != AgentMode::Tests {
                    self.mode = AgentMode::Tests;
                }
                self.transcript.push("you", prompt.clone());
                self.start_agent(prompt);
                SessionAction::None
            }
            OverlayAction::SecurityStatus(msg) => {
                self.push_system(msg);
                SessionAction::None
            }
            OverlayAction::WikiAnalyze => {
                self.overlay = None;
                self.handle_wiki_slash("analyze");
                SessionAction::None
            }
            OverlayAction::WikiPlan => {
                self.overlay = None;
                match haratsan_wiki::plan_items_from_wiki(&self.path, None, 40) {
                    Ok(items) => {
                        self.push_system(i18n::tr(
                            Msg::WikiExtraPlanItems,
                            &[("n", &items.len().to_string())],
                        ));
                        self.overlay = Some(Overlay::Wiki(WikiOverlay::from_root(&self.path)));
                    }
                    Err(e) => self.push_system(i18n::tr(
                        Msg::WikiStatusError,
                        &[("err", &format!("{e:#}"))],
                    )),
                }
                SessionAction::None
            }
            OverlayAction::WikiHelp => {
                self.overlay = None;
                self.handle_wiki_slash("help");
                SessionAction::None
            }
            OverlayAction::WikiDrift => {
                self.overlay = None;
                self.handle_wiki_slash("drift");
                SessionAction::None
            }
            OverlayAction::WikiUpdate => {
                self.overlay = None;
                self.handle_wiki_slash("update");
                SessionAction::None
            }
            OverlayAction::RestoreCheckpoint(id) => {
                self.overlay = None;
                self.restore_checkpoint(id, false);
                SessionAction::None
            }
            OverlayAction::SelectMicDevice { name } => {
                match haratsan_mic::persist_input_device(&name) {
                    Ok(_) => {
                        if let Some(Overlay::Devices(overlay)) = &mut self.overlay {
                            overlay.refresh_current();
                        }
                        let shown = if name.trim().is_empty() {
                            i18n::t(Msg::MicDeviceDefault).to_string()
                        } else {
                            name
                        };
                        self.push_system(i18n::tr(Msg::MicDeviceSelected, &[("name", &shown)]));
                        if self.mic.is_some() {
                            self.halt_mic();
                            self.launch_mic();
                        }
                    }
                    Err(err) => {
                        self.push_system(format!("{err:#}"));
                        self.status_error = true;
                    }
                }
                SessionAction::None
            }
            OverlayAction::SelectModel(id) => {
                self.overlay = None;
                if self.job.is_some() {
                    self.push_system(i18n::t(Msg::ModelBusyReject).into());
                    return SessionAction::None;
                }
                match haratsan_core::config::persist_llm_model(&id) {
                    Ok(_) => {
                        self.model = id.clone();
                        self.status = i18n::tr(Msg::ModelSelected, &[("model", &id)]);
                        self.status_error = false;
                    }
                    Err(err) => {
                        self.push_system(format!("{err:#}"));
                        self.status_error = true;
                    }
                }
                SessionAction::None
            }
            OverlayAction::RunSlash(cmd) => {
                self.overlay = None;
                self.handle_slash(&cmd)
            }
            OverlayAction::RunKeybind(name) => {
                self.overlay = None;
                match name.as_str() {
                    "project_picker" => SessionAction::OpenPicker,
                    "new_tab" => SessionAction::NewSessionTab,
                    "external_editor" => {
                        self.ext_editor_pending = true;
                        SessionAction::ExternalEditor
                    }
                    "history_search" => {
                        let _ = self
                            .prompt
                            .handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL));
                        SessionAction::None
                    }
                    "history_prev" => {
                        let _ = self
                            .prompt
                            .handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
                        SessionAction::None
                    }
                    "expand_fold" => {
                        let _ = self.transcript.toggle_last_fold();
                        SessionAction::None
                    }
                    _ => SessionAction::None,
                }
            }
        }
    }

    fn open_model_overlay(&mut self, filter: Option<&str>) {
        let llm = Config::load()
            .map(|c| {
                let mut llm = c.llm;
                if llm.model.trim().is_empty() && !self.model.is_empty() {
                    llm.model = self.model.clone();
                }
                if !self.base_url.is_empty() {
                    let idx = llm
                        .providers
                        .iter()
                        .position(|p| p.id == llm.active_provider_id)
                        .unwrap_or(0);
                    if let Some(p) = llm.providers.get_mut(idx) {
                        p.base_url = self.base_url.clone();
                    }
                }
                llm.ensure_providers();
                llm
            })
            .unwrap_or_else(|_| {
                let mut llm = haratsan_core::config::LlmConfig {
                    model: self.model.clone(),
                    ..Default::default()
                };
                if !self.base_url.is_empty() {
                    llm.providers[0].base_url = self.base_url.clone();
                }
                llm.ensure_providers();
                llm
            });
        let mut overlay = ModelOverlay::fetch(&llm);
        if let Some(f) = filter {
            if !f.is_empty() {
                overlay.filter = f.to_string();
                overlay.selected = 0;
            }
        }
        self.overlay = Some(Overlay::Model(overlay));
    }

    fn at_needle_open(&self) -> bool {
        active_at_needle(&self.prompt.text).is_some()
    }

    fn insert_at_path(&mut self, path: &str) {
        if let Some(idx) = self.prompt.text.rfind('@') {
            self.prompt.text.truncate(idx);
            self.prompt.text.push('@');
            self.prompt.text.push_str(path);
            self.prompt.text.push(' ');
            self.prompt.cursor = self.prompt.text.len();
        }
        self.refresh_at_files();
        self.update_ghost();
    }

    fn refresh_at_files(&mut self) {
        if let Some(needle) = active_at_needle(&self.prompt.text) {
            let stale = self
                .at_index
                .as_ref()
                .map(|(t, _)| t.elapsed() > Duration::from_secs(8))
                .unwrap_or(true);
            if stale {
                self.at_index = Some((Instant::now(), collect_at_index(&self.path)));
            }
            let index = self
                .at_index
                .as_ref()
                .map(|(_, idx)| idx)
                .expect("at index");
            self.at_files = list_at_candidates(index, &needle);
            if self.at_selected >= self.at_files.len() {
                self.at_selected = self.at_files.len().saturating_sub(1);
            }
        } else {
            self.at_files.clear();
            self.at_selected = 0;
        }
    }

    fn at_active(&self) -> bool {
        active_at_needle(&self.prompt.text).is_some() && !self.at_files.is_empty()
    }

    fn build_prompt_from_composer(&mut self) -> Option<(String, String)> {
        if self.pending_askpass.is_some() {
            return None;
        }
        let text = self.prompt.text.trim().to_string();
        if text.is_empty() {
            return None;
        }
        self.prompt.push_history(&text);
        self.prompt.clear();
        self.refresh_at_files();
        self.update_ghost();
        if text.starts_with('/')
            || text.starts_with('!')
            || haratsan_commands::resolve_nl(&text).is_some()
        {
            return Some((text.clone(), text));
        }

        let specs = extract_at_specs(&text);
        let mut prompt = text.clone();
        if !specs.is_empty() {
            prompt.push_str("\n\n# Attached files\n");
            let symbols = self
                .at_index
                .as_ref()
                .map(|(_, idx)| idx.symbols.as_slice())
                .unwrap_or(&[]);
            for spec in &specs {
                if let Some((path, body)) =
                    read_attach_snippet_with_symbols(&self.path, spec, symbols)
                {
                    prompt.push_str(&format!("\n## {path}\n```\n{body}\n```\n"));
                }
            }
        }
        Some((text, prompt))
    }

    fn submit_composer(&mut self) -> SessionAction {
        let Some((text, prompt)) = self.build_prompt_from_composer() else {
            return SessionAction::None;
        };
        if let Some(cmd) = text.strip_prefix('/') {
            return self.handle_slash(cmd);
        }
        if text.starts_with('!') {
            return self.run_bang_shell(text.trim_start_matches('!').trim());
        }
        if let Some(cmd) = haratsan_commands::resolve_nl(&text) {
            return self.handle_slash(&cmd);
        }

        self.transcript.push("you", text.clone());
        if self.job.is_some() {
            self.enqueue_pending(prompt);
        } else {
            self.start_agent(prompt);
        }
        SessionAction::None
    }

    fn submit_composer_steer(&mut self) -> SessionAction {
        let Some((text, prompt)) = self.build_prompt_from_composer() else {
            return SessionAction::None;
        };
        if text.starts_with('/') {
            return self.handle_slash(text.trim_start_matches('/'));
        }
        if text.starts_with('!') {
            return self.run_bang_shell(text.trim_start_matches('!').trim());
        }
        self.transcript.push("you", text.clone());
        if let Some(job) = &self.job {
            if let Ok(mut q) = job.steer.lock() {
                q.push_back(prompt);
            }
            self.push_system(i18n::t(Msg::PendingSteered).into());
        } else {
            self.start_agent(prompt);
        }
        SessionAction::None
    }

    fn submit_composer_queued(&mut self) -> SessionAction {
        let Some((text, prompt)) = self.build_prompt_from_composer() else {
            return SessionAction::None;
        };
        if text.starts_with('/') {
            return self.handle_slash(text.trim_start_matches('/'));
        }
        if text.starts_with('!') {
            return self.run_bang_shell(text.trim_start_matches('!').trim());
        }
        self.transcript.push("you", text.clone());
        self.enqueue_pending(prompt);
        SessionAction::None
    }

    fn enqueue_pending(&mut self, prompt: String) {
        self.pending_prompts.push_back(prompt);
        self.push_system(i18n::tr(
            Msg::PendingQueued,
            &[("n", &self.pending_prompts.len().to_string())],
        ));
    }

    fn handle_slash(&mut self, cmd: &str) -> SessionAction {
        let cmd = cmd.trim();
        let mut parts = cmd.split_whitespace();
        let name = parts.next().unwrap_or("");
        if name == "git" {
            match parts.next() {
                None => {
                    self.push_system(i18n::t(Msg::UsageGit).into());
                    return SessionAction::None;
                }
                Some("diff") => {
                    self.overlay = Some(Overlay::Diff(DiffOverlay::from_git(&self.path)));
                    return SessionAction::None;
                }
                Some("branch") => {
                    self.overlay = Some(Overlay::Branch(BranchOverlay::from_git(&self.path)));
                    return SessionAction::None;
                }
                Some(_) => {}
            }
        }
        match name {
            "help" => {
                self.push_system(Self::help_text());
            }
            "mic" => {
                self.handle_mic(parts.next());
            }
            "btw" => {
                let question = cmd.strip_prefix("btw").unwrap_or("").trim();
                self.start_btw(question);
            }
            "review" => {
                self.start_review(false);
            }
            "auto_review" => {
                self.start_review(true);
            }
            "find" => {
                let query = cmd.strip_prefix("find").unwrap_or("").trim();
                self.open_find(query);
            }
            "exit" => return SessionAction::Quit,
            "mode" => {
                let arg = parts.next();
                match arg {
                    None => {
                        self.push_system(i18n::tr(
                            Msg::ModeCurrent,
                            &[("mode", self.mode.as_str())],
                        ));
                    }
                    Some(raw) => match raw.parse::<AgentMode>() {
                        Ok(next) => {
                            self.mode = next;
                            self.push_system(i18n::tr(
                                Msg::ModeSwitched,
                                &[("mode", self.mode.as_str())],
                            ));
                        }
                        Err(err) => {
                            self.push_system(format!("{err}; {}", i18n::t(Msg::UsageMode)));
                        }
                    },
                }
            }
            "permissions" => match parts.next() {
                None => {
                    let mode = self
                        .perm_mode
                        .map(|m| m.as_str())
                        .unwrap_or(if self.auto_approve {
                            "auto"
                        } else if self.dry_run {
                            "dry-run"
                        } else {
                            "prompt"
                        });
                    self.push_system(i18n::tr(Msg::PermissionsCurrent, &[("mode", mode)]));
                }
                Some("show") => {
                    let mode = self
                        .perm_mode
                        .map(|m| m.as_str())
                        .unwrap_or(if self.auto_approve {
                            "auto"
                        } else if self.dry_run {
                            "dry-run"
                        } else {
                            "prompt"
                        });
                    self.push_system(i18n::tr(Msg::PermissionsCurrent, &[("mode", mode)]));
                }
                Some(raw) => match raw.parse::<PermissionMode>() {
                    Ok(next) => {
                        self.perm_mode = Some(next);
                        self.auto_approve = matches!(next, PermissionMode::AutoYes);
                        if matches!(next, PermissionMode::DryRun) {
                            self.dry_run = true;
                        }
                        self.push_system(i18n::tr(
                            Msg::PermissionsSwitched,
                            &[("mode", next.as_str())],
                        ));
                    }
                    Err(err) => {
                        self.push_system(format!("{err}; {}", i18n::t(Msg::UsagePermissions)));
                    }
                },
            },
            "compact" => {
                if !self.require_model() {
                    return SessionAction::None;
                }
                match open_context(
                    &self.path,
                    true,
                    false,
                    true,
                    Some(&self.model),
                    Some(self.mode),
                ) {
                    Ok(ctx) => {
                        if self.session_id.is_empty() {
                            self.push_system(i18n::t(Msg::CompactSkipped).into());
                        } else {
                            match session_store::load(&self.session_id) {
                                Ok((_, mut session)) => {
                                    let before = session.messages.len();
                                    match force_compact(ctx.llm.as_ref(), &mut session) {
                                        Ok(()) => {
                                            let _ = session_store::save(&self.session_id, &session);
                                            if session.messages.len() < before {
                                                let note = compact_note(&session);
                                                self.compact_note =
                                                    Some((note.done, note.remaining));
                                                self.push_system(i18n::t(Msg::CompactDone).into());
                                            } else {
                                                self.push_system(
                                                    i18n::t(Msg::CompactSkipped).into(),
                                                );
                                            }
                                        }
                                        Err(e) => self.push_system(i18n::tr(
                                            Msg::ToolFailed,
                                            &[("name", "compact"), ("err", &format!("{e:#}"))],
                                        )),
                                    }
                                }
                                Err(e) => self.push_system(i18n::tr(
                                    Msg::SessionCmdError,
                                    &[("err", &format!("{e:#}"))],
                                )),
                            }
                        }
                    }
                    Err(e) => self.push_system(i18n::tr(
                        Msg::ToolFailed,
                        &[("name", "compact"), ("err", &format!("{e:#}"))],
                    )),
                }
            }
            "undo" => {
                let force = parts.next() == Some("force");
                match open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)) {
                    Ok(ctx) => match ctx.checkpoints.undo(force) {
                        Ok(restored) => {
                            if !restored.prompt.is_empty() {
                                self.prompt.set_text(restored.prompt.clone());
                            }
                            self.push_system(i18n::tr(
                                Msg::UndoDone,
                                &[
                                    ("turns", &restored.turns.len().to_string()),
                                    ("written", &restored.written.len().to_string()),
                                    ("removed", &restored.removed.len().to_string()),
                                ],
                            ));
                        }
                        Err(haratsan_agent::RestoreError::Nothing) => {
                            self.push_system(i18n::t(Msg::UndoNothing).into())
                        }
                        Err(err) => self.push_system(format!("{err}")),
                    },
                    Err(e) => self.push_system(i18n::tr(
                        Msg::ToolFailed,
                        &[("name", "undo"), ("err", &format!("{e:#}"))],
                    )),
                }
            }
            "rewind" => match parts.next() {
                None => {
                    self.overlay = Some(Overlay::Checkpoints(CheckpointOverlay::open(&self.path)));
                }
                Some(id_raw) => {
                    let force = parts.next() == Some("force");
                    match id_raw.parse::<u64>() {
                        Ok(id) => self.restore_checkpoint(id, force),
                        Err(_) => self.push_system(i18n::t(Msg::UsageRewind).into()),
                    }
                }
            },
            "clear" => {
                if !self.session_id.is_empty() {
                    let _ = session_store::clear_messages(&self.session_id);
                }
                self.transcript.clear();
                self.status = i18n::t(Msg::SessionCleared).into();
                self.status_error = false;
            }
            "audit" => {
                match open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)) {
                    Ok(ctx) => self.push_system(ctx.audit.summary()),
                    Err(err) => self
                        .push_system(i18n::tr(Msg::AuditFailed, &[("err", &format!("{err:#}"))])),
                }
            }
            "test_scan" => match haratsan_lang::discover::discover(&self.path) {
                Ok(profile) => self.push_system(i18n::tr(
                    Msg::ScanSummary,
                    &[
                        ("lang", profile.language.as_str()),
                        ("pkg", &profile.package_name),
                        ("cmd", &profile.test_command),
                    ],
                )),
                Err(err) => {
                    self.push_system(i18n::tr(Msg::ScanFailed, &[("err", &format!("{err:#}"))]))
                }
            },
            "test_plan" => {
                let kind_str = parts.next().unwrap_or("unit");
                match (
                    kind_str.parse::<TestKind>(),
                    open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)),
                ) {
                    (Ok(kind), Ok(ctx)) => match build_and_save_plan(&ctx, kind) {
                        Ok(plan) => {
                            if plan.items.is_empty() {
                                self.push_system(i18n::t(Msg::SessionNoGoals).into());
                            } else {
                                let mut text = String::new();
                                for item in &plan.items {
                                    text.push_str(&format!(
                                        "- [{}] {} -> {}\n",
                                        item.kind.as_str(),
                                        item.gap.symbol.name,
                                        item.target_path.display()
                                    ));
                                }
                                self.push_system(text);
                            }
                        }
                        Err(err) => self.push_system(i18n::tr(
                            Msg::PlanFailed,
                            &[("err", &format!("{err:#}"))],
                        )),
                    },
                    (Err(err), _) => {
                        self.push_system(format!("{}: {err}", i18n::t(Msg::SessionBadKind)))
                    }
                    (_, Err(err)) => {
                        self.push_system(i18n::tr(Msg::PlanFailed, &[("err", &format!("{err:#}"))]))
                    }
                }
            }
            "test_propose_plan" => {
                let kind_str = parts.next().unwrap_or("unit");
                match (
                    kind_str.parse::<TestKind>(),
                    open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)),
                ) {
                    (Ok(kind), Ok(ctx)) => match build_plan(&ctx, kind) {
                        Ok(plan) => {
                            let mut body = String::new();
                            for item in &plan.items {
                                body.push_str(&format!(
                                    "- [{}] {} -> {}\n",
                                    item.kind.as_str(),
                                    item.gap.symbol.name,
                                    item.target_path.display()
                                ));
                            }
                            if body.is_empty() {
                                self.push_system(i18n::t(Msg::SessionNoGoals).into());
                            } else {
                                self.plan_stash =
                                    i18n::tr(Msg::ProposePlanPrompt, &[("body", &body)]);
                                self.overlay = Some(Overlay::Plan(PlanOverlay::new(
                                    i18n::tr(Msg::ProposePlanTitle, &[("kind", kind_str)]),
                                    body,
                                )));
                            }
                        }
                        Err(err) => self.push_system(i18n::tr(
                            Msg::PlanFailed,
                            &[("err", &format!("{err:#}"))],
                        )),
                    },
                    (Err(err), _) => {
                        self.push_system(format!("{}: {err}", i18n::t(Msg::SessionBadKind)))
                    }
                    (_, Err(err)) => {
                        self.push_system(i18n::tr(Msg::PlanFailed, &[("err", &format!("{err:#}"))]))
                    }
                }
            }
            "run" => {
                let prompt = cmd.strip_prefix("run").unwrap_or("").trim();
                if prompt.is_empty() {
                    self.push_system(i18n::t(Msg::SessionUsageRun).into());
                } else {
                    self.transcript.push("you", prompt.to_string());
                    self.start_agent(prompt.to_string());
                }
            }
            "grep" => {
                let pattern = cmd.strip_prefix("grep").unwrap_or("").trim();
                if pattern.is_empty() {
                    self.push_system(i18n::t(Msg::UsageGrep).into());
                } else {
                    match open_context(&self.path, true, false, true, None, Some(self.mode)) {
                        Ok(ctx) => {
                            let args = serde_json::json!({"pattern": pattern});
                            match haratsan_agent::tools::default_registry(&ctx)
                                .get("grep")
                                .map(|t| t.execute(&ctx, &args))
                            {
                                Some(Ok(out)) => self.push_system(out),
                                Some(Err(e)) => self.push_system(i18n::tr(
                                    Msg::GrepFailed,
                                    &[("err", &format!("{e:#}"))],
                                )),
                                None => self
                                    .push_system(i18n::tr(Msg::ToolMissing, &[("name", "grep")])),
                            }
                        }
                        Err(e) => self
                            .push_system(i18n::tr(Msg::GrepFailed, &[("err", &format!("{e:#}"))])),
                    }
                }
            }
            "symbol" => {
                let name = cmd.strip_prefix("symbol").unwrap_or("").trim();
                if name.is_empty() {
                    self.push_system(i18n::t(Msg::UsageSymbol).into());
                } else {
                    self.run_analysis_tool("find_symbol", serde_json::json!({"name": name}));
                }
            }
            "refs" => {
                let name = cmd.strip_prefix("refs").unwrap_or("").trim();
                if name.is_empty() {
                    self.push_system(i18n::t(Msg::UsageRefs).into());
                } else {
                    self.run_analysis_tool("find_references", serde_json::json!({"name": name}));
                }
            }
            "search" => {
                let q = cmd.strip_prefix("search").unwrap_or("").trim();
                if q.is_empty() {
                    self.push_system(i18n::t(Msg::UsageSearch).into());
                } else {
                    self.run_analysis_tool("semantic_search", serde_json::json!({"query": q}));
                }
            }
            "index" => {
                let sub = parts.next().unwrap_or("status");
                match sub {
                    "rebuild" => {
                        let cfg = Config::load().unwrap_or_default();
                        match haratsan_analysis::index_service::IndexService::rebuild(
                            &self.path,
                            &cfg.analysis,
                            Some(&cfg.llm),
                            None,
                        ) {
                            Ok(st) => {
                                let n = st.chunk_count;
                                if let Ok(profile) = haratsan_lang::discover::discover(&self.path) {
                                    let _ = haratsan_lang::index::rebuild_index(&profile);
                                }
                                self.push_system(i18n::tr(
                                    Msg::IndexRebuilt,
                                    &[("n", &n.to_string())],
                                ));
                            }
                            Err(e) => self.push_system(i18n::tr(
                                Msg::IndexRebuildFailed,
                                &[("err", &format!("{e:#}"))],
                            )),
                        }
                    }
                    _ => {
                        self.run_analysis_tool("index_status", serde_json::json!({"ensure": true}))
                    }
                }
            }
            "map" => self.run_analysis_tool("project_map", serde_json::json!({})),
            "list_files" => self.run_analysis_tool("project_map", serde_json::json!({"depth": 5})),
            "show_file" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageShowFile).into());
                } else {
                    self.run_local_tool("show_file", serde_json::json!({"path": path}));
                }
            }
            "modify_file" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageModifyFile).into());
                } else {
                    let rest: String = parts.collect::<Vec<_>>().join(" ");
                    if rest.is_empty() {
                        self.run_write_tool("modify_file", serde_json::json!({"path": path}));
                    } else {
                        self.run_write_tool(
                            "modify_file",
                            serde_json::json!({"path": path, "new": rest}),
                        );
                    }
                }
            }
            "convert" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageConvert).into());
                } else {
                    let to = parts.next().unwrap_or("txt");
                    self.run_local_tool(
                        "convert_document",
                        serde_json::json!({"path": path, "to": to}),
                    );
                }
            }
            "move_file" => {
                let from = parts.next().unwrap_or("");
                let to = parts.next().unwrap_or("");
                if from.is_empty() || to.is_empty() {
                    self.push_system(i18n::t(Msg::UsageMoveFile).into());
                } else {
                    self.run_write_tool("move_file", serde_json::json!({"from": from, "to": to}));
                }
            }
            "delete_file" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageDeleteFile).into());
                } else {
                    self.run_write_tool("delete_file", serde_json::json!({"path": path}));
                }
            }
            "create_directory" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageCreateDirectory).into());
                } else {
                    self.run_write_tool("create_directory", serde_json::json!({"path": path}));
                }
            }
            "move_directory" => {
                let from = parts.next().unwrap_or("");
                let to = parts.next().unwrap_or("");
                if from.is_empty() || to.is_empty() {
                    self.push_system(i18n::t(Msg::UsageMoveDirectory).into());
                } else {
                    self.run_write_tool(
                        "move_directory",
                        serde_json::json!({"from": from, "to": to}),
                    );
                }
            }
            "delete_directory" => {
                let path = parts.next().unwrap_or("");
                if path.is_empty() {
                    self.push_system(i18n::t(Msg::UsageDeleteDirectory).into());
                } else {
                    self.run_write_tool("delete_directory", serde_json::json!({"path": path}));
                }
            }
            "manual" => self.overlay = Some(Overlay::Manual(ManualOverlay::new())),
            "recent" => {
                self.overlay = Some(Overlay::Recent(SessionListOverlay::new(Some(
                    self.path.clone(),
                ))))
            }
            "tab" => return SessionAction::NewSessionTab,
            "session" => {
                let arg = parts.next().unwrap_or("");
                match arg {
                    "" => {
                        self.overlay = Some(Overlay::ChatSessions(ChatSessionsOverlay::new(
                            self.path.clone(),
                        )));
                    }
                    "new" => self.switch_chat_session(None),
                    id => match session_store::resolve_id(id) {
                        Ok(id) => self.switch_chat_session(Some(id)),
                        Err(e) => self.push_system(i18n::tr(
                            Msg::SessionCmdError,
                            &[("err", &format!("{e:#}"))],
                        )),
                    },
                }
            }
            "prune" => {
                let arg = parts.next().unwrap_or("");
                let spec = match arg {
                    "" | "help" => {
                        self.push_system(i18n::t(Msg::PruneUsage).into());
                        return SessionAction::None;
                    }
                    "all" => PruneSpec::All,
                    "-w" => PruneSpec::Workspace(self.path.clone()),
                    "-o" => {
                        let days = parts
                            .next()
                            .and_then(|s| s.parse::<u64>().ok())
                            .unwrap_or(30);
                        PruneSpec::OlderThanDays(days)
                    }
                    id => PruneSpec::Id(id.to_string()),
                };
                match session_store::prune(spec) {
                    Ok(n) => {
                        self.push_system(i18n::tr(Msg::PruneDone, &[("n", &n.to_string())]));

                        if !self.session_id.is_empty()
                            && session_store::read_meta(&self.session_id).is_err()
                        {
                            self.switch_chat_session(None);
                        }
                    }
                    Err(e) => {
                        self.push_system(i18n::tr(Msg::PruneError, &[("err", &format!("{e:#}"))]))
                    }
                }
            }
            "redo" => {
                let force = parts.next() == Some("force");
                match open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)) {
                    Ok(ctx) => match ctx.checkpoints.redo(force) {
                        Ok(restored) => self.push_system(i18n::tr(
                            Msg::RedoDone,
                            &[
                                ("turns", &restored.turns.len().to_string()),
                                ("written", &restored.written.len().to_string()),
                                ("removed", &restored.removed.len().to_string()),
                            ],
                        )),
                        Err(haratsan_agent::RestoreError::Nothing) => {
                            self.push_system(i18n::t(Msg::RedoNothing).into())
                        }
                        Err(err) => self.push_system(format!("{err}")),
                    },
                    Err(e) => self.push_system(i18n::tr(
                        Msg::ToolFailed,
                        &[("name", "redo"), ("err", &format!("{e:#}"))],
                    )),
                }
            }
            "security" => match parts.next() {
                Some("sarif") => self.export_security("sarif"),
                Some("github") => self.export_security("github"),
                Some("deep") => {
                    self.overlay = Some(Overlay::Security(SecurityOverlay::scan(&self.path, true)));
                }
                _ => {
                    self.overlay =
                        Some(Overlay::Security(SecurityOverlay::scan(&self.path, false)));
                }
            },
            "test_dashboard" => {
                let kind_str = parts.next().unwrap_or("all");
                let kind = kind_str.parse::<TestKind>().unwrap_or(TestKind::All);
                if self.mode != AgentMode::Tests {
                    self.mode = AgentMode::Tests;
                    self.push_system(i18n::tr(
                        Msg::ModeSwitched,
                        &[("mode", AgentMode::Tests.as_str())],
                    ));
                }
                self.overlay = Some(Overlay::Tests(TestsOverlay::open(&self.path, kind)));
            }
            "model" => {
                let filter = cmd.strip_prefix("model").unwrap_or("").trim();
                self.open_model_overlay(if filter.is_empty() {
                    None
                } else {
                    Some(filter)
                });
            }
            "wiki" => {
                let rest = cmd.strip_prefix("wiki").unwrap_or("").trim();
                if rest.is_empty() || rest == "ui" || rest == "status" {
                    if rest == "status" {
                        self.handle_wiki_slash("status");
                    }
                    self.overlay = Some(Overlay::Wiki(WikiOverlay::from_root(&self.path)));
                } else {
                    self.handle_wiki_slash(rest);
                }
            }
            "pending" => {
                let sub = parts.next().unwrap_or("list");
                match sub {
                    "list" | "" => {
                        if self.pending_prompts.is_empty() {
                            self.push_system(i18n::t(Msg::PendingEmpty).into());
                        } else {
                            let mut s = format!("{}\n", i18n::t(Msg::PendingHeader));
                            for (i, p) in self.pending_prompts.iter().enumerate() {
                                s.push_str(&i18n::tr(
                                    Msg::PendingItemLine,
                                    &[
                                        ("i", &(i + 1).to_string()),
                                        ("text", &p.chars().take(100).collect::<String>()),
                                    ],
                                ));
                            }
                            self.push_system(s);
                        }
                    }
                    "delete" => {
                        let n: usize = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
                        if n == 0 || n > self.pending_prompts.len() {
                            self.push_system(i18n::tr(
                                Msg::PendingNotFound,
                                &[("n", &n.to_string())],
                            ));
                        } else {
                            let mut rest = self.pending_prompts.drain(..).collect::<Vec<_>>();
                            rest.remove(n - 1);
                            self.pending_prompts = rest.into();
                            self.push_system(i18n::tr(
                                Msg::PendingDeleted,
                                &[("n", &n.to_string())],
                            ));
                        }
                    }
                    "clear" => {
                        self.pending_prompts.clear();
                        self.push_system(i18n::t(Msg::PendingCleared).into());
                    }
                    other => self.push_system(i18n::tr(Msg::UsagePending, &[("sub", other)])),
                }
            }
            "version" => match run_self_cli(&["version"]) {
                Ok(out) => self.push_system(out),
                Err(err) => self.push_system(i18n::tr(Msg::VersionCheckFailed, &[("err", &err)])),
            },
            "update" => {
                let mut args = vec!["update"];
                match parts.next() {
                    Some("check") => args.push("--check"),
                    Some("force") => args.push("--force"),
                    Some(other) => {
                        self.push_system(format!("/update: unknown arg `{other}` (check|force)"));
                        return SessionAction::None;
                    }
                    None => {}
                }
                match run_self_cli(&args) {
                    Ok(out) => self.push_system(out),
                    Err(err) => {
                        self.push_system(i18n::tr(Msg::VersionUpdateFailed, &[("err", &err)]))
                    }
                }
            }
            "plan_mode" => {
                let arg = parts.next();
                match arg {
                    Some("on") => {
                        self.plan_mode = true;
                        self.push_system(i18n::t(Msg::PlanModeOn).into());
                    }
                    Some("off") => {
                        self.plan_mode = false;
                        self.push_system(i18n::t(Msg::PlanModeOff).into());
                    }
                    Some("approve") => {
                        self.plan_mode = false;
                        self.push_system(i18n::t(Msg::PlanApproved).into());
                    }
                    Some("reject") => {
                        self.push_system(i18n::t(Msg::PlanRejected).into());
                    }
                    None | Some("toggle") => {
                        self.plan_mode = !self.plan_mode;
                        let state = if self.plan_mode {
                            i18n::t(Msg::StateOn)
                        } else {
                            i18n::t(Msg::StateOff)
                        };
                        self.push_system(i18n::tr(Msg::PlanModeToggle, &[("state", state)]));
                    }
                    Some(other) => {
                        self.push_system(i18n::tr(Msg::PlanModeUnknownArg, &[("arg", other)]))
                    }
                }
            }
            other => {
                match open_context(
                    &self.path,
                    self.dry_run,
                    false,
                    true,
                    if self.model.is_empty() {
                        None
                    } else {
                        Some(self.model.as_str())
                    },
                    Some(self.mode),
                ) {
                    Ok(mut ctx) => {
                        ctx.plan.set_enabled(self.plan_mode);
                        match haratsan_commands::handle(&mut ctx, cmd) {
                            Ok(Some(out)) => {
                                self.plan_mode = ctx.plan.enabled();
                                if other == "doctor"
                                    || (other == "test_ui"
                                        && cmd.split_whitespace().nth(1) == Some("doctor"))
                                {
                                    self.push_system_expanded(out);
                                } else {
                                    self.push_system(out);
                                }
                            }
                            Ok(None) => self.push_system(format!(
                                "/{other}: {}",
                                i18n::t(Msg::SessionUnknownCmd)
                            )),
                            Err(e) => self.push_system(format!("{e:#}")),
                        }
                    }
                    Err(e) => self.push_system(format!("{e:#}")),
                }
            }
        }
        SessionAction::None
    }

    fn handle_wiki_slash(&mut self, rest: &str) {
        let mut parts = rest.split_whitespace();
        let sub = parts.next().unwrap_or("").to_string();
        let arg = parts.collect::<Vec<_>>().join(" ");
        let root = self.path.clone();
        match sub.as_str() {
            "" | "help" => {
                self.push_system(i18n::t(Msg::WikiHelpUsage).into());
            }
            "status" => match haratsan_wiki::load_source(&root) {
                Ok(Some(src)) => {
                    let n = haratsan_wiki::load_index(&root)
                        .map(|i| i.pages.len())
                        .unwrap_or(0);
                    let sc = haratsan_wiki::load_scenarios(&root)
                        .map(|s| s.scenarios.len())
                        .unwrap_or(0);
                    self.push_system(i18n::tr(
                        Msg::WikiStatusLine,
                        &[
                            ("kind", &format!("{:?}", src.kind)),
                            ("pages", &n.to_string()),
                            ("scenarios", &sc.to_string()),
                            ("url", &format!("{:?}", src.url)),
                            ("path", &format!("{:?}", src.path)),
                        ],
                    ));
                }
                Ok(None) => self.push_system(i18n::t(Msg::WikiNoCache).into()),
                Err(e) => self.push_system(i18n::tr(
                    Msg::WikiStatusError,
                    &[("err", &format!("{e:#}"))],
                )),
            },
            "sync" | "run" => {
                if arg.is_empty() {
                    self.push_system(i18n::tr(Msg::WikiNeedsArg, &[("sub", &sub)]));
                    return;
                }
                if self.wiki_rx.is_some() {
                    self.push_system(i18n::t(Msg::WikiAlreadyRunning).into());
                    return;
                }
                let do_run = sub == "run";
                let (url, path) = if arg.starts_with("http://") || arg.starts_with("https://") {
                    (Some(arg), None)
                } else {
                    (None, Some(std::path::PathBuf::from(arg)))
                };
                self.push_system(i18n::tr(Msg::WikiWorking, &[("sub", &sub)]));
                self.status = i18n::tr(Msg::WikiWorking, &[("sub", &sub)]);
                let (tx, rx) = mpsc::channel();
                self.wiki_rx = Some(rx);
                let label = sub.clone();
                thread::spawn(move || {
                    let sync_res = haratsan_wiki::sync(
                        &root,
                        haratsan_wiki::SyncOpts {
                            url,
                            path,
                            max_pages: 500,
                        },
                    );
                    let msg = match sync_res {
                        Ok(sync) => {
                            let analyze_res = haratsan_wiki::analyze(&root, None);
                            let sc_n = analyze_res
                                .as_ref()
                                .map(|(_, s)| s.scenarios.len())
                                .unwrap_or(0);
                            let extra = if do_run {
                                match analyze_res {
                                    Ok(_) => {
                                        let items =
                                            haratsan_wiki::plan_items_from_wiki(&root, None, 20)
                                                .unwrap_or_default();
                                        i18n::tr(
                                            Msg::WikiExtraPlanItems,
                                            &[("n", &items.len().to_string())],
                                        )
                                    }
                                    Err(e) => i18n::tr(
                                        Msg::WikiExtraAnalyzeError,
                                        &[("err", &format!("{e:#}"))],
                                    ),
                                }
                            } else if let Err(e) = analyze_res {
                                i18n::tr(Msg::WikiExtraAnalyzeError, &[("err", &format!("{e:#}"))])
                            } else {
                                i18n::tr(Msg::WikiExtraScenarios, &[("n", &sc_n.to_string())])
                            };
                            i18n::tr(
                                Msg::WikiOpOk,
                                &[
                                    ("sub", &label),
                                    ("kind", &format!("{:?}", sync.source.kind)),
                                    ("pages", &sync.index.pages.len().to_string()),
                                    ("extra", &extra),
                                ],
                            )
                        }
                        Err(e) => i18n::tr(
                            Msg::WikiOpFailed,
                            &[("sub", &label), ("err", &format!("{e:#}"))],
                        ),
                    };
                    let _ = tx.send(msg);
                });
            }
            "drift" => match haratsan_wiki::detect_drift(&root) {
                Ok(report) => {
                    let mut text = format!("{}\n", i18n::t(Msg::WikiDriftHeader));
                    text.push_str(&report.render());
                    self.push_system(text);
                }
                Err(e) => self.push_system(i18n::tr(
                    Msg::WikiStatusError,
                    &[("err", &format!("{e:#}"))],
                )),
            },
            "update" => {
                if self.wiki_rx.is_some() {
                    self.push_system(i18n::t(Msg::WikiAlreadyRunning).into());
                    return;
                }
                if !self.require_model() {
                    return;
                }
                self.push_system(i18n::t(Msg::WikiUpdateWorking).into());
                self.status = i18n::t(Msg::WikiUpdateWorking).into();
                let (tx, rx) = mpsc::channel();
                self.wiki_rx = Some(rx);
                let model = self.model.clone();
                thread::spawn(move || {
                    let msg = match open_context(&root, false, false, true, Some(&model), None) {
                        Ok(ctx) => {
                            match haratsan_wiki::update_wiki_from_diff(&root, ctx.llm.as_ref()) {
                                Ok(s) => s,
                                Err(e) => i18n::tr(
                                    Msg::WikiOpFailed,
                                    &[("sub", "update"), ("err", &format!("{e:#}"))],
                                ),
                            }
                        }
                        Err(e) => i18n::tr(
                            Msg::WikiOpFailed,
                            &[("sub", "update"), ("err", &format!("{e:#}"))],
                        ),
                    };
                    let _ = tx.send(msg);
                });
            }
            "analyze" => {
                if self.wiki_rx.is_some() {
                    self.push_system(i18n::t(Msg::WikiAlreadyRunning).into());
                    return;
                }
                self.push_system(i18n::t(Msg::WikiAnalyzeWorking).into());
                self.status = i18n::t(Msg::WikiAnalyzeWorking).into();
                let (tx, rx) = mpsc::channel();
                self.wiki_rx = Some(rx);
                thread::spawn(move || {
                    let msg = match haratsan_wiki::analyze(&root, None) {
                        Ok((a, s)) => i18n::tr(
                            Msg::WikiAnalyzeOkTui,
                            &[
                                ("versions", &a.versions.len().to_string()),
                                ("scenarios", &s.scenarios.len().to_string()),
                                ("hubs", &a.hub_pages.len().to_string()),
                                ("edges", &a.graph_edges.len().to_string()),
                            ],
                        ),
                        Err(e) => i18n::tr(Msg::WikiAnalyzeFailed, &[("err", &format!("{e:#}"))]),
                    };
                    let _ = tx.send(msg);
                });
            }
            other => self.push_system(i18n::tr(Msg::WikiUnknownSub, &[("sub", other)])),
        }
    }

    fn switch_chat_session(&mut self, id: Option<String>) {
        if self.job.is_some() {
            self.push_system(i18n::t(Msg::SessionBusyNoSwitch).into());
            return;
        }
        let loaded = match id {
            Some(id) => session_store::resolve_id(&id).and_then(|id| {
                let (meta, session) = session_store::load(&id)?;
                session_store::set_active(&self.path, &meta.id)?;
                Ok((meta, session))
            }),
            None => session_store::create(&self.path),
        };
        match loaded {
            Ok((meta, session)) => {
                self.session_id = meta.id.clone();
                self.prompt.clear();
                self.transcript.clear();
                self.hydrate_from_session(&session);
                self.attach_remote();
                self.status = format!(
                    "{}{}",
                    &meta.id[..meta.id.len().min(8)],
                    i18n::t(Msg::SessionSwitched)
                );
                self.status_error = false;
                self.update_ghost();
            }
            Err(e) => {
                self.push_system(i18n::tr(
                    Msg::SessionSwitchFailed,
                    &[("err", &format!("{e:#}"))],
                ));
                self.status_error = true;
            }
        }
    }

    fn require_model(&mut self) -> bool {
        if self.model.trim().is_empty() {
            self.push_system(i18n::t(Msg::ModelSelectHint).into());
            self.status = i18n::t(Msg::ModelSelectHint).into();
            self.status_error = true;
            self.open_model_overlay(None);
            false
        } else {
            true
        }
    }

    fn run_analysis_tool(&mut self, name: &str, args: serde_json::Value) {
        if !self.require_model() {
            return;
        }
        self.run_local_tool(name, args);
    }

    fn run_local_tool(&mut self, name: &str, args: serde_json::Value) {
        self.run_tool(name, args, true);
    }

    fn run_write_tool(&mut self, name: &str, args: serde_json::Value) {
        self.run_tool(name, args, self.dry_run);
    }

    fn run_tool(&mut self, name: &str, args: serde_json::Value, dry_run: bool) {
        let model = self.model.clone();
        let model_opt = if model.trim().is_empty() {
            None
        } else {
            Some(model.as_str())
        };
        match open_context(&self.path, dry_run, false, true, model_opt, Some(self.mode)) {
            Ok(ctx) => match haratsan_agent::tools::default_registry(&ctx)
                .get(name)
                .map(|t| t.execute(&ctx, &args))
            {
                Some(Ok(out)) => {
                    let preview = if out.len() > 4000 {
                        format!("{}...", &out[..4000])
                    } else {
                        out
                    };
                    self.push_system(preview);
                }
                Some(Err(e)) => self.push_system(i18n::tr(
                    Msg::ToolFailed,
                    &[("name", name), ("err", &format!("{e:#}"))],
                )),
                None => self.push_system(i18n::tr(Msg::ToolMissing, &[("name", name)])),
            },
            Err(e) => self.push_system(i18n::tr(
                Msg::ToolFailed,
                &[("name", name), ("err", &format!("{e:#}"))],
            )),
        }
    }

    fn start_agent(&mut self, prompt: String) {
        if !self.require_model() {
            return;
        }
        if self.job.is_some() {
            self.enqueue_pending(prompt);
            return;
        }
        if let Some(client) = self.server.clone() {
            let after = client.session(&self.session_id).map(|v| v.seq).unwrap_or(0);
            let req = haratsan_server::PromptReq {
                prompt: prompt.clone(),
                model: Some(self.model.clone()),
                mode: Some(self.mode),
                plan_mode: self.plan_mode,
                perm_mode: self.perm_mode,
                dry_run: self.dry_run,
            };
            self.job = Some(spawn_remote_job(SpawnRemoteArgs {
                client,
                session_id: self.session_id.clone(),
                after,
                prompt: Some(req),
            }));
        } else {
            self.job = Some(spawn_agent_job(SpawnAgentArgs {
                path: self.path.clone(),
                model: self.model.clone(),
                mode: self.mode,
                plan_mode: self.plan_mode,
                perm_mode: self.perm_mode,
                dry_run: self.dry_run,
                session_id: self.session_id.clone(),
                prompt,
            }));
        }
        self.streaming_idx = None;
        self.activity_label.clear();
        self.activity_thinking = true;
        self.status = i18n::t(Msg::SessionRunning).into();
        self.status_error = false;
    }

    fn push_system(&mut self, text: String) {
        self.transcript.push("system", text);
    }

    fn push_system_expanded(&mut self, text: String) {
        self.transcript.push_expanded("system", text);
    }

    fn handle_mic(&mut self, arg: Option<&str>) {
        match arg {
            None | Some("status") => {
                if !haratsan_mic::runtime_ready() {
                    self.ensure_mic_runtime(false);
                }
                self.push_mic_status();
            }
            Some("on") => {
                if self.mic.is_some() {
                    self.push_system(i18n::t(Msg::MicOn).into());
                } else {
                    self.start_mic();
                }
            }
            Some("off") => {
                if self.mic.is_some() {
                    self.stop_mic();
                } else if self.mic_prepare_launch {
                    self.cancel_mic_prepare();
                } else {
                    self.push_system(i18n::t(Msg::MicOff).into());
                }
            }
            Some("devices") => {
                self.overlay = Some(Overlay::Devices(DevicesOverlay::open()));
            }
            Some(_) => self.push_system(i18n::t(Msg::SlashMic).into()),
        }
    }

    fn push_mic_status(&mut self) {
        let snap = self.mic.as_ref().map(|mic| mic.snapshot());
        self.push_system(haratsan_mic::status_report(haratsan_mic::StatusView {
            enabled: self.mic.is_some(),
            preparing: self.mic_prepare_rx.is_some(),
            snapshot: snap.as_ref(),
        }));
    }

    fn start_mic(&mut self) {
        if haratsan_mic::runtime_ready() {
            self.launch_mic();
            if self.mic.is_some() {
                self.push_system(i18n::t(Msg::MicOn).into());
            }
            return;
        }
        self.ensure_mic_runtime(true);
    }

    fn ensure_mic_runtime(&mut self, launch: bool) {
        if self.mic_prepare_rx.is_some() {
            if launch {
                self.mic_prepare_launch = true;
            }
            self.status = i18n::tr(Msg::MicPreparing, &[("item", "...")]);
            self.status_error = false;
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.mic_prepare_rx = Some(rx);
        self.mic_prepare_launch = launch;
        self.mic_prepare_line = i18n::t(Msg::MicPrepareStart).to_string();
        self.status = self.mic_prepare_line.clone();
        self.status_error = false;
        self.push_system(self.mic_prepare_line.clone());
        thread::spawn(move || {
            let report = haratsan_mic::prepare_runtime(|progress| {
                let _ = tx.send(MicPrepareMsg::Progress(progress));
            });
            let _ = tx.send(MicPrepareMsg::Done(report));
        });
    }

    fn cancel_mic_prepare(&mut self) {
        self.mic_prepare_launch = false;
        self.mic_prepare_line.clear();
        self.push_system(i18n::t(Msg::MicOff).into());
        if self.job.is_none() {
            self.status = i18n::t(Msg::StatusIdle).into();
            self.status_error = false;
        }
    }

    fn poll_mic_prepare(&mut self) {
        let mut finished: Option<haratsan_mic::PrepareReport> = None;
        let mut disconnected = false;
        let mut progress_items = Vec::new();
        if let Some(rx) = &self.mic_prepare_rx {
            loop {
                match rx.try_recv() {
                    Ok(MicPrepareMsg::Progress(progress)) => progress_items.push(progress),
                    Ok(MicPrepareMsg::Done(report)) => {
                        finished = Some(report);
                        break;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        } else {
            return;
        }
        for progress in progress_items {
            let line = mic_prepare_line(&progress);
            if matches!(progress, haratsan_mic::PrepareProgress::Stage { .. }) {
                self.push_system(line.clone());
            }
            self.mic_prepare_line = line.clone();
            self.status = line;
            self.status_error = false;
        }
        if disconnected {
            self.mic_prepare_rx = None;
            self.mic_prepare_line.clear();
            if self.mic_prepare_launch {
                self.mic_prepare_launch = false;
                self.push_system(i18n::tr(
                    Msg::MicPrepareFailed,
                    &[("err", i18n::t(Msg::SessionThreadExit))],
                ));
                self.status_error = true;
            }
            return;
        }
        let Some(report) = finished else {
            return;
        };
        self.mic_prepare_rx = None;
        let launch = self.mic_prepare_launch;
        self.mic_prepare_launch = false;
        self.mic_prepare_line.clear();
        for note in report.notes {
            self.push_system(note);
        }
        if !launch {
            self.push_mic_status();
            if self.job.is_none() && self.mic.is_none() {
                self.status = i18n::t(Msg::StatusIdle).into();
                self.status_error = false;
            }
            return;
        }
        self.push_system(i18n::t(Msg::MicPrepareDone).into());
        self.launch_mic();
        if self.mic.is_some() {
            self.push_system(i18n::t(Msg::MicOn).into());
        }
    }

    fn launch_mic(&mut self) {
        if !haratsan_mic::runtime_ready() {
            self.push_system(i18n::tr(
                Msg::MicPrepareFailed,
                &[("err", i18n::t(Msg::MicRuntimeMissing))],
            ));
            self.status_error = true;
            return;
        }
        self.mic = Some(haratsan_mic::MicHandle::start());
        if self.job.is_none() {
            self.status = i18n::t(Msg::StatusIdle).into();
            self.status_error = false;
        }
    }

    fn halt_mic(&mut self) {
        self.mic_prepare_launch = false;
        if let Some(mut mic) = self.mic.take() {
            mic.stop();
        }
        self.mic_partial.clear();
    }

    fn stop_mic(&mut self) {
        self.halt_mic();
        self.push_system(i18n::t(Msg::MicOff).into());
        if self.job.is_none() {
            self.status = i18n::t(Msg::StatusIdle).into();
            self.status_error = false;
        }
    }

    fn poll_mic(&mut self) {
        let events = match &self.mic {
            Some(mic) => mic.poll(),
            None => return,
        };
        for event in events {
            match event {
                haratsan_mic::MicEvent::Partial(text) => {
                    self.mic_partial = text;
                }
                haratsan_mic::MicEvent::Heard(text) => {
                    self.mic_partial.clear();
                    let action = self.dispatch_spoken(text);
                    if !matches!(action, SessionAction::None) {
                        self.mic_action = action;
                    }
                }
                haratsan_mic::MicEvent::Status { state } => {
                    if !matches!(state, haratsan_mic::MicState::Listen) {
                        self.mic_partial.clear();
                    }
                }
                haratsan_mic::MicEvent::Error(err) => {
                    self.status = err.clone();
                    self.status_error = true;
                    self.push_system(err);
                    let listening = self
                        .mic
                        .as_ref()
                        .is_some_and(|mic| mic.snapshot().listening);
                    if !listening {
                        self.halt_mic();
                        self.push_system(i18n::t(Msg::MicOff).into());
                    }
                }
            }
        }
    }

    fn dispatch_spoken(&mut self, text: String) -> SessionAction {
        let text = text.trim().to_string();
        if text.is_empty()
            || self.pending_perm.is_some()
            || self.pending_askpass.is_some()
            || self.overlay.is_some()
        {
            return SessionAction::None;
        }
        if let Some(cmd) = text.strip_prefix('/') {
            return self.handle_slash(cmd);
        }
        if text.starts_with('!') {
            return self.run_bang_shell(text.trim_start_matches('!').trim());
        }
        if let Some(cmd) = haratsan_commands::resolve_nl(&text) {
            return self.handle_slash(&cmd);
        }
        let prompt = self.expand_attachments(&text);
        self.transcript.push("you", text);
        if let Some(job) = &self.job {
            if let Ok(mut q) = job.steer.lock() {
                q.push_back(prompt);
            }
            self.push_system(i18n::t(Msg::PendingSteered).into());
        } else {
            self.start_agent(prompt);
        }
        SessionAction::None
    }

    fn expand_attachments(&self, text: &str) -> String {
        let specs = extract_at_specs(text);
        let mut prompt = text.to_string();
        if specs.is_empty() {
            return prompt;
        }
        prompt.push_str("\n\n# Attached files\n");
        let symbols = self
            .at_index
            .as_ref()
            .map(|(_, idx)| idx.symbols.as_slice())
            .unwrap_or(&[]);
        for spec in &specs {
            if let Some((path, body)) = read_attach_snippet_with_symbols(&self.path, spec, symbols)
            {
                prompt.push_str(&format!("\n## {path}\n```\n{body}\n```\n"));
            }
        }
        prompt
    }

    fn spawn_update_check(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        thread::spawn(move || {
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            let out = Command::new(exe).args(["version", "--cached"]).output();
            let Ok(out) = out else {
                return;
            };
            if !out.status.success() {
                return;
            }
            let cache = haratsan_core::config::haratsan_home().join("update-check.json");
            let Ok(text) = std::fs::read_to_string(cache) else {
                return;
            };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
                return;
            };
            let Some(status) = v.get("status") else {
                return;
            };
            if status.get("update_available").and_then(|x| x.as_bool()) != Some(true) {
                return;
            }
            let latest = status.get("latest").and_then(|x| x.as_str()).unwrap_or("?");
            let current = status
                .get("current")
                .and_then(|x| x.as_str())
                .unwrap_or("?");
            let msg = format!(
                "{}\n{}",
                i18n::tr(
                    Msg::VersionUpdateAvailable,
                    &[("latest", latest), ("current", current)],
                ),
                i18n::t(Msg::VersionUpdateHint),
            );
            let _ = tx.send(msg);
        });
    }

    fn help_text() -> String {
        let mut out = String::from(i18n::t(Msg::SessionHelp));
        out.push('\n');
        for cmd in SLASH_CMDS {
            out.push_str(&format!("  /{cmd:<14} {}\n", slash_desc(cmd)));
        }
        out.push_str("  !command         shell, output in transcript\n");
        out
    }

    fn run_bang_shell(&mut self, command: &str) -> SessionAction {
        if command.is_empty() {
            self.push_system(i18n::t(Msg::UsageBangShell).into());
            return SessionAction::None;
        }
        if self.dry_run {
            self.push_system(i18n::t(Msg::BangShellDryRun).into());
            return SessionAction::None;
        }
        if matches!(
            self.perm_mode,
            Some(PermissionMode::DenyWrites | PermissionMode::DryRun)
        ) {
            self.push_system(i18n::t(Msg::BangShellDenied).into());
            return SessionAction::None;
        }
        if self.shell_rx.is_some() {
            self.push_system(i18n::t(Msg::BangShellBusy).into());
            return SessionAction::None;
        }
        self.transcript.push("you", format!("!{command}"));
        self.status = i18n::t(Msg::BangShellRunning).into();
        self.status_error = false;
        let (tx, rx) = mpsc::channel();
        self.shell_rx = Some(rx);
        let root = self.path.clone();
        let command = command.to_string();
        thread::spawn(move || {
            let msg = match haratsan_shell::run_shell(&root, &command, ".", 60) {
                Ok(out) => {
                    let mut text = format!("$ {command}\n");
                    if !out.stdout.is_empty() {
                        text.push_str(&out.stdout);
                    }
                    if !out.stderr.is_empty() {
                        if !text.ends_with('\n') {
                            text.push('\n');
                        }
                        text.push_str(&out.stderr);
                    }
                    if !out.status.success() {
                        text.push_str(&format!("\nexit {}", out.status));
                    }
                    text
                }
                Err(e) => format!("!shell: {e:#}"),
            };
            let _ = tx.send(msg);
        });
        SessionAction::None
    }

    fn start_btw(&mut self, question: &str) {
        if question.is_empty() {
            self.push_system(i18n::t(Msg::UsageBtw).into());
            return;
        }
        if !self.require_model() {
            return;
        }
        if self.btw_rx.is_some() {
            self.push_system(i18n::t(Msg::BtwBusy).into());
            return;
        }
        self.status = i18n::t(Msg::BtwWorking).into();
        self.status_error = false;
        let (tx, rx) = mpsc::channel();
        self.btw_rx = Some(rx);
        let path = self.path.clone();
        let model = self.model.clone();
        let session_id = self.session_id.clone();
        let question = question.to_string();
        thread::spawn(move || {
            let result = (|| {
                let ctx = open_context(&path, false, false, true, Some(&model), None)
                    .map_err(|e| format!("{e:#}"))?;
                let mut messages = vec![ChatMessage::system(
                    "Answer the user's side question using the conversation context. Do not call tools. Do not modify files. Be concise.",
                )];
                if !session_id.is_empty() {
                    if let Ok((_, session)) = session_store::load(&session_id) {
                        let useful: Vec<ChatMessage> = session
                            .messages
                            .into_iter()
                            .filter(|m| {
                                matches!(m.role.as_str(), "user" | "assistant")
                                    && m.content.as_deref().is_some_and(|c| !c.trim().is_empty())
                            })
                            .collect();
                        let start = useful.len().saturating_sub(16);
                        messages.extend(useful.into_iter().skip(start));
                    }
                }
                messages.push(ChatMessage::user(question));
                let reply = ctx
                    .llm
                    .chat(&messages, &[], None)
                    .map_err(|e| format!("{e:#}"))?;
                Ok(reply
                    .content
                    .unwrap_or_else(|| i18n::t(Msg::SessionEmptyResponse).into()))
            })();
            let _ = tx.send(result);
        });
    }

    fn start_review(&mut self, auto: bool) {
        if !self.require_model() {
            return;
        }
        if self.review_rx.is_some() {
            self.push_system(i18n::t(Msg::ReviewWorking).into());
            return;
        }
        self.status = i18n::t(Msg::ReviewWorking).into();
        self.status_error = false;
        let (tx, rx) = mpsc::channel();
        self.review_rx = Some(rx);
        let path = self.path.clone();
        let model = self.model.clone();
        thread::spawn(move || {
            let result = (|| {
                let ctx = open_context(&path, false, false, true, Some(&model), None)
                    .map_err(|e| format!("{e:#}"))?;
                let args = serde_json::json!({"auto": auto});
                haratsan_agent::tools::default_registry(&ctx)
                    .get("review_diff")
                    .ok_or_else(|| i18n::tr(Msg::ToolMissing, &[("name", "review_diff")]))?
                    .execute(&ctx, &args)
                    .map_err(|e| format!("{e:#}"))
            })();
            let _ = tx.send(result);
        });
    }

    fn restore_checkpoint(&mut self, id: u64, force: bool) {
        match open_context(&self.path, self.dry_run, false, true, None, Some(self.mode)) {
            Ok(ctx) => match ctx.checkpoints.rewind(id, force) {
                Ok(restored) => self.push_system(i18n::tr(
                    Msg::UndoDone,
                    &[
                        ("turns", &restored.turns.len().to_string()),
                        ("written", &restored.written.len().to_string()),
                        ("removed", &restored.removed.len().to_string()),
                    ],
                )),
                Err(haratsan_agent::RestoreError::Nothing) => {
                    self.push_system(i18n::t(Msg::UndoNothing).into())
                }
                Err(err) => self.push_system(format!("{err}")),
            },
            Err(e) => self.push_system(i18n::tr(
                Msg::ToolFailed,
                &[("name", "rewind"), ("err", &format!("{e:#}"))],
            )),
        }
    }

    fn export_security(&mut self, kind: &str) {
        let Ok(profile) = haratsan_lang::discover::discover(&self.path) else {
            self.push_system(i18n::tr(Msg::SecScanFailed, &[("err", "discover")]));
            return;
        };
        let Ok(cfg) = Config::load() else {
            return;
        };
        match haratsan_security::scan_with_config(&profile, &cfg.security, Some(cfg.security.deep))
        {
            Ok(report) => {
                if kind == "github" {
                    let text = haratsan_security::render_github(&report);
                    self.push_system(if text.trim().is_empty() {
                        i18n::t(Msg::SecurityNoFindings).into()
                    } else {
                        text
                    });
                } else {
                    let path = haratsan_core::store::project_path(&self.path, "security.sarif");
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&path, haratsan_security::render_sarif(&report)) {
                        Ok(()) => self.push_system(format!("wrote {}", path.display())),
                        Err(e) => self.push_system(format!("{e:#}")),
                    }
                }
            }
            Err(e) => self.push_system(i18n::tr(Msg::SecScanFailed, &[("err", &format!("{e:#}"))])),
        }
    }

    fn open_find(&mut self, query: &str) {
        let mut state = FindState {
            query: query.to_string(),
            matches: Vec::new(),
            selected: 0,
        };
        state.matches = self.transcript.find_entry_matches(&state.query);
        if let Some(&idx) = state.matches.first() {
            self.transcript.jump_to_entry(idx);
        }
        self.find = Some(state);
    }

    fn refresh_find(&mut self) {
        let Some(find) = self.find.as_mut() else {
            return;
        };
        find.matches = self.transcript.find_entry_matches(&find.query);
        find.selected = 0;
        if let Some(&idx) = find.matches.first() {
            self.transcript.jump_to_entry(idx);
        }
    }

    fn find_step(&mut self, dir: i8) {
        let Some(find) = self.find.as_mut() else {
            return;
        };
        if find.matches.is_empty() {
            return;
        }
        let n = find.matches.len();
        if dir >= 0 {
            find.selected = (find.selected + 1) % n;
        } else {
            find.selected = if find.selected == 0 {
                n - 1
            } else {
                find.selected - 1
            };
        }
        let idx = find.matches[find.selected];
        self.transcript.jump_to_entry(idx);
    }

    fn handle_find_key(&mut self, key: KeyEvent) -> SessionAction {
        match key.code {
            KeyCode::Esc => {
                self.find = None;
            }
            KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.find_step(-1);
            }
            KeyCode::Enter | KeyCode::Down => self.find_step(1),
            KeyCode::Up => self.find_step(-1),
            KeyCode::Backspace => {
                if let Some(find) = self.find.as_mut() {
                    find.query.pop();
                }
                self.refresh_find();
            }
            KeyCode::Char(c)
                if !c.is_control()
                    && !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT) =>
            {
                if let Some(find) = self.find.as_mut() {
                    find.query.push(c);
                }
                self.refresh_find();
            }
            _ => {}
        }
        SessionAction::None
    }

    fn slash_cmd_active(&self) -> bool {
        self.prompt.text.starts_with('/') && !self.prompt.text[1..].contains(' ')
    }

    fn slash_arg_active(&self) -> bool {
        slash_arg_query(&self.prompt.text).is_some()
    }

    fn slash_prefix(&self) -> &str {
        self.prompt.text.strip_prefix('/').unwrap_or("")
    }

    fn slash_filtered(&self) -> Vec<&'static str> {
        let prefix = self.slash_prefix().to_lowercase();
        SLASH_CMDS
            .iter()
            .copied()
            .filter(|c| prefix.is_empty() || c.starts_with(&prefix))
            .collect()
    }

    fn slash_args_filtered_list(&self) -> Vec<(&'static str, &'static str)> {
        match slash_arg_query(&self.prompt.text) {
            Some((cmd, prefix)) => slash_args_filtered(cmd, prefix),
            None => Vec::new(),
        }
    }

    fn slash_selected_arg(&self) -> Option<(&'static str, &'static str)> {
        let (cmd, _) = slash_arg_query(&self.prompt.text)?;
        let cmd = SLASH_CMDS.iter().copied().find(|c| *c == cmd)?;
        let list = self.slash_args_filtered_list();
        let (arg, _) = *list.get(self.slash_selected)?;
        Some((cmd, arg))
    }

    fn update_ghost(&mut self) {
        self.prompt.ghost.clear();
        if self.slash_arg_active() {
            let list = self.slash_args_filtered_list();
            if list.is_empty() {
                self.slash_selected = 0;
                return;
            }
            if self.slash_selected >= list.len() {
                self.slash_selected = list.len() - 1;
            }
            if let Some((cmd, _)) = slash_arg_query(&self.prompt.text) {
                if let Some((arg, _)) = list.get(self.slash_selected) {
                    self.prompt.ghost = format!("/{cmd} {arg}");
                }
            }
            return;
        }
        if !self.slash_cmd_active() {
            return;
        }
        let filtered = self.slash_filtered();
        if filtered.is_empty() {
            self.slash_selected = 0;
            return;
        }
        if self.slash_selected >= filtered.len() {
            self.slash_selected = filtered.len() - 1;
        }
        if let Some(cmd) = filtered.get(self.slash_selected) {
            self.prompt.ghost = format!("/{cmd}");
        }
    }

    fn slash_popup_items(&self) -> Vec<PopupItem> {
        self.slash_filtered()
            .iter()
            .map(|cmd| PopupItem::new(format!("/{cmd}"), slash_desc(cmd)))
            .collect()
    }

    fn slash_arg_popup_items(&self) -> Vec<PopupItem> {
        self.slash_args_filtered_list()
            .iter()
            .map(|(v, d)| PopupItem::new((*v).to_string(), (*d).to_string()))
            .collect()
    }

    pub fn draw(&mut self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        if let Some(overlay) = &self.overlay {
            overlay.draw(frame, area, theme);
            if let Some(req) = &self.pending_perm {
                self.draw_perm_modal(frame, area, theme, req);
            }
            return;
        }

        let narrow = area.width < 60 || area.height < 12;
        let very_narrow = area.width < 40;
        let prompt_lines = if self.find.is_some() {
            1
        } else {
            self.prompt.text.lines().count().max(1) as u16
        };
        let composer_h: u16 = if narrow {
            3
        } else {
            (prompt_lines + 2).clamp(4, 10)
        };
        let status_h: u16 = 2;
        let caption_h = self.stt_caption_lines(area.width).len() as u16;

        let room_above = area
            .height
            .saturating_sub(
                composer_h
                    .saturating_add(status_h)
                    .saturating_add(caption_h),
            )
            .max(2);
        let palette_h = if self.slash_arg_active() {
            let n = self.slash_args_filtered_list().len().max(1);
            let max_h = if very_narrow {
                5
            } else if narrow {
                7
            } else {
                10
            };
            popup_height(n, max_h.min(room_above))
        } else if self.slash_cmd_active() {
            let n = self.slash_filtered().len().max(1);
            let max_h = if very_narrow {
                5
            } else if narrow {
                7
            } else {
                12
            };
            popup_height(n, max_h.min(room_above))
        } else if self.at_needle_open() {
            let n = self.at_files.len().max(1);
            let max_h = if very_narrow {
                4
            } else if narrow {
                6
            } else {
                10
            };
            popup_height(n.min(10), max_h.min(room_above))
        } else {
            0
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(3),
                Constraint::Length(caption_h),
                Constraint::Length(composer_h),
                Constraint::Length(status_h),
            ])
            .split(area);

        let thinking = self.transcript_thinking();
        self.transcript.draw(
            frame,
            chunks[0],
            theme,
            self.streaming_idx,
            thinking.as_deref(),
        );

        if caption_h > 0 {
            let caption = self.stt_caption_lines(area.width);
            let preparing = !self.mic_prepare_line.is_empty();
            let lines: Vec<Line> = caption
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    if preparing {
                        Line::from(Span::styled(format!(" {line}"), theme.accent_style()))
                    } else if i == 0 {
                        let label = i18n::t(Msg::MicHeard);
                        if let Some(rest) = line.strip_prefix(label) {
                            Line::from(vec![
                                Span::styled(format!(" {label}"), theme.accent_style()),
                                Span::styled(rest.to_string(), theme.muted()),
                            ])
                        } else {
                            Line::from(Span::styled(format!(" {line}"), theme.muted()))
                        }
                    } else {
                        Line::from(Span::styled(format!(" {line}"), theme.muted()))
                    }
                })
                .collect();
            frame.render_widget(Paragraph::new(lines).style(theme.base()), chunks[1]);
        }

        let composer_block = Block::default()
            .borders(Borders::TOP)
            .border_style(theme.faint())
            .style(theme.base());
        let composer_inner = composer_block.inner(chunks[2]);
        frame.render_widget(composer_block, chunks[2]);
        let mut composer = if let Some(find) = &self.find {
            let count = if find.query.trim().is_empty() {
                String::new()
            } else if find.matches.is_empty() {
                i18n::t(Msg::FindNoMatch).to_string()
            } else {
                i18n::tr(
                    Msg::FindMatchCount,
                    &[
                        ("i", &(find.selected + 1).to_string()),
                        ("n", &find.matches.len().to_string()),
                    ],
                )
            };
            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!("{}: ", i18n::t(Msg::FindPrompt)),
                    theme.accent_style(),
                ),
                Span::styled(find.query.clone(), theme.base()),
                Span::styled("▋".to_string(), theme.accent_style()),
                Span::styled(format!("  {count}"), theme.muted()),
            ]))
            .style(theme.base())
        } else {
            self.prompt
                .display_lines(theme, composer_inner.width)
                .style(theme.base())
        };
        if self.pending_askpass.is_some() {
            composer = composer.block(Block::default().borders(Borders::NONE).title(Span::styled(
                i18n::t(Msg::AskpassTitle),
                theme.warning_style(),
            )));
        }
        frame.render_widget(composer, composer_inner);

        self.draw_status_bar(frame, chunks[3], theme, area.width);

        if palette_h > 0 {
            let popup_area = place_above(chunks[0], chunks[2].y, palette_h);
            if self.at_needle_open() {
                let items: Vec<PopupItem> = if self.at_files.is_empty() {
                    vec![PopupItem::new(i18n::t(Msg::PopupNoMatches), "")]
                } else {
                    {
                        let symbols = self
                            .at_index
                            .as_ref()
                            .map(|(_, idx)| idx.symbols.as_slice())
                            .unwrap_or(&[]);
                        self.at_files
                            .iter()
                            .map(|f| {
                                let preview = preview_at_candidate(&self.path, f, symbols);
                                let desc = if preview.is_empty() {
                                    i18n::t(Msg::AttachHint).to_string()
                                } else {
                                    preview
                                };
                                PopupItem::new(format!("@{f}"), desc)
                            })
                            .collect()
                    }
                };
                draw_popup(
                    frame,
                    popup_area,
                    theme,
                    &Popup {
                        title: i18n::t(Msg::TitleFiles),
                        items: &items,
                        selected: self.at_selected,
                        show_descriptions: !narrow && !very_narrow,
                    },
                );
            } else if self.slash_arg_active() {
                let items = self.slash_arg_popup_items();
                draw_popup(
                    frame,
                    popup_area,
                    theme,
                    &Popup {
                        title: i18n::t(Msg::TitleSlashArgs),
                        items: &items,
                        selected: self.slash_selected,
                        show_descriptions: !narrow && !very_narrow,
                    },
                );
            } else if self.slash_cmd_active() {
                let items = self.slash_popup_items();
                draw_popup(
                    frame,
                    popup_area,
                    theme,
                    &Popup {
                        title: i18n::t(Msg::TitleCommands),
                        items: &items,
                        selected: self.slash_selected,
                        show_descriptions: !narrow && !very_narrow,
                    },
                );
            }
        }

        if let Some(req) = &self.pending_perm {
            self.draw_perm_modal(frame, area, theme, req);
        }
    }

    fn draw_status_bar(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme, width: u16) {
        let used = self.ctx_used();
        let phase = {
            let b = self.badges();
            if b.is_empty() {
                i18n::t(Msg::StatusIdle).to_string()
            } else {
                b
            }
        };
        let phase_style = if self.job.is_some() {
            theme.accent_style()
        } else if self.pending_perm.is_some() || self.pending_askpass.is_some() {
            theme.warning_style()
        } else {
            theme.muted()
        };
        let mut top = vec![Span::styled(format!(" {phase}"), phase_style)];
        if self.pending_perm.is_some() {
            top.push(Span::styled("   ", theme.faint()));
            top.push(Span::styled(
                i18n::t(Msg::PermWaitYn).to_string(),
                theme.warning_style(),
            ));
        }
        if self.pending_askpass.is_some() {
            top.push(Span::styled("   ", theme.faint()));
            top.push(Span::styled(
                i18n::t(Msg::AskpassHint).trim().to_string(),
                theme.warning_style(),
            ));
        }
        let ctx = i18n::tr(Msg::CtxGauge, &[("used", &used.to_string())]);
        let mut right = Vec::new();
        if let Some(mic) = self.mic_bar_label() {
            right.push(Span::styled(mic, theme.accent_style()));
            right.push(Span::styled("   ", theme.faint()));
        }
        right.push(Span::styled(ctx, theme.faint()));
        right.push(Span::styled(" ", theme.faint()));
        let left_w: usize = top
            .iter()
            .map(|span| str_width(span.content.as_ref()))
            .sum();
        let right_w: usize = right
            .iter()
            .map(|span| str_width(span.content.as_ref()))
            .sum();
        let gap = (width as usize).saturating_sub(left_w.saturating_add(right_w));
        if gap > 0 {
            top.push(Span::styled(" ".repeat(gap), theme.faint()));
        } else {
            top.push(Span::styled("   ", theme.faint()));
        }
        top.extend(right);

        let detail = if self.find.is_some() {
            i18n::t(Msg::FindHint).to_string()
        } else if let Some((done, remaining)) = &self.compact_note {
            i18n::tr(
                Msg::CompactFooter,
                &[("done", done.as_str()), ("remaining", remaining.as_str())],
            )
        } else if self.status.is_empty() {
            i18n::t(Msg::StatusHelpHint).to_string()
        } else {
            truncate_middle(&self.status, width.saturating_sub(2) as usize)
        };
        let detail_style = if self.status_error {
            theme.error_style()
        } else {
            theme.muted()
        };

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(top),
                Line::from(Span::styled(format!(" {detail}"), detail_style)),
            ])
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(theme.faint()),
            )
            .style(theme.base()),
            area,
        );
    }

    fn draw_perm_modal(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme, req: &PermReq) {
        let modal = centered(area, 72, 18);
        frame.render_widget(Clear, modal);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(theme.border_block(true))
            .title(Span::styled(
                i18n::t(Msg::PermTitle),
                theme.warning_style().add_modifier(Modifier::BOLD),
            ))
            .style(theme.raised());
        let inner = block.inner(modal);
        frame.render_widget(block, modal);

        let argv = if req.ask.argv.is_empty() {
            req.ask.preview.clone()
        } else {
            req.ask.argv.join(" ")
        };
        let mut body = vec![
            Line::from(Span::styled(
                req.ask.tool.clone(),
                theme.accent_style().add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                i18n::tr(Msg::PermArgv, &[("argv", &argv)]),
                theme.muted(),
            )),
            Line::from(Span::styled(
                i18n::tr(Msg::PermCwd, &[("cwd", &req.ask.cwd)]),
                theme.muted(),
            )),
        ];
        if req.ask.unparseable {
            body.push(Line::from(Span::styled(
                i18n::t(Msg::PermUnparseable),
                theme.warning_style(),
            )));
        }
        if !req.ask.diff.trim().is_empty() {
            body.push(Line::from(""));
            for line in req.ask.diff.lines().take(8) {
                let style = if line.starts_with('+') && !line.starts_with("+++") {
                    theme.diff_added()
                } else if line.starts_with('-') && !line.starts_with("---") {
                    theme.diff_removed()
                } else {
                    theme.muted()
                };
                body.push(Line::from(Span::styled(line.to_string(), style)));
            }
        }
        for (path, text) in &self.last_findings {
            if req.ask.diff.contains(path) || req.ask.preview.contains(path) {
                body.push(Line::from(""));
                for line in text.lines().take(4) {
                    body.push(Line::from(Span::styled(
                        line.to_string(),
                        theme.warning_style(),
                    )));
                }
            }
        }
        body.push(Line::from(""));
        body.push(Line::from(vec![
            Span::styled("  y ", theme.success_style().add_modifier(Modifier::BOLD)),
            Span::styled(i18n::t(Msg::PermAllow), theme.raised()),
            Span::styled("  s ", theme.success_style()),
            Span::styled(i18n::t(Msg::PermAllowSession), theme.raised()),
            Span::styled("  p ", theme.success_style()),
            Span::styled(i18n::t(Msg::PermAllowProject), theme.raised()),
        ]));
        body.push(Line::from(vec![
            Span::styled("  n ", theme.error_style().add_modifier(Modifier::BOLD)),
            Span::styled(i18n::t(Msg::PermDeny), theme.raised()),
            Span::styled("  d ", theme.error_style()),
            Span::styled(i18n::t(Msg::PermDenySession), theme.raised()),
            Span::styled("  D ", theme.error_style()),
            Span::styled(i18n::t(Msg::PermDenyProject), theme.raised()),
        ]));
        frame.render_widget(
            Paragraph::new(body)
                .wrap(Wrap { trim: true })
                .style(theme.raised()),
            inner,
        );
    }
}

fn truncate_tool_args(args: &str, max_chars: usize) -> String {
    let trimmed = args.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn centered(area: Rect, percent_x: u16, height: u16) -> Rect {
    let w = area.width.saturating_mul(percent_x) / 100;
    let x = area.x + area.width.saturating_sub(w) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect {
        x,
        y,
        width: w.max(24),
        height,
    }
}

fn is_prompt_newline_key(key: &KeyEvent) -> bool {
    let mods = key.modifiers;
    let with_mod = mods.contains(KeyModifiers::SHIFT)
        || mods.contains(KeyModifiers::ALT)
        || mods.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Enter | KeyCode::Char('\n') | KeyCode::Char('\r') => with_mod,
        KeyCode::Char('j') | KeyCode::Char('J') if mods.contains(KeyModifiers::CONTROL) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_animation_cycles_spinner_and_dots() {
        let a = thinking_line(0, "Думает");
        let b = thinking_line(1, "Думает");
        let c = thinking_line(4, "Думает");
        assert_eq!(a, "⠋ Думает.");
        assert_ne!(a, b);
        assert!(a.starts_with('⠋'));
        assert!(b.starts_with('⠙'));
        assert_eq!(c, "⠼ Думает..");
        assert_eq!(thinking_dots(8), "...");
        assert_eq!(thinking_dots(12), ".");
    }
}
