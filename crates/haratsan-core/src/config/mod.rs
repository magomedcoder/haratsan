mod agent;
mod analysis;
mod defaults;
mod documents;
mod git;
mod llm;
mod load;
mod mcp;
mod permissions;
mod run;
mod security;
mod ssh;
mod tests;
mod web;

pub use agent::AgentConfig;
pub use analysis::AnalysisConfig;
pub use documents::DocumentsConfig;
pub use git::GitConfig;
pub use llm::{LlmConfig, LlmProviderConfig};
pub use load::{haratsan_home, persist_llm_model, persist_llm_provider};
pub use mcp::{McpConfig, McpServerConfig};
pub use permissions::PermissionsConfig;
pub use run::RunConfig;
pub use security::SecurityConfig;
pub use ssh::SshConfig;
pub use tests::{TestsConfig, UiConfig};
pub use web::WebConfig;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub locale: Option<String>,
    pub llm: LlmConfig,
    pub tests: TestsConfig,
    pub run: RunConfig,
    #[serde(default)]
    pub analysis: AnalysisConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    #[serde(default)]
    pub documents: DocumentsConfig,
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default)]
    pub git: GitConfig,
    #[serde(default)]
    pub mcp: McpConfig,
    #[serde(default)]
    pub web: WebConfig,
    #[serde(default)]
    pub ssh: SshConfig,
    #[serde(default)]
    pub permissions: PermissionsConfig,
}
