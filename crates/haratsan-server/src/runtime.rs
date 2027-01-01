use crate::http::{
    HttpRequest, Stream, query_value, write_json, write_sse, write_sse_headers, write_text,
};
use crate::proto::{
    AskpassReq, OpenSessionReq, PermissionReq, PromptReq, ServerEvent, SessionView, SteerReq,
};
use anyhow::{Result, bail};
use haratsan_agent::session_store::{self, SessionMeta};
use haratsan_agent::{
    ActivityMsg, AskpassRequest, ConfirmAsk, ConfirmReply, PermissionMode, PermissionPolicy,
    RunOneShotOpts, open_context, run_one_shot,
};
use haratsan_core::model::AgentMode;
use haratsan_providers::STREAM_RESET;
use std::collections::{HashMap, VecDeque};
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

pub struct Runtime {
    inner: Mutex<Inner>,
}

struct Inner {
    sessions: HashMap<String, Arc<Mutex<LiveSession>>>,
    askpass_wait: HashMap<String, Sender<Option<String>>>,
    next_askpass: u64,
}

struct LiveSession {
    id: String,
    workspace: PathBuf,
    busy: bool,
    cancel: Arc<AtomicBool>,
    steer: Arc<Mutex<VecDeque<String>>>,
    events: Vec<ServerEvent>,
    subscribers: Vec<Sender<ServerEvent>>,
    pending_perm: Option<(String, Sender<ConfirmReply>)>,
    next_seq: u64,
    next_perm: u64,
}

impl Runtime {
    pub fn new() -> Arc<Self> {
        let runtime = Arc::new(Self {
            inner: Mutex::new(Inner {
                sessions: HashMap::new(),
                askpass_wait: HashMap::new(),
                next_askpass: 1,
            }),
        });
        if let Some(rx) = haratsan_agent::askpass_start() {
            let rt = Arc::clone(&runtime);
            thread::spawn(move || {
                while let Ok(req) = rx.recv() {
                    rt.handle_askpass(req);
                }
            });
        }
        runtime
    }

    fn handle_askpass(&self, req: AskpassRequest) {
        let (id, prompt) = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let id = format!("ask{}", inner.next_askpass);
            inner.next_askpass += 1;
            (id, req.prompt.clone())
        };
        let (tx, rx) = mpsc::channel();
        let lives = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.askpass_wait.insert(id.clone(), tx);
            inner.sessions.values().cloned().collect::<Vec<_>>()
        };
        for live in lives {
            emit(
                &live,
                ServerEvent::Askpass {
                    seq: 0,
                    id: id.clone(),
                    prompt: prompt.clone(),
                },
            );
        }
        let answer = rx.recv().ok().flatten();
        req.answer(answer);
        let lives = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.askpass_wait.remove(&id);
            inner.sessions.values().cloned().collect::<Vec<_>>()
        };
        for live in lives {
            emit(
                &live,
                ServerEvent::AskpassResolved {
                    seq: 0,
                    id: id.clone(),
                },
            );
        }
    }

    pub fn handle(self: &Arc<Self>, mut stream: Stream) {
        let mut reader = BufReader::new(stream);
        let req = match crate::http::read_request(&mut reader) {
            Ok(r) => r,
            Err(_) => return,
        };
        stream = reader.into_inner();
        if req.method == "GET" && req.path.ends_with("/events") {
            self.serve_events(stream, &req);
            return;
        }
        let _ = self.route(&mut stream, req);
    }

    fn route(self: &Arc<Self>, stream: &mut Stream, req: HttpRequest) -> Result<()> {
        let path = req.path.trim_end_matches('/');
        match (req.method.as_str(), path) {
            ("GET", "/v1/sessions") => {
                let list = session_store::list_all().unwrap_or_default();
                write_json(stream, 200, &list)
            }
            ("POST", "/v1/sessions") => {
                let body: OpenSessionReq = serde_json::from_slice(&req.body)?;
                match self.open_session(&body) {
                    Ok(view) => write_json(stream, 200, &view),
                    Err(e) => write_text(stream, 400, &format!("{e:#}")),
                }
            }
            ("POST", "/v1/askpass") => {
                let body: AskpassReq = serde_json::from_slice(&req.body)?;
                self.reply_askpass(&body);
                write_json(stream, 200, &serde_json::json!({"ok": true}))
            }
            ("POST", "/v1/stop") => {
                crate::daemon::request_stop();
                write_json(stream, 200, &serde_json::json!({"ok": true}))
            }
            _ => self.route_session(stream, &req, path),
        }
    }

    fn route_session(
        self: &Arc<Self>,
        stream: &mut Stream,
        req: &HttpRequest,
        path: &str,
    ) -> Result<()> {
        let Some(rest) = path.strip_prefix("/v1/sessions/") else {
            return write_text(stream, 404, "not found");
        };
        let (id, tail) = match rest.split_once('/') {
            Some((id, tail)) => (id, tail),
            None => (rest, ""),
        };
        let id = match session_store::resolve_id(id) {
            Ok(id) => id,
            Err(e) => return write_text(stream, 404, &format!("{e:#}")),
        };
        match (req.method.as_str(), tail) {
            ("GET", "") => match self.session_view(&id) {
                Ok(view) => write_json(stream, 200, &view),
                Err(e) => write_text(stream, 404, &format!("{e:#}")),
            },
            ("POST", "prompt") => {
                let body: PromptReq = match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(e) => return write_text(stream, 400, &e.to_string()),
                };
                match self.start_prompt(&id, body) {
                    Ok(()) => write_json(stream, 202, &serde_json::json!({"ok": true})),
                    Err(e) => {
                        let msg = format!("{e:#}");
                        let code = if msg.contains("busy") { 409 } else { 400 };
                        write_text(stream, code, &msg)
                    }
                }
            }
            ("POST", "steer") => {
                let body: SteerReq = serde_json::from_slice(&req.body)?;
                self.steer(&id, &body.text)?;
                write_json(stream, 200, &serde_json::json!({"ok": true}))
            }
            ("POST", "cancel") => {
                self.cancel(&id)?;
                write_json(stream, 200, &serde_json::json!({"ok": true}))
            }
            ("POST", "permission") => {
                let body: PermissionReq = serde_json::from_slice(&req.body)?;
                self.reply_permission(&id, &body)?;
                write_json(stream, 200, &serde_json::json!({"ok": true}))
            }
            _ => write_text(stream, 404, "not found"),
        }
    }

    fn serve_events(&self, mut stream: Stream, req: &HttpRequest) {
        let Some(rest) = req.path.strip_prefix("/v1/sessions/") else {
            let _ = write_text(&mut stream, 404, "not found");
            return;
        };
        let id = rest.trim_end_matches("/events").trim_end_matches('/');
        let Ok(id) = session_store::resolve_id(id) else {
            let _ = write_text(&mut stream, 404, "session not found");
            return;
        };
        let after = query_value(&req.query, "after")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let live = match self.live(&id) {
            Ok(live) => live,
            Err(e) => {
                let _ = write_text(&mut stream, 404, &format!("{e:#}"));
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        let replay = {
            let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
            sess.subscribers.push(tx);
            sess.events
                .iter()
                .filter(|e| e.seq() > after)
                .cloned()
                .collect::<Vec<_>>()
        };
        if write_sse_headers(&mut stream).is_err() {
            return;
        }
        for ev in replay {
            if let Ok(data) = serde_json::to_string(&ev) {
                if write_sse(&mut stream, &data).is_err() {
                    return;
                }
            }
        }
        while let Ok(ev) = rx.recv() {
            if let Ok(data) = serde_json::to_string(&ev) {
                if write_sse(&mut stream, &data).is_err() {
                    break;
                }
            }
        }
    }

    fn open_session(&self, req: &OpenSessionReq) -> Result<SessionView> {
        let workspace = req
            .workspace
            .canonicalize()
            .unwrap_or_else(|_| req.workspace.clone());
        let (meta, session) = if let Some(id) = req.session_id.as_deref() {
            let id = session_store::resolve_id(id)?;
            session_store::load(&id)?
        } else {
            session_store::open_for_workspace(&workspace)?
        };
        let _ = self.live_with_meta(&meta)?;
        let seq = self.current_seq(&meta.id);
        Ok(SessionView {
            busy: self.is_busy(&meta.id),
            meta,
            messages: session.messages,
            seq,
        })
    }

    fn session_view(&self, id: &str) -> Result<SessionView> {
        let (meta, session) = session_store::load(id)?;
        let _ = self.live_with_meta(&meta)?;
        Ok(SessionView {
            busy: self.is_busy(id),
            seq: self.current_seq(id),
            meta,
            messages: session.messages,
        })
    }

    fn current_seq(&self, id: &str) -> u64 {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner
            .sessions
            .get(id)
            .and_then(|s| s.lock().ok().map(|g| g.next_seq.saturating_sub(1)))
            .unwrap_or(0)
    }

    fn live(&self, id: &str) -> Result<Arc<Mutex<LiveSession>>> {
        let (meta, _) = session_store::load(id)?;
        self.live_with_meta(&meta)
    }

    fn live_with_meta(&self, meta: &SessionMeta) -> Result<Arc<Mutex<LiveSession>>> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(live) = inner.sessions.get(&meta.id) {
            return Ok(Arc::clone(live));
        }
        let mut events = Vec::new();
        let mut next_seq = 1u64;
        if let Ok(stored) = haratsan_core::db::turn_events_load(&meta.id) {
            for (seq, _, payload) in stored {
                if let Ok(ev) = serde_json::from_str::<ServerEvent>(&payload) {
                    events.push(ev);
                    next_seq = seq.saturating_add(1);
                }
            }
        }
        let live = Arc::new(Mutex::new(LiveSession {
            id: meta.id.clone(),
            workspace: meta.workspace.clone(),
            busy: false,
            cancel: Arc::new(AtomicBool::new(false)),
            steer: Arc::new(Mutex::new(VecDeque::new())),
            events,
            subscribers: Vec::new(),
            pending_perm: None,
            next_seq,
            next_perm: 1,
        }));
        inner.sessions.insert(meta.id.clone(), Arc::clone(&live));
        Ok(live)
    }

    fn is_busy(&self, id: &str) -> bool {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner
            .sessions
            .get(id)
            .and_then(|s| s.lock().ok().map(|g| g.busy))
            .unwrap_or(false)
    }

    fn start_prompt(self: &Arc<Self>, id: &str, req: PromptReq) -> Result<()> {
        let live = self.live(id)?;
        {
            let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
            if sess.busy {
                bail!("session busy");
            }
            sess.busy = true;
            sess.cancel = Arc::new(AtomicBool::new(false));
            sess.steer = Arc::new(Mutex::new(VecDeque::new()));
        }
        emit(
            &live,
            ServerEvent::Started {
                seq: 0,
                prompt: req.prompt.clone(),
            },
        );
        emit(
            &live,
            ServerEvent::User {
                seq: 0,
                text: req.prompt.clone(),
            },
        );
        let rt = Arc::clone(self);
        let id = id.to_string();
        thread::spawn(move || {
            let result = rt.run_turn(&id, req);
            let live = match rt.live(&id) {
                Ok(live) => live,
                Err(_) => return,
            };
            match result {
                Ok(outcome) => emit(&live, ServerEvent::Outcome { seq: 0, outcome }),
                Err(e) => emit(
                    &live,
                    ServerEvent::Error {
                        seq: 0,
                        error: format!("{e:#}"),
                    },
                ),
            }
            let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
            sess.busy = false;
            sess.pending_perm = None;
        });
        Ok(())
    }

    fn run_turn(&self, id: &str, req: PromptReq) -> Result<haratsan_agent::AgentOutcome> {
        let live = self.live(id)?;
        let (workspace, cancel, steer) = {
            let sess = live.lock().unwrap_or_else(|e| e.into_inner());
            (
                sess.workspace.clone(),
                Arc::clone(&sess.cancel),
                Arc::clone(&sess.steer),
            )
        };
        let mode = req.mode.unwrap_or(AgentMode::Coding);
        let mut ctx = open_context(
            &workspace,
            req.dry_run,
            true,
            true,
            req.model.as_deref(),
            Some(mode),
        )?;
        ctx.cancel = cancel;
        ctx.steer = steer;
        ctx.plan.set_enabled(req.plan_mode);
        if let Some(pm) = req.perm_mode {
            match pm {
                PermissionMode::AutoYes => {
                    ctx.yes = true;
                    ctx.permissions.set_mode(PermissionMode::AutoYes);
                }
                PermissionMode::DenyWrites | PermissionMode::DryRun => {
                    ctx.permissions.set_mode(pm);
                }
                PermissionMode::Prompt => {
                    ctx.yes = false;
                }
            }
        }
        if !req.dry_run && !matches!(req.perm_mode, Some(PermissionMode::DryRun)) {
            let live_perm = Arc::clone(&live);
            ctx.permissions =
                PermissionPolicy::from_config(&ctx.config, ctx.yes, req.dry_run, true)
                    .with_project_root(&ctx.profile.root)
                    .with_session_id(id)
                    .with_confirm(Arc::new(move |ask: &ConfirmAsk| {
                        wait_permission(&live_perm, ask)
                    }));
            if ctx.yes || matches!(req.perm_mode, Some(PermissionMode::AutoYes)) {
                ctx.permissions.set_mode(PermissionMode::AutoYes);
            } else if let Some(pm) = req.perm_mode {
                ctx.permissions.set_mode(pm);
            }
        }
        let live_delta = Arc::clone(&live);
        let on_delta = Arc::new(move |delta: &str| {
            let reset = delta == STREAM_RESET;
            emit(
                &live_delta,
                ServerEvent::Delta {
                    seq: 0,
                    text: if reset {
                        String::new()
                    } else {
                        delta.to_string()
                    },
                    reset,
                },
            );
        }) as Arc<dyn Fn(&str) + Send + Sync>;
        let live_act = Arc::clone(&live);
        let on_activity = Arc::new(move |msg: ActivityMsg| {
            emit(&live_act, ServerEvent::Activity { seq: 0, msg });
        }) as Arc<dyn Fn(ActivityMsg) + Send + Sync>;
        run_one_shot(
            &ctx,
            &req.prompt,
            RunOneShotOpts {
                resume: true,
                on_delta: Some(on_delta),
                on_activity: Some(on_activity),
                session_id: Some(id.to_string()),
            },
        )
    }

    fn steer(&self, id: &str, text: &str) -> Result<()> {
        let live = self.live(id)?;
        let sess = live.lock().unwrap_or_else(|e| e.into_inner());
        if !sess.busy {
            bail!("session idle");
        }
        sess.steer
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push_back(text.to_string());
        Ok(())
    }

    fn cancel(&self, id: &str) -> Result<()> {
        let live = self.live(id)?;
        let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
        sess.cancel.store(true, Ordering::SeqCst);
        if let Some((_, tx)) = sess.pending_perm.take() {
            let _ = tx.send(ConfirmReply::Deny);
        }
        Ok(())
    }

    fn reply_permission(&self, id: &str, req: &PermissionReq) -> Result<()> {
        let live = self.live(id)?;
        let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
        let Some((pid, tx)) = sess.pending_perm.take() else {
            bail!("no pending permission");
        };
        if pid != req.id {
            sess.pending_perm = Some((pid, tx));
            bail!("permission id mismatch");
        }
        let _ = tx.send(req.reply);
        drop(sess);
        emit(
            &live,
            ServerEvent::PermissionResolved {
                seq: 0,
                id: req.id.clone(),
                reply: req.reply,
            },
        );
        Ok(())
    }

    fn reply_askpass(&self, req: &AskpassReq) {
        let tx = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.askpass_wait.remove(&req.id)
        };
        if let Some(tx) = tx {
            let _ = tx.send(req.answer.clone());
        }
    }
}

fn wait_permission(live: &Arc<Mutex<LiveSession>>, ask: &ConfirmAsk) -> ConfirmReply {
    let (tx, rx) = mpsc::channel();
    let id = {
        let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
        let id = format!("p{}", sess.next_perm);
        sess.next_perm += 1;
        sess.pending_perm = Some((id.clone(), tx));
        id
    };
    emit(
        live,
        ServerEvent::Permission {
            seq: 0,
            id,
            ask: ask.clone(),
        },
    );
    rx.recv().unwrap_or(ConfirmReply::Deny)
}

fn emit(live: &Arc<Mutex<LiveSession>>, event: ServerEvent) {
    let mut sess = live.lock().unwrap_or_else(|e| e.into_inner());
    let seq = sess.next_seq;
    sess.next_seq += 1;
    let event = event.with_seq(seq);
    if let Ok(payload) = serde_json::to_string(&event) {
        let kind = serde_json::from_str::<serde_json::Value>(&payload)
            .ok()
            .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(str::to_string))
            .unwrap_or_else(|| "event".into());
        let _ = haratsan_core::db::turn_event_append(&sess.id, seq, &kind, &payload);
    }
    sess.events.push(event.clone());
    if sess.events.len() > 800 {
        let drop_n = sess.events.len() - 600;
        sess.events.drain(0..drop_n);
    }
    sess.subscribers.retain(|tx| tx.send(event.clone()).is_ok());
}

pub fn endpoint_ok(endpoint: &crate::http::Endpoint) -> bool {
    crate::http::request(endpoint, "GET", "/v1/sessions", None)
        .ok()
        .is_some_and(|r| r.status == 200)
}
