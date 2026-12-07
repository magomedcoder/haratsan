use super::defaults::default_true;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub enabled: bool,
    pub deep: bool,
    pub fetch_advisories: bool,
    pub severities: Vec<String>,
    pub disabled_rules: Vec<String>,
    pub max_files: usize,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            deep: false,
            fetch_advisories: false,
            severities: vec![
                "critical".into(),
                "high".into(),
                "medium".into(),
                "low".into(),
                "info".into(),
            ],
            disabled_rules: Vec::new(),
            max_files: 4000,
        }
    }
}
