#![allow(
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::obfuscated_if_else,
    clippy::ptr_arg,
    clippy::collapsible_if
)]

mod agent_loop;
pub mod askpass;
mod audit;
mod checkpoints;
mod compact;
pub mod facade;
mod permissions;
mod plan_mode;
mod progress;
mod prompt;
mod session;
pub mod session_store;
pub mod tools;
mod tools_ext;

#[cfg(test)]
mod tests;

pub(crate) use agent_loop::AgentLoop;
pub use agent_loop::{ActivityMsg, AgentOptions, AgentOutcome, OnActivity, OnDelta};
pub use askpass::{
    AskpassRequest, is_secret as askpass_is_secret, run_helper as askpass_run_helper,
    start as askpass_start,
};
pub use audit::AuditLog;
pub use checkpoints::{Checkpoints, RestoreError, Restored, TurnSummary};
pub use compact::{CompactNote, compact_note, force_compact};
pub use permissions::{
    ConfirmAsk, ConfirmReply, PermissionMode, PermissionPolicy, confirm_ask, handle_permissions,
};
pub use plan_mode::{PROPOSE_PLAN, PendingQueue, PlanState};
pub use prompt::system_prompt;

pub fn system_prompt_for(ctx: &AgentContext) -> String {
    let registry = tools::default_registry(ctx);
    prompt::system_prompt(&ctx.profile, &ctx.config, ctx.mode, &registry.names())
}
pub use session::{AgentSession, clear_session, load_session, save_session};
pub use tools_ext::mcp::handle_mcp_slash;
pub use tools_ext::skills::{list_agents_for_slash, list_skills_for_slash};

use anyhow::Result;
use haratsan_core::config::Config;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::{AgentMode, ProjectProfile};
use haratsan_providers::Llm;
use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub struct AgentContext {
    pub profile: ProjectProfile,
    pub config: Config,
    pub llm: Arc<dyn Llm>,
    pub mode: AgentMode,
    pub dry_run: bool,
    pub yes: bool,
    pub stream: bool,
    pub cancel: Arc<AtomicBool>,
    pub steer: Arc<Mutex<VecDeque<String>>>,
    pub audit: AuditLog,
    pub permissions: PermissionPolicy,
    pub checkpoints: Checkpoints,
    pub plan: PlanState,
    pub pending: PendingQueue,
}

pub fn open_context(
    path: &std::path::Path,
    dry_run: bool,
    stream: bool,
    tui_safe: bool,
    model_override: Option<&str>,
    mode_override: Option<AgentMode>,
) -> Result<AgentContext> {
    let mut profile = haratsan_lang::discover::discover(path)?;
    haratsan_lang::adapter::ensure_scaffold(&profile)?;
    if profile.language == haratsan_core::model::Language::Cpp {
        profile = haratsan_lang::discover::discover(path)?;
    }
    let mut config = Config::load()?;
    if config.run.android_opt_in {
        profile.android_opt_in = true;
    }
    if config.run.allow_docker {
        profile.notes.push(i18n::t(Msg::NoteDockerAllowed).into());
    }
    let had_model = !config.llm.model.trim().is_empty();
    let explicit = model_override
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_string);
    if let Some(m) = &explicit {
        config.llm.model = m.clone();
    }
    let llm = match haratsan_providers::ensure_llm_config(config.llm.clone()) {
        Ok(cfg) => {
            let should_persist = explicit.is_some() || (!had_model && !cfg.model.trim().is_empty());
            config.llm = cfg;
            if should_persist {
                if let Err(err) = haratsan_core::config::persist_llm_model(&config.llm.model) {
                    if !tui_safe {
                        return Err(err);
                    }
                }
            }
            haratsan_providers::create_client_with_model(&config.llm)?
        }
        Err(err) => {
            if tui_safe {
                let _ = err;
                haratsan_providers::unset_model_client()
            } else {
                return Err(err);
            }
        }
    };
    let yes = config.run.agent_auto_approve;
    let permissions = PermissionPolicy::from_config(&config, yes, dry_run, tui_safe)
        .with_project_root(&profile.root);
    let mode = mode_override.unwrap_or(config.agent.mode);
    let cp_dir = haratsan_core::store::project_path(&profile.root, "checkpoints");
    let checkpoints = Checkpoints::new(&profile.root, Some(cp_dir));
    Ok(AgentContext {
        profile,
        config,
        llm,
        mode,
        dry_run,
        yes,
        stream,
        cancel: Arc::new(AtomicBool::new(false)),
        steer: Arc::new(Mutex::new(VecDeque::new())),
        audit: AuditLog::new(),
        permissions,
        checkpoints,
        plan: PlanState::new(),
        pending: PendingQueue::new(),
    })
}

pub struct RunOneShotOpts {
    pub resume: bool,
    pub on_delta: Option<OnDelta>,
    pub on_activity: Option<OnActivity>,
    pub session_id: Option<String>,
}

impl RunOneShotOpts {
    pub fn resume(resume: bool) -> Self {
        Self {
            resume,
            on_delta: None,
            on_activity: None,
            session_id: None,
        }
    }
}

pub fn run_one_shot(
    ctx: &AgentContext,
    prompt: &str,
    run_opts: RunOneShotOpts,
) -> Result<AgentOutcome> {
    let mut session = if run_opts.resume {
        if let Some(id) = run_opts.session_id.as_deref() {
            session_store::load(id)
                .map(|(_, s)| s)
                .unwrap_or_else(|_| AgentSession::new())
        } else {
            load_session(&ctx.profile.root).unwrap_or_else(|_| AgentSession::new())
        }
    } else {
        AgentSession::new()
    };
    let registry = tools::default_registry(ctx);
    if session.messages.is_empty() {
        session
            .messages
            .push(haratsan_providers::ChatMessage::system(
                prompt::system_prompt(&ctx.profile, &ctx.config, ctx.mode, &registry.names()),
            ));
    }
    session
        .messages
        .push(haratsan_providers::ChatMessage::user(prompt));

    let persist_id = if let Some(id) = run_opts.session_id.clone() {
        Some(id)
    } else {
        session_store::active_id(&ctx.profile.root).or_else(|| {
            session_store::open_for_workspace(&ctx.profile.root)
                .ok()
                .map(|(m, _)| m.id)
        })
    };
    if let Some(id) = persist_id.as_deref() {
        let _ = session_store::save(id, &session);
    }

    let opts = AgentOptions {
        deadline_secs: ctx.config.run.agent_deadline_secs,
        stream: ctx.stream || run_opts.on_delta.is_some(),
        on_delta: run_opts.on_delta,
        on_activity: run_opts.on_activity,
    };
    ctx.checkpoints.begin_turn(prompt);
    let mut engine = AgentLoop::new(ctx, registry, opts);
    if let Some(id) = persist_id.clone() {
        engine = engine.with_persist_id(id);
    }
    let outcome = engine.run(&mut session);
    ctx.checkpoints.finish_turn();
    let outcome = outcome?;
    if let Some(id) = run_opts.session_id.as_deref() {
        session_store::save(id, &session)?;
    } else {
        save_session(&ctx.profile.root, &session)?;
    }
    Ok(outcome)
}
