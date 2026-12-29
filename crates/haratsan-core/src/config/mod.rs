mod agent;
mod analysis;
mod defaults;
mod documents;
mod git;
mod keybinds;
mod llm;
mod load;
mod mcp;
mod permissions;
mod run;
mod security;
mod ssh;
mod web;

pub use agent::AgentConfig;
pub use analysis::AnalysisConfig;
pub use documents::DocumentsConfig;
pub use git::GitConfig;
pub use keybinds::KeybindsConfig;
pub use llm::{
    LLM_CONNECT_TIMEOUT_SECS, LLM_MAX_TOKENS, LLM_REQUEST_TIMEOUT_SECS, LLM_STREAM_IDLE_SECS,
    LlmConfig, LlmProviderConfig,
};
pub use load::{
    haratsan_home, locale_needs_pick, override_haratsan_home, persist_llm_model, persist_locale,
    with_haratsan_home,
};
pub use mcp::{McpConfig, McpServerConfig};
pub use permissions::PermissionsConfig;
pub use run::RunConfig;
pub use security::SecurityConfig;
pub use ssh::SshConfig;
pub use web::WebConfig;

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub locale: Option<String>,
    pub llm: LlmConfig,
    pub run: RunConfig,
    pub analysis: AnalysisConfig,
    pub security: SecurityConfig,
    pub documents: DocumentsConfig,
    pub agent: AgentConfig,
    pub git: GitConfig,
    pub mcp: McpConfig,
    pub web: WebConfig,
    pub ssh: SshConfig,
    pub permissions: PermissionsConfig,
    pub keybinds: KeybindsConfig,
}
