use haratsan_agent::{
    ActivityMsg, AgentOutcome, ConfirmAsk, ConfirmReply, PermissionMode, PermissionPolicy,
    RunOneShotOpts, open_context, run_one_shot,
};
use haratsan_core::model::AgentMode;
use haratsan_server::{Client, PromptReq, ServerEvent};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

#[derive(Clone)]
pub struct RemoteAskpass {
    pub id: String,
    pub prompt: String,
}

pub struct PermReq {
    pub ask: ConfirmAsk,
    pub reply: SyncSender<ConfirmReply>,
}

pub struct Job {
    pub rx: Receiver<std::result::Result<AgentOutcome, String>>,
    pub cancel: Arc<AtomicBool>,
    pub steer: Arc<Mutex<VecDeque<String>>>,
    pub stream_buf: Arc<Mutex<String>>,
    pub activity_rx: Receiver<ActivityMsg>,
    pub perm_rx: Receiver<PermReq>,
    pub askpass_rx: Receiver<RemoteAskpass>,
    pub remote: Option<(Client, String)>,
    pub started: Instant,
    _askpass_keep: Option<std::sync::mpsc::Sender<RemoteAskpass>>,
}

pub struct SpawnAgentArgs {
    pub path: PathBuf,
    pub model: String,
    pub mode: AgentMode,
    pub plan_mode: bool,
    pub perm_mode: Option<PermissionMode>,
    pub dry_run: bool,
    pub session_id: String,
    pub prompt: String,
}

pub fn spawn_agent_job(args: SpawnAgentArgs) -> Job {
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_job = Arc::clone(&cancel);
    let steer = Arc::new(Mutex::new(VecDeque::new()));
    let steer_job = Arc::clone(&steer);
    let stream_buf = Arc::new(Mutex::new(String::new()));
    let stream_job = Arc::clone(&stream_buf);
    let (tx, rx) = mpsc::channel();
    let (activity_tx, activity_rx) = mpsc::channel::<ActivityMsg>();
    let (perm_tx, perm_rx) = mpsc::sync_channel::<PermReq>(0);
    let (askpass_tx, askpass_rx) = mpsc::channel::<RemoteAskpass>();
    let job = Job {
        rx,
        cancel,
        steer,
        stream_buf,
        activity_rx,
        perm_rx,
        askpass_rx,
        remote: None,
        started: Instant::now(),
        _askpass_keep: Some(askpass_tx),
    };

    let SpawnAgentArgs {
        path,
        model,
        mode,
        plan_mode,
        perm_mode,
        dry_run,
        session_id,
        prompt,
    } = args;

    thread::spawn(move || {
        let result = (|| {
            let mut ctx = open_context(&path, dry_run, true, true, Some(&model), Some(mode))?;
            ctx.cancel = cancel_job;
            ctx.steer = steer_job;
            ctx.plan.set_enabled(plan_mode);
            if let Some(pm) = perm_mode {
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
            if !dry_run && !matches!(perm_mode, Some(PermissionMode::DryRun)) {
                let perm_tx = perm_tx;
                ctx.permissions =
                    PermissionPolicy::from_config(&ctx.config, ctx.yes, dry_run, true)
                        .with_project_root(&ctx.profile.root)
                        .with_session_id(&session_id)
                        .with_confirm(Arc::new(move |ask: &ConfirmAsk| {
                            let (reply_tx, reply_rx) = mpsc::sync_channel(0);
                            if perm_tx
                                .send(PermReq {
                                    ask: ask.clone(),
                                    reply: reply_tx,
                                })
                                .is_err()
                            {
                                return ConfirmReply::Deny;
                            }
                            reply_rx.recv().unwrap_or(ConfirmReply::Deny)
                        }));
                if ctx.yes || matches!(perm_mode, Some(PermissionMode::AutoYes)) {
                    ctx.permissions.set_mode(PermissionMode::AutoYes);
                } else if let Some(pm) = perm_mode {
                    ctx.permissions.set_mode(pm);
                }
            }
            let on_delta = {
                let buf = Arc::clone(&stream_job);
                Arc::new(move |delta: &str| {
                    if let Ok(mut g) = buf.lock() {
                        if delta == haratsan_providers::STREAM_RESET {
                            g.clear();
                            return;
                        }
                        g.push_str(delta);
                    }
                }) as Arc<dyn Fn(&str) + Send + Sync>
            };
            let on_activity = {
                let activity_tx = activity_tx;
                Arc::new(move |msg: ActivityMsg| {
                    let _ = activity_tx.send(msg);
                }) as Arc<dyn Fn(ActivityMsg) + Send + Sync>
            };
            run_one_shot(
                &ctx,
                &prompt,
                RunOneShotOpts {
                    resume: true,
                    on_delta: Some(on_delta),
                    on_activity: Some(on_activity),
                    session_id: if session_id.is_empty() {
                        None
                    } else {
                        Some(session_id)
                    },
                },
            )
        })()
        .map_err(|e| format!("{e:#}"));
        let _ = tx.send(result);
    });

    job
}

pub struct SpawnRemoteArgs {
    pub client: Client,
    pub session_id: String,
    pub after: u64,
    pub prompt: Option<PromptReq>,
}

pub fn spawn_remote_job(args: SpawnRemoteArgs) -> Job {
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_job = Arc::clone(&cancel);
    let steer = Arc::new(Mutex::new(VecDeque::new()));
    let steer_job = Arc::clone(&steer);
    let stream_buf = Arc::new(Mutex::new(String::new()));
    let stream_job = Arc::clone(&stream_buf);
    let (tx, rx) = mpsc::channel();
    let (activity_tx, activity_rx) = mpsc::channel::<ActivityMsg>();
    let (perm_tx, perm_rx) = mpsc::sync_channel::<PermReq>(0);
    let (askpass_tx, askpass_rx) = mpsc::channel::<RemoteAskpass>();
    let client = args.client.clone();
    let session_id = args.session_id.clone();
    let job = Job {
        rx,
        cancel,
        steer,
        stream_buf,
        activity_rx,
        perm_rx,
        askpass_rx,
        remote: Some((client.clone(), session_id.clone())),
        started: Instant::now(),
        _askpass_keep: None,
    };

    thread::spawn(move || {
        let result = (|| {
            let events = client.subscribe(&session_id, args.after)?;
            if let Some(prompt) = args.prompt {
                client.prompt(&session_id, &prompt)?;
            }
            let steer_client = client.clone();
            let steer_id = session_id.clone();
            let steer_q = Arc::clone(&steer_job);
            let cancel_watch = Arc::clone(&cancel_job);
            thread::spawn(move || {
                while !cancel_watch.load(Ordering::SeqCst) {
                    let next = steer_q.lock().ok().and_then(|mut q| q.pop_front());
                    if let Some(text) = next {
                        let _ = steer_client.steer(&steer_id, &text);
                    } else {
                        thread::sleep(std::time::Duration::from_millis(40));
                    }
                }
                let _ = steer_client.cancel(&steer_id);
            });
            loop {
                if cancel_job.load(Ordering::SeqCst) {
                    let _ = client.cancel(&session_id);
                }
                match events.recv_timeout(std::time::Duration::from_millis(50)) {
                    Ok(ServerEvent::Delta { text, reset, .. }) => {
                        if let Ok(mut g) = stream_job.lock() {
                            if reset {
                                g.clear();
                            } else {
                                g.push_str(&text);
                            }
                        }
                    }
                    Ok(ServerEvent::Activity { msg, .. }) => {
                        let _ = activity_tx.send(msg);
                    }
                    Ok(ServerEvent::Permission { id, ask, .. }) => {
                        let (reply_tx, reply_rx) = mpsc::sync_channel(0);
                        if perm_tx
                            .send(PermReq {
                                ask,
                                reply: reply_tx,
                            })
                            .is_err()
                        {
                            let _ = client.permission(&session_id, &id, ConfirmReply::Deny);
                            continue;
                        }
                        let reply = reply_rx.recv().unwrap_or(ConfirmReply::Deny);
                        let _ = client.permission(&session_id, &id, reply);
                    }
                    Ok(ServerEvent::Askpass { id, prompt, .. }) => {
                        let _ = askpass_tx.send(RemoteAskpass { id, prompt });
                    }
                    Ok(ServerEvent::Outcome { outcome, .. }) => return Ok(outcome),
                    Ok(ServerEvent::Error { error, .. }) => {
                        return Err(anyhow::anyhow!(error));
                    }
                    Ok(_) => {}
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(_) => return Err(anyhow::anyhow!("daemon event stream closed")),
                }
            }
        })()
        .map_err(|e| format!("{e:#}"));
        let _ = tx.send(result);
    });

    job
}
