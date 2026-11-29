use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitConfig {

    #[serde(default = "default_github")]
    pub platform: String,
    #[serde(default)]
    pub auto_stage: bool,
    #[serde(default)]
    pub auto_rebase: bool,
    #[serde(default)]
    pub squash_prefs: bool,
}

fn default_github() -> String {
    "github".into()
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            platform: default_github(),
            auto_stage: false,
            auto_rebase: false,
            squash_prefs: false,
        }
    }
}
