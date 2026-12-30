use haratsan_agent::session_store::SessionMeta;
use haratsan_agent::{ActivityMsg, AgentOutcome, ConfirmAsk, ConfirmReply, PermissionMode};
use haratsan_core::model::AgentMode;
use haratsan_providers::ChatMessage;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonInfo {
    pub pid: u32,
    pub http: String,
    #[serde(default)]
    pub socket: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenSessionReq {
    pub workspace: PathBuf,
    #[serde(default)]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionView {
    pub meta: SessionMeta,
    pub messages: Vec<ChatMessage>,
    pub busy: bool,
    #[serde(default)]
    pub seq: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptReq {
    pub prompt: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub mode: Option<AgentMode>,
    #[serde(default)]
    pub plan_mode: bool,
    #[serde(default)]
    pub perm_mode: Option<PermissionMode>,
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SteerReq {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionReq {
    pub id: String,
    pub reply: ConfirmReply,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskpassReq {
    pub id: String,
    pub answer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    Started {
        seq: u64,
        prompt: String,
    },
    User {
        seq: u64,
        text: String,
    },
    Delta {
        seq: u64,
        text: String,
        reset: bool,
    },
    Activity {
        seq: u64,
        msg: ActivityMsg,
    },
    Permission {
        seq: u64,
        id: String,
        ask: ConfirmAsk,
    },
    PermissionResolved {
        seq: u64,
        id: String,
        reply: ConfirmReply,
    },
    Askpass {
        seq: u64,
        id: String,
        prompt: String,
    },
    AskpassResolved {
        seq: u64,
        id: String,
    },
    Outcome {
        seq: u64,
        outcome: AgentOutcome,
    },
    Error {
        seq: u64,
        error: String,
    },
}

impl ServerEvent {
    pub fn seq(&self) -> u64 {
        match self {
            Self::Started { seq, .. }
            | Self::User { seq, .. }
            | Self::Delta { seq, .. }
            | Self::Activity { seq, .. }
            | Self::Permission { seq, .. }
            | Self::PermissionResolved { seq, .. }
            | Self::Askpass { seq, .. }
            | Self::AskpassResolved { seq, .. }
            | Self::Outcome { seq, .. }
            | Self::Error { seq, .. } => *seq,
        }
    }

    pub fn with_seq(mut self, seq: u64) -> Self {
        match &mut self {
            Self::Started { seq: s, .. }
            | Self::User { seq: s, .. }
            | Self::Delta { seq: s, .. }
            | Self::Activity { seq: s, .. }
            | Self::Permission { seq: s, .. }
            | Self::PermissionResolved { seq: s, .. }
            | Self::Askpass { seq: s, .. }
            | Self::AskpassResolved { seq: s, .. }
            | Self::Outcome { seq: s, .. }
            | Self::Error { seq: s, .. } => *s = seq,
        }
        self
    }
}
