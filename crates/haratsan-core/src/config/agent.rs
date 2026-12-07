use crate::model::AgentMode;

#[derive(Debug, Clone)]
pub struct AgentConfig {
    pub mode: AgentMode,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            mode: AgentMode::Coding,
        }
    }
}
