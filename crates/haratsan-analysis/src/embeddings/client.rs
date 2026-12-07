use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use haratsan_core::config::LlmConfig;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};

use crate::openai_endpoint::{embeddings_url, embeddings_url_v1};

#[derive(Clone)]
pub struct EmbeddingClient {
    http: Client,
    urls: Vec<String>,
    model: String,
    api_key: Option<String>,
}

#[derive(Serialize)]
struct EmbeddingRequest<'a> {
    model: &'a str,
    input: &'a [String],
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
    #[serde(default)]
    index: usize,
}

impl EmbeddingClient {
    pub fn from_llm(llm: &LlmConfig, model: &str) -> Result<Self> {
        let base = llm.base_url();
        let urls = vec![embeddings_url(base), embeddings_url_v1(base)];
        Ok(Self {
            http: Client::builder()
                .timeout(Duration::from_secs(
                    haratsan_core::config::LLM_REQUEST_TIMEOUT_SECS.max(30),
                ))
                .build()?,
            urls,
            model: model.to_string(),
            api_key: llm.api_key().map(str::to_string),
        })
    }

    pub fn embed(&self, inputs: &[String]) -> Result<Vec<Vec<f32>>> {
        if inputs.is_empty() {
            return Ok(Vec::new());
        }

        let request = EmbeddingRequest {
            model: &self.model,
            input: inputs,
        };

        let mut last_err = None;
        for url in &self.urls {
            let mut req = self.http.post(url).json(&request);
            if let Some(key) = &self.api_key {
                req = req.bearer_auth(key);
            }
            let resp = match req.send() {
                Ok(r) => r,
                Err(e) => {
                    last_err = Some(anyhow!("{e}"));
                    continue;
                }
            };
            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().unwrap_or_default();
                last_err = Some(anyhow!("status {status}: {body}"));
                continue;
            }
            let parsed: EmbeddingResponse =
                resp.json().context("failed to parse embeddings response")?;
            let mut rows = parsed.data;
            rows.sort_by_key(|d| d.index);
            if rows.len() != inputs.len() {
                return Err(anyhow!(
                    "embeddings response returned {} rows for {} inputs",
                    rows.len(),
                    inputs.len()
                ));
            }
            return Ok(rows.into_iter().map(|d| d.embedding).collect());
        }
        Err(last_err.unwrap_or_else(|| anyhow!("no embeddings URL succeeded")))
    }

    pub fn embed_one(&self, input: &str) -> Result<Vec<f32>> {
        let mut v = self.embed(&[input.to_string()])?;
        v.pop()
            .ok_or_else(|| anyhow!("embeddings response was empty"))
    }
}
