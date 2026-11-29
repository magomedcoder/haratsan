use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TestsConfig {
    #[serde(default)]
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    #[serde(default = "default_ui_framework")]
    pub framework: String,
    #[serde(default = "default_ui_base_url")]
    pub base_url: String,
    #[serde(default)]
    pub start: Option<String>,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            framework: default_ui_framework(),
            base_url: default_ui_base_url(),
            start: None,
        }
    }
}

fn default_ui_framework() -> String {
    "playwright".into()
}

fn default_ui_base_url() -> String {
    "http://127.0.0.1:3000".into()
}
