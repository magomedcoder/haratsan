use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct McpServerConfig {
    pub url: String,

    #[serde(default = "default_approval")]
    pub approval_mode: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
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
