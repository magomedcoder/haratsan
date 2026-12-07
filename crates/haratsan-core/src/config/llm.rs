use serde::{Deserialize, Serialize};

/// Таймаут TCP-connect для LLM HTTP.
pub const LLM_CONNECT_TIMEOUT_SECS: u64 = 15;
/// Таймаут тела non-stream запроса. 
/// У streaming нет общего лимита на body.
pub const LLM_REQUEST_TIMEOUT_SECS: u64 = 120;
/// Макс. тишина между байтами SSE, после которой стрим считается оборванным.
pub const LLM_STREAM_IDLE_SECS: u64 = 120;
/// Дефолтный chat max_tokens.
pub const LLM_MAX_TOKENS: u32 = 4096;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LlmProviderConfig {
    pub id: String,
    #[serde(default = "default_provider_kind")]
    pub kind: String,
    pub base_url: String,
    #[serde(default)]
    pub api_key: Option<String>,
}

fn default_provider_kind() -> String {
    "openai_compat".into()
}

pub(crate) fn default_providers() -> Vec<LlmProviderConfig> {
    vec![LlmProviderConfig {
        id: "llamacpp".into(),
        kind: default_provider_kind(),
        base_url: "http://127.0.0.1:8080/v1".into(),
        api_key: None,
    }]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LlmConfig {
    #[serde(skip, default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(skip)]
    pub providers: Vec<LlmProviderConfig>,
    #[serde(skip)]
    pub model: String,
    #[serde(skip)]
    pub active_provider_id: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            max_tokens: default_max_tokens(),
            providers: default_providers(),
            model: String::new(),
            active_provider_id: String::new(),
        }
    }
}

impl LlmConfig {
    pub fn ensure_providers(&mut self) {
        if self.providers.is_empty() {
            self.providers = default_providers();
        }
        if self.active_provider_id.trim().is_empty() {
            if self.providers.len() == 1 {
                self.active_provider_id = self.providers[0].id.clone();
            }
        } else if !self
            .providers
            .iter()
            .any(|p| p.id == self.active_provider_id)
        {
            self.active_provider_id = self
                .providers
                .first()
                .map(|p| p.id.clone())
                .unwrap_or_default();
        }
    }

    pub fn active_provider(&self) -> &LlmProviderConfig {
        self.providers
            .iter()
            .find(|p| p.id == self.active_provider_id)
            .or_else(|| self.providers.first())
            .expect("LlmConfig.providers must not be empty")
    }

    pub fn base_url(&self) -> &str {
        self.active_provider().base_url.trim_end_matches('/')
    }

    pub fn api_key(&self) -> Option<&str> {
        self.active_provider()
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|k| !k.is_empty())
    }
}

fn default_max_tokens() -> u32 {
    LLM_MAX_TOKENS
}
