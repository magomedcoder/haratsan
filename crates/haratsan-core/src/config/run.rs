#[derive(Debug, Clone)]
pub struct RunConfig {
    pub agent_auto_approve: bool,
    pub allow_docker: bool,
    pub android_opt_in: bool,
    pub repair_attempts: u32,
    pub timeout_secs: u64,
    pub max_context_chars: usize,
    pub agent_deadline_secs: u64,
    pub max_items: u32,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            agent_auto_approve: true,
            allow_docker: false,
            android_opt_in: false,
            repair_attempts: default_repair_attempts(),
            timeout_secs: default_timeout(),
            max_context_chars: default_max_context(),
            agent_deadline_secs: default_agent_deadline(),
            max_items: default_max_items(),
        }
    }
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

fn default_agent_deadline() -> u64 {
    600
}

fn default_max_items() -> u32 {
    50
}
