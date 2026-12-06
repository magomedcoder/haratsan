use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunConfig {
    #[serde(default = "default_repair_attempts")]
    pub repair_attempts: u32,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    #[serde(default)]
    pub allow_docker: bool,
    #[serde(default = "default_max_context")]
    pub max_context_chars: usize,
    #[serde(default)]
    pub android_opt_in: bool,
    #[serde(default = "default_agent_deadline")]
    pub agent_deadline_secs: u64,
    #[serde(default = "default_concurrency")]
    pub concurrency: u32,
    #[serde(default = "default_max_items")]
    pub max_items: u32,
    #[serde(default = "default_agent_auto_approve")]
    pub agent_auto_approve: bool,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            repair_attempts: default_repair_attempts(),
            timeout_secs: default_timeout(),
            allow_docker: false,
            max_context_chars: default_max_context(),
            android_opt_in: false,
            agent_deadline_secs: default_agent_deadline(),
            concurrency: default_concurrency(),
            max_items: default_max_items(),
            agent_auto_approve: default_agent_auto_approve(),
        }
    }
}

fn default_agent_auto_approve() -> bool {
    true
}

fn default_concurrency() -> u32 {
    1
}

fn default_max_items() -> u32 {
    50
}

fn default_agent_deadline() -> u64 {
    600
}

fn default_repair_attempts() -> u32 {
    3
}

fn default_timeout() -> u64 {
    120
}

fn default_max_context() -> usize {
    24_000
}
