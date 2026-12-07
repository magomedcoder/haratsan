#[derive(Debug, Clone)]
pub struct SshConfig {
    pub mode: String,
    pub askpass: Option<String>,
    pub display: Option<String>,
    pub known_hosts: Option<String>,
}

impl Default for SshConfig {
    fn default() -> Self {
        Self {
            mode: "ask".into(),
            askpass: None,
            display: None,
            known_hosts: None,
        }
    }
}
