use crate::{ChatMessage, ChatResult, Llm, OpenaiCompatClient, ToolSpec, is_transient_llm_error};
use anyhow::Result;
use haratsan_core::config::LlmConfig;
use std::sync::Arc;
use tracing::{info, warn};

pub struct FailoverLlm {
    primary: Arc<dyn Llm>,
    fallbacks: Vec<Arc<dyn Llm>>,
    labels: Vec<String>,
}

impl FailoverLlm {
    pub fn try_new(config: &LlmConfig) -> Result<Arc<dyn Llm>> {
        let primary = Arc::new(OpenaiCompatClient::new(config, None)?) as Arc<dyn Llm>;
        let active = config.active_provider_id.clone();
        let mut fallbacks = Vec::new();
        let mut labels = vec![active.clone()];
        for p in &config.providers {
            if p.id == active {
                continue;
            }
            let mut fb_cfg = config.clone();
            fb_cfg.active_provider_id = p.id.clone();
            fb_cfg.ensure_providers();
            match OpenaiCompatClient::new(&fb_cfg, None) {
                Ok(client) => {
                    fallbacks.push(Arc::new(client) as Arc<dyn Llm>);
                    labels.push(p.id.clone());
                }
                Err(err) => {
                    warn!(provider = %p.id, error = %err, "skip failover provider");
                }
            }
        }
        if fallbacks.is_empty() {
            return Ok(primary);
        }
        Ok(Arc::new(Self {
            primary,
            fallbacks,
            labels,
        }))
    }

    fn clients(&self) -> impl Iterator<Item = (&str, &Arc<dyn Llm>)> {
        std::iter::once((self.labels[0].as_str(), &self.primary)).chain(
            self.fallbacks
                .iter()
                .enumerate()
                .map(|(i, c)| (self.labels.get(i + 1).map(|s| s.as_str()).unwrap_or("?"), c)),
        )
    }
}

impl Llm for FailoverLlm {
    fn complete(&self, system: &str, user: &str) -> Result<String> {
        let mut last_err = None;
        for (label, client) in self.clients() {
            match client.complete(system, user) {
                Ok(v) => {
                    if last_err.is_some() {
                        info!(provider = label, "llm failover complete ok");
                    }
                    return Ok(v);
                }
                Err(err) => {
                    if is_transient_llm_error(&err) {
                        warn!(provider = label, error = %err, "llm failover complete retry");
                        last_err = Some(err);
                        continue;
                    }
                    return Err(err);
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("llm failover exhausted")))
    }

    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
        on_delta: Option<&dyn Fn(&str)>,
    ) -> Result<ChatResult> {
        let mut last_err = None;
        for (label, client) in self.clients() {
            match client.chat(messages, tools, on_delta) {
                Ok(v) => {
                    if last_err.is_some() {
                        info!(provider = label, "llm failover chat ok");
                    }
                    return Ok(v);
                }
                Err(err) => {
                    if is_transient_llm_error(&err) {
                        warn!(provider = label, error = %err, "llm failover chat retry");
                        if let Some(cb) = on_delta {
                            cb(crate::STREAM_RESET);
                        }
                        last_err = Some(err);
                        continue;
                    }
                    return Err(err);
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::anyhow!("llm failover exhausted")))
    }
}
