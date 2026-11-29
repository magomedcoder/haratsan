use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshConfig {

    #[serde(default = "default_ssh_mode")]
    pub mode: String,
    #[serde(default)]
    pub askpass: Option<String>,
    #[serde(default)]
    pub display: Option<String>,
    #[serde(default)]
    pub known_hosts: Option<String>,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            mode: default_ssh_mode(),
            askpass: None,
            display: None,
            known_hosts: None,
        }
    }
}

fn default_ssh_mode() -> String {
    "ask".into()
}
