use crate::AgentContext;
use crate::compact::maybe_compact;
use crate::progress::Progress;
use crate::session::AgentSession;
use crate::tools::{ToolKind, ToolRegistry};
use anyhow::{Result, bail};
use haratsan_core::i18n::{self, Msg};
use haratsan_providers::{ChatMessage, Usage};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tracing::{info, warn};

pub type OnDelta = std::sync::Arc<dyn Fn(&str) + Send + Sync>;
pub type OnActivity = std::sync::Arc<dyn Fn(ActivityMsg) + Send + Sync>;

#[derive(Debug, Clone)]
pub enum ActivityMsg {
    ModelTurn {
        label: String,
    },
    ToolStart {
        name: String,
        arguments: String,
        label: String,
    },
    Done {
        label: String,
    },
}

#[derive(Clone)]
pub struct AgentOptions {
    pub deadline_secs: u64,
    pub stream: bool,
    pub on_delta: Option<OnDelta>,
    pub on_activity: Option<OnActivity>,
}

impl std::fmt::Debug for AgentOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentOptions")
            .field("deadline_secs", &self.deadline_secs)
            .field("stream", &self.stream)
            .field("on_delta", &self.on_delta.as_ref().map(|_| "Some(..)"))
            .field(
                "on_activity",
                &self.on_activity.as_ref().map(|_| "Some(..)"),
            )
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct AgentOutcome {
    pub final_text: String,
    pub usage: Usage,
    pub turns: u32,
    pub tool_calls: u32,
    pub cancelled: bool,
}

pub struct AgentLoop<'a> {
    ctx: &'a AgentContext,
    registry: ToolRegistry,
    opts: AgentOptions,
}

impl<'a> AgentLoop<'a> {
    pub fn new(ctx: &'a AgentContext, registry: ToolRegistry, opts: AgentOptions) -> Self {
        Self {
            ctx,
            registry,
            opts,
        }
    }

    fn emit_activity(&self, msg: ActivityMsg) {
        if let Some(cb) = &self.opts.on_activity {
            cb(msg);
        }
    }

    fn step_model(&self, progress: &mut Progress, turn: u32) {
        let label = i18n::tr(Msg::AgentStepModel, &[("turn", &turn.to_string())]);
        progress.step(&label);
        if let Some(cb) = &self.opts.on_delta {
            cb(haratsan_providers::STREAM_RESET);
        }
        self.emit_activity(ActivityMsg::ModelTurn { label });
    }

    fn step_tool_start(&self, progress: &mut Progress, name: &str, arguments: &str) {
        let label = i18n::tr(Msg::AgentStepTool, &[("name", name)]);
        progress.step(&label);
        if let Some(cb) = &self.opts.on_delta {
            cb(haratsan_providers::STREAM_RESET);
        }
        self.emit_activity(ActivityMsg::ToolStart {
            name: name.to_string(),
            arguments: arguments.to_string(),
            label,
        });
    }

    fn step_done(&self, progress: &mut Progress) {
        let label = i18n::t(Msg::AgentStepDone).to_string();
        progress.step(&label);
        self.emit_activity(ActivityMsg::Done { label });
    }

    pub fn run(&mut self, session: &mut AgentSession) -> Result<AgentOutcome> {
        let started = Instant::now();
        let deadline = Duration::from_secs(self.opts.deadline_secs);
        let mut progress = Progress::new();
        let mut final_text = String::new();
        let mut cancelled = false;
        let mut turn = 0u32;

        loop {
            turn = turn.saturating_add(1);
            if self.ctx.cancel.load(Ordering::SeqCst) {
                cancelled = true;
                break;
            }
            if self.opts.deadline_secs > 0 && started.elapsed() > deadline {
                warn!("deadline агента исчерпан");
                bail!(i18n::tr(
                    Msg::AgentDeadline,
                    &[("secs", &self.opts.deadline_secs.to_string())]
                ));
            }

            if let Ok(mut q) = self.ctx.steer.lock() {
                while let Some(follow_up) = q.pop_front() {
                    let text = follow_up.trim();
                    if text.is_empty() {
                        continue;
                    }
                    session.messages.push(ChatMessage::user(text.to_string()));
                    info!("steer follow-up injected");
                }
            }

            maybe_compact(
                self.ctx.llm.as_ref(),
                session,
                self.ctx.config.run.max_context_chars,
            )?;

            self.step_model(&mut progress, turn);
            session.turns = session.turns.saturating_add(1);

            let tools = self.registry.specs();
            let result = self.chat_with_reconnect(session, &tools)?;
            if let Some(u) = &result.usage {
                session.usage.add_assign(u);
            }

            if result.tool_calls.is_empty() {
                final_text = result.content.clone().unwrap_or_default();
                session
                    .messages
                    .push(ChatMessage::assistant(result.content, vec![]));
                self.step_done(&mut progress);
                break;
            }

            session.messages.push(ChatMessage::assistant(
                result.content.clone(),
                result.tool_calls.clone(),
            ));

            let mut read_batch = Vec::new();
            let mut rest = Vec::new();
            for tc in &result.tool_calls {
                match self.registry.get(&tc.function.name) {
                    Some(tool) if tool.kind() == ToolKind::ReadOnly => read_batch.push(tc.clone()),
                    _ => rest.push(tc.clone()),
                }
            }

            if !read_batch.is_empty() {
                if self.ctx.cancel.load(Ordering::SeqCst) {
                    cancelled = true;
                } else {
                    for tc in &read_batch {
                        self.step_tool_start(
                            &mut progress,
                            &tc.function.name,
                            &tc.function.arguments,
                        );
                    }
                    let results = self.execute_reads_parallel(&read_batch);
                    for (tc, content) in read_batch.iter().zip(results) {
                        session.tool_calls = session.tool_calls.saturating_add(1);
                        info!(tool = %tc.function.name, "tool_result");
                        session
                            .messages
                            .push(ChatMessage::tool(&tc.id, truncate_result(&content)));
                    }
                }
            }

            if !cancelled {
                for tc in rest {
                    if self.ctx.cancel.load(Ordering::SeqCst) {
                        cancelled = true;
                        break;
                    }
                    session.tool_calls = session.tool_calls.saturating_add(1);

                    self.step_tool_start(&mut progress, &tc.function.name, &tc.function.arguments);
                    let tool_result = self.execute_one(&tc.function.name, &tc.function.arguments);
                    let content = match tool_result {
                        Ok(s) => s,
                        Err(err) => i18n::tr(Msg::AgentToolError, &[("err", &format!("{err:#}"))]),
                    };
                    info!(tool = %tc.function.name, "tool_result");
                    session
                        .messages
                        .push(ChatMessage::tool(&tc.id, truncate_result(&content)));
                }
            }

            if cancelled {
                break;
            }
        }

        let _ = self.ctx.audit.persist(&self.ctx.profile.root);

        Ok(AgentOutcome {
            final_text,
            usage: session.usage.clone(),
            turns: session.turns,
            tool_calls: session.tool_calls,
            cancelled,
        })
    }

    fn chat_with_reconnect(
        &self,
        session: &AgentSession,
        tools: &[haratsan_providers::ToolSpec],
    ) -> Result<haratsan_providers::ChatResult> {
        const AGENT_CHAT_ATTEMPTS: u32 = 2;
        let mut last_err = None;
        for attempt in 1..=AGENT_CHAT_ATTEMPTS {
            if attempt > 1 {
                warn!(attempt, "agent reconnect к llm");
                progress_reconnect(attempt);
                if let Some(cb) = &self.opts.on_delta {
                    cb(haratsan_providers::STREAM_RESET);
                }
                std::thread::sleep(Duration::from_millis(
                    400u64.saturating_mul(1u64 << (attempt - 2).min(3)),
                ));
            }
            let outcome = if let Some(cb) = &self.opts.on_delta {
                let cb = std::sync::Arc::clone(cb);
                self.ctx
                    .llm
                    .chat(&session.messages, tools, Some(&|delta: &str| cb(delta)))
            } else if self.opts.stream
                && !haratsan_core::tty::is_active()
                && !crossterm::terminal::is_raw_mode_enabled().unwrap_or(false)
            {
                let result = self.ctx.llm.chat(
                    &session.messages,
                    tools,
                    Some(&|delta: &str| {
                        if delta == haratsan_providers::STREAM_RESET {
                            return;
                        }
                        print!("{delta}");
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                    }),
                );
                if result.is_ok() {
                    println!();
                }
                result
            } else {
                self.ctx.llm.chat(&session.messages, tools, None)
            };
            match outcome {
                Ok(result) => {
                    if attempt > 1 {
                        info!("{}", i18n::t(Msg::LlmReconnected));
                    }
                    return Ok(result);
                }
                Err(err) => {
                    if !haratsan_providers::is_transient_llm_error(&err)
                        || attempt == AGENT_CHAT_ATTEMPTS
                    {
                        return Err(err);
                    }
                    warn!(attempt, error = %err, "переходная ошибка llm в agent loop");
                    last_err = Some(err);
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!(i18n::t(Msg::LlmUnavailable))))
    }

    fn execute_reads_parallel(
        &self,
        batch: &[haratsan_providers::AssistantToolCall],
    ) -> Vec<String> {
        if batch.len() <= 1 {
            return batch
                .iter()
                .map(
                    |tc| match self.execute_one(&tc.function.name, &tc.function.arguments) {
                        Ok(s) => s,
                        Err(err) => i18n::tr(Msg::AgentToolError, &[("err", &format!("{err:#}"))]),
                    },
                )
                .collect();
        }

        let mut slots: Vec<Option<String>> = (0..batch.len()).map(|_| None).collect();
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(batch.len());
            for (idx, tc) in batch.iter().enumerate() {
                let name = tc.function.name.clone();
                let arguments = tc.function.arguments.clone();
                handles.push(scope.spawn(move || {
                    let content = match self.execute_one(&name, &arguments) {
                        Ok(s) => s,
                        Err(err) => i18n::tr(Msg::AgentToolError, &[("err", &format!("{err:#}"))]),
                    };
                    (idx, content)
                }));
            }
            for handle in handles {
                if let Ok((idx, content)) = handle.join() {
                    if let Some(slot) = slots.get_mut(idx) {
                        *slot = Some(content);
                    }
                }
            }
        });
        slots
            .into_iter()
            .map(|s| s.unwrap_or_else(|| i18n::tr(Msg::AgentToolError, &[("err", "join failed")])))
            .collect()
    }

    fn execute_one(&self, name: &str, arguments: &str) -> Result<String> {
        let tool = self
            .registry
            .get(name)
            .ok_or_else(|| anyhow::anyhow!(i18n::tr(Msg::UnknownTool, &[("name", name)])))?;
        let args: serde_json::Value = serde_json::from_str(arguments)
            .unwrap_or_else(|_| serde_json::json!({ "raw": arguments }));
        if self.ctx.plan.enabled() && !crate::plan_mode::plan_mode_allows(name) {
            return Ok(i18n::tr(Msg::AgentPlanModeDenied, &[("name", name)]));
        }
        let preview = arguments.chars().take(120).collect::<String>();
        if !self.ctx.permissions.allow(tool.kind(), name, &preview) {
            return Ok(i18n::t(Msg::AgentUserDenied).into());
        }
        if matches!(tool.kind(), ToolKind::Write) && !self.ctx.dry_run {
            let paths = checkpoint_paths(&args);
            if !paths.is_empty() {
                self.ctx.checkpoints.record_rels(&paths);
            }
            if crate::tools_ext::git_stage_enabled(self.ctx) {
                for p in &paths {
                    let _ = crate::tools_ext::git_add(self.ctx, p);
                }
            }
        }
        tool.execute(self.ctx, &args)
    }
}

fn progress_reconnect(attempt: u32) {
    warn!(
        "{}",
        i18n::tr(Msg::LlmReconnecting, &[("n", &attempt.to_string())])
    );
}

fn checkpoint_paths(args: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["path", "from", "to"] {
        if let Some(s) = args.get(key).and_then(|v| v.as_str()) {
            if !s.is_empty() {
                out.push(s.to_string());
            }
        }
    }
    out
}

fn truncate_result(s: &str) -> String {
    const MAX: usize = 24_000;
    if s.chars().count() <= MAX {
        s.to_string()
    } else {
        let t: String = s.chars().take(MAX).collect();
        format!("{t}\n{}", i18n::t(Msg::AgentResultTruncated))
    }
}
