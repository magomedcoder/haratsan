use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct McpServerConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,

    #[serde(default = "default_approval")]
    pub approval_mode: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
}

impl McpServerConfig {
    pub fn is_stdio(&self) -> bool {
        self.command
            .as_ref()
            .map(|c| !c.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn is_http(&self) -> bool {
        !self.url.trim().is_empty()
    }
}

fn default_approval() -> String {
    "once".into()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct McpConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub servers: BTreeMap<String, McpServerConfig>,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub disabled: Vec<String>,
}
