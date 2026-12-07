use crate::{AssistantToolCall, ChatMessage, ChatResult, FunctionCall, Llm, ToolSpec, Usage};
use anyhow::{Context, Result, anyhow, bail};
use haratsan_core::config::{
    LLM_CONNECT_TIMEOUT_SECS, LLM_REQUEST_TIMEOUT_SECS, LLM_STREAM_IDLE_SECS, LlmConfig,
};
use haratsan_core::error::AppError;
use haratsan_core::i18n::{self, Msg};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{BufRead, BufReader, Read};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tracing::{debug, info, warn};

pub const STREAM_RESET: &str = "\u{001e}";

const CHAT_ATTEMPTS: u32 = 4;

pub(crate) struct OpenaiCompatClient {
    http: reqwest::blocking::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
    max_tokens: u32,
}

impl OpenaiCompatClient {
    pub fn new(config: &LlmConfig, api_key: Option<String>) -> Result<Self> {
        let http = reqwest::blocking::Client::builder()
            .timeout(None)
            .connect_timeout(Duration::from_secs(LLM_CONNECT_TIMEOUT_SECS))
            .build()?;
        let key = api_key.or_else(|| config.api_key().map(str::to_string));
        Ok(Self {
            http,
            base_url: config.base_url().to_string(),
            model: config.model.clone(),
            api_key: key,
            max_tokens: config.max_tokens,
        })
    }

    fn auth(&self, req: reqwest::blocking::RequestBuilder) -> reqwest::blocking::RequestBuilder {
        if let Some(key) = &self.api_key {
            req.bearer_auth(key)
        } else {
            req
        }
    }

    fn post_chat_once(
        &self,
        body: &serde_json::Value,
        stream: bool,
    ) -> Result<reqwest::blocking::Response> {
        let url = format!("{}/chat/completions", self.base_url);
        info!(model = %self.model, url = %url, stream, "запрос к llm");
        debug!(body = %body, "тело llm");

        let mut req = self.auth(self.http.post(&url).json(body));
        if !stream {
            req = req.timeout(Duration::from_secs(LLM_REQUEST_TIMEOUT_SECS));
        }

        let resp = req.send().map_err(anyhow::Error::from)?;
        let status = resp.status();
        let code = status.as_u16();
        if code == 401 || code == 403 {
            let text = resp.text().unwrap_or_default();
            bail!(
                "{}",
                i18n::tr(
                    Msg::ErrLlmAccessDenied,
                    &[("status", &status.to_string()), ("detail", &text),],
                )
            );
        }
        if code == 429 || status.is_server_error() {
            bail!(
                "{}",
                i18n::tr(Msg::ErrLlmHttpStatus, &[("status", &status.to_string())])
            );
        }
        if !status.is_success() {
            let text = resp.text().unwrap_or_default();
            bail!(
                "{}",
                i18n::tr(
                    Msg::ErrLlmHttp,
                    &[("status", &status.to_string()), ("detail", &text)],
                )
            );
        }
        Ok(resp)
    }

    fn chat_once(
        &self,
        body: &serde_json::Value,
        stream: bool,
        on_delta: Option<&dyn Fn(&str)>,
    ) -> Result<ChatResult> {
        let resp = self.post_chat_once(body, stream)?;
        if stream {
            parse_sse_stream(resp, on_delta, LLM_STREAM_IDLE_SECS)
        } else {
            parse_non_stream(resp)
        }
    }
}

#[derive(Serialize)]
struct ApiTool<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    function: ApiFunction<'a>,
}

#[derive(Serialize)]
struct ApiFunction<'a> {
    name: &'a str,
    description: &'a str,
    parameters: &'a serde_json::Value,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
    usage: Option<UsageResp>,
}

#[derive(Deserialize)]
struct Choice {
    message: RespMessage,
}

#[derive(Deserialize)]
struct RespMessage {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Vec<AssistantToolCall>,
}

#[derive(Deserialize)]
struct UsageResp {
    prompt_tokens: Option<u32>,
    completion_tokens: Option<u32>,
}

fn build_body(
    model: &str,
    max_tokens: u32,
    messages: &[ChatMessage],
    tools: &[ToolSpec],
    stream: bool,
) -> serde_json::Value {
    let mut body = json!({
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens,
        "temperature": 0.1,
        "stream": stream,
    });
    if !tools.is_empty() {
        let api_tools: Vec<ApiTool> = tools
            .iter()
            .map(|t| ApiTool {
                kind: "function",
                function: ApiFunction {
                    name: &t.name,
                    description: &t.description,
                    parameters: &t.parameters,
                },
            })
            .collect();
        body["tools"] = serde_json::to_value(api_tools).unwrap_or(json!([]));
        body["tool_choice"] = json!("auto");
    }
    if stream {
        body["stream_options"] = json!({ "include_usage": true });
    }
    body
}

fn parse_non_stream(resp: reqwest::blocking::Response) -> Result<ChatResult> {
    let parsed: ChatResponse = resp.json().context("разбор ответа llm")?;
    let choice = parsed
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!(i18n::t(Msg::ErrLlmEmptyResponse)))?;
    let usage = parsed.usage.map(|u| Usage {
        prompt_tokens: u.prompt_tokens.unwrap_or(0),
        completion_tokens: u.completion_tokens.unwrap_or(0),
    });
    Ok(ChatResult {
        content: choice.message.content,
        tool_calls: choice.message.tool_calls,
        usage,
    })
}

fn parse_sse_stream(
    resp: reqwest::blocking::Response,
    on_delta: Option<&dyn Fn(&str)>,
    stream_idle_secs: u64,
) -> Result<ChatResult> {
    let mut content = String::new();
    let mut tool_calls: Vec<AssistantToolCall> = Vec::new();
    let mut usage = None;
    let mut saw_done = false;

    let idle = if stream_idle_secs > 0 {
        Some(Duration::from_secs(stream_idle_secs))
    } else {
        None
    };

    for_each_sse_line(resp, idle, |line| {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(':') {
            return Ok(true);
        }
        let Some(data) = trimmed.strip_prefix("data:") else {
            return Ok(true);
        };
        let data = data.trim();
        if data == "[DONE]" {
            saw_done = true;
            return Ok(false);
        }
        let chunk: serde_json::Value = match serde_json::from_str(data) {
            Ok(v) => v,
            Err(_) => return Ok(true),
        };
        if let Some(u) = chunk.get("usage") {
            usage = Some(Usage {
                prompt_tokens: u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                completion_tokens: u
                    .get("completion_tokens")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32,
            });
        }
        let Some(choices) = chunk.get("choices").and_then(|c| c.as_array()) else {
            return Ok(true);
        };
        let Some(choice) = choices.first() else {
            return Ok(true);
        };
        if let Some(delta) = choice.get("delta") {
            if let Some(text) = delta.get("content").and_then(|c| c.as_str()) {
                content.push_str(text);
                if let Some(cb) = on_delta {
                    cb(text);
                }
            }
            if let Some(tcs) = delta.get("tool_calls").and_then(|t| t.as_array()) {
                for tc in tcs {
                    let idx = tc.get("index").and_then(|i| i.as_u64()).unwrap_or(0) as usize;
                    while tool_calls.len() <= idx {
                        tool_calls.push(AssistantToolCall {
                            id: String::new(),
                            kind: "function".into(),
                            function: FunctionCall {
                                name: String::new(),
                                arguments: String::new(),
                            },
                        });
                    }
                    let slot = &mut tool_calls[idx];
                    if let Some(id) = tc.get("id").and_then(|v| v.as_str()) {
                        slot.id = id.to_string();
                    }
                    if let Some(func) = tc.get("function") {
                        if let Some(name) = func.get("name").and_then(|v| v.as_str()) {
                            slot.function.name.push_str(name);
                        }
                        if let Some(args) = func.get("arguments").and_then(|v| v.as_str()) {
                            slot.function.arguments.push_str(args);
                        }
                    }
                }
            }
        }
        Ok(true)
    })?;

    let tool_calls: Vec<_> = tool_calls
        .into_iter()
        .filter(|t| !t.function.name.is_empty())
        .collect();

    if !saw_done && content.is_empty() && tool_calls.is_empty() {
        bail!("{}", i18n::t(Msg::ErrLlmStreamTruncated));
    }

    Ok(ChatResult {
        content: if content.is_empty() {
            None
        } else {
            Some(content)
        },
        tool_calls,
        usage,
    })
}

fn for_each_sse_line(
    resp: reqwest::blocking::Response,
    idle: Option<Duration>,
    mut on_line: impl FnMut(String) -> Result<bool>,
) -> Result<()> {
    let (tx, rx) = mpsc::sync_channel::<Result<Option<String>, anyhow::Error>>(8);
    thread::spawn(move || {
        let mut reader = BufReader::new(resp);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = tx.send(Ok(None));
                    break;
                }
                Ok(_) => {
                    if tx.send(Ok(Some(line.clone()))).is_err() {
                        break;
                    }
                }
                Err(err) => {
                    let _ = tx.send(Err(err.into()));
                    break;
                }
            }
        }
        let mut rest = Vec::new();
        let _ = reader.read_to_end(&mut rest);
    });

    loop {
        let msg = if let Some(idle) = idle {
            match rx.recv_timeout(idle) {
                Ok(m) => m,
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    bail!(
                        "{}",
                        i18n::tr(
                            Msg::ErrLlmStreamIdle,
                            &[("secs", &idle.as_secs().to_string())],
                        )
                    );
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(m) => m,
                Err(_) => break,
            }
        };
        match msg {
            Ok(None) => break,
            Ok(Some(line)) => {
                if !on_line(line)? {
                    break;
                }
            }
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

fn backoff_ms(attempt: u32) -> u64 {
    200u64.saturating_mul(1u64 << (attempt.saturating_sub(1).min(4)))
}

pub fn is_transient_llm_error(err: &anyhow::Error) -> bool {
    if matches!(
        err.downcast_ref::<AppError>(),
        Some(AppError::LlmUnavailable)
    ) {
        return true;
    }
    if err.downcast_ref::<reqwest::Error>().is_some() {
        return true;
    }
    let msg = format!("{err:#}").to_lowercase();
    if msg.contains("error sending request")
        || msg.contains("connection reset")
        || msg.contains("connection refused")
        || msg.contains("timed out")
        || msg.contains("timeout")
        || msg.contains("broken pipe")
        || msg.contains("connection closed")
        || msg.contains("dns error")
        || msg.contains("network unreachable")
    {
        return true;
    }
    let idle = i18n::tr(Msg::ErrLlmStreamIdle, &[("secs", "")]).to_lowercase();
    let idle_prefix = idle.split('{').next().unwrap_or("").trim();
    if !idle_prefix.is_empty() && msg.contains(idle_prefix) {
        return true;
    }

    if msg.contains("stream idle")
        || msg.contains("стрим без данных")
        || msg.contains("stream ended unexpectedly")
        || msg.contains("стрим оборвался")
    {
        return true;
    }

    if let Some(status) = msg
        .rsplit_once("http ")
        .and_then(|(_, rest)| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|s| s.parse::<u16>().ok())
    {
        if status == 429 || (500..600).contains(&status) {
            return true;
        }
    }
    false
}

impl Llm for OpenaiCompatClient {
    fn complete(&self, system: &str, user: &str) -> Result<String> {
        let messages = vec![ChatMessage::system(system), ChatMessage::user(user)];
        let result = self.chat(&messages, &[], None)?;
        result
            .content
            .ok_or_else(|| anyhow!(i18n::t(Msg::ErrLlmEmptyResponse)))
    }

    fn chat(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
        on_delta: Option<&dyn Fn(&str)>,
    ) -> Result<ChatResult> {
        let want_stream = on_delta.is_some();
        let body = build_body(&self.model, self.max_tokens, messages, tools, want_stream);
        let mut last_err = None;

        for attempt in 1..=CHAT_ATTEMPTS {
            if attempt > 1 {
                warn!(attempt, "повтор chat llm");
                if let Some(cb) = on_delta {
                    cb(STREAM_RESET);
                }
                std::thread::sleep(Duration::from_millis(backoff_ms(attempt - 1)));
            }
            match self.chat_once(&body, want_stream, on_delta) {
                Ok(result) => {
                    if attempt > 1 {
                        info!("llm chat восстановлен после повтора");
                    }
                    return Ok(result);
                }
                Err(err) => {
                    let transient = is_transient_llm_error(&err);
                    if !transient || attempt == CHAT_ATTEMPTS {
                        return Err(err);
                    }
                    warn!(attempt, error = %err, "переходная ошибка llm, повтор");
                    last_err = Some(err);
                }
            }
        }
        Err(last_err.unwrap_or_else(|| anyhow::Error::new(AppError::LlmUnavailable)))
    }
}

#[cfg(test)]
mod transient_tests {
    use super::*;

    #[test]
    fn classifies_idle_and_network() {
        let idle = anyhow!("{}", i18n::tr(Msg::ErrLlmStreamIdle, &[("secs", "120")]));
        assert!(is_transient_llm_error(&idle));
        let truncated = anyhow!("{}", i18n::t(Msg::ErrLlmStreamTruncated));
        assert!(is_transient_llm_error(&truncated));
        let denied = anyhow!(
            "{}",
            i18n::tr(
                Msg::ErrLlmAccessDenied,
                &[("status", "401"), ("detail", "no")],
            )
        );
        assert!(!is_transient_llm_error(&denied));
        let status = anyhow!("{}", i18n::tr(Msg::ErrLlmHttpStatus, &[("status", "503")]));
        assert!(is_transient_llm_error(&status));
    }
}
