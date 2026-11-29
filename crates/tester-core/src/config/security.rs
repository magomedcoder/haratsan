use super::defaults::default_true;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecurityConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub deep: bool,
    #[serde(default)]
    pub fetch_advisories: bool,
    #[serde(default = "default_security_severities")]
    pub severities: Vec<String>,
    #[serde(default)]
    pub auto_patch: bool,
    #[serde(default)]
    pub disabled_rules: Vec<String>,
    #[serde(default = "default_security_max_files")]
    pub max_files: usize,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            deep: false,
            fetch_advisories: false,
            severities: default_security_severities(),
            auto_patch: false,
            disabled_rules: Vec::new(),
            max_files: default_security_max_files(),
        }
    }
}

fn default_security_severities() -> Vec<String> {
    vec![
        "critical".into(),
        "high".into(),
        "medium".into(),
        "low".into(),
        "info".into(),
    ]
}

fn default_security_max_files() -> usize {
    4000
}
