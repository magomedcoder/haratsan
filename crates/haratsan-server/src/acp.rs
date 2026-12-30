use crate::client::Client;
use crate::daemon;
use crate::proto::ServerEvent;
use anyhow::{Result, bail};
use haratsan_agent::{ActivityMsg, ConfirmReply};
use haratsan_core::model::AgentMode;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub fn run() -> Result<()> {
    daemon::ensure()?;
    let client = Client::discover()?;
    let (tx, rx) = mpsc::channel::<Value>();
    thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            let line = line.trim().to_string();
            if line.is_empty() {
                continue;
            }
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if tx.send(v).is_err() {
                    break;
                }
            }
        }
    });

    let mut sessions: HashMap<String, PathBuf> = HashMap::new();
    let mut next_out_id = 1u64;
    while let Ok(msg) = rx.recv() {
        if msg.get("method").is_none() {
            continue;
        }
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let id = msg.get("id").cloned();
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        match method {
            "initialize" => {
                reply(
                    &id,
                    json!({
                        "protocolVersion": 1,
                        "agentCapabilities": {
                            "loadSession": true,
                            "promptCapabilities": { "embeddedContext": true }
                        },
                        "agentInfo": {
                            "name": "haratsan",
                            "title": "Haratsan",
                            "version": env!("CARGO_PKG_VERSION")
                        },
                        "authMethods": []
                    }),
                )?;
            }
            "session/new" => {
                let cwd = params.get("cwd").and_then(|v| v.as_str()).unwrap_or(".");
                match client.open_session(PathBuf::from(cwd).as_path(), None) {
                    Ok(view) => {
                        sessions.insert(view.meta.id.clone(), view.meta.workspace.clone());
                        reply(&id, json!({ "sessionId": view.meta.id }))?;
                    }
                    Err(e) => error_reply(&id, -32000, &format!("{e:#}"))?,
                }
            }
            "session/load" => {
                let sid = params
                    .get("sessionId")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                match client.session(sid) {
                    Ok(view) => {
                        sessions.insert(view.meta.id.clone(), view.meta.workspace.clone());
                        replay(&view.meta.id, &view.messages)?;
                        reply(&id, json!({}))?;
                    }
                    Err(e) => error_reply(&id, -32002, &format!("{e:#}"))?,
                }
            }
            "session/prompt" => {
                let sid = params
                    .get("sessionId")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let prompt = prompt_text(params.get("prompt"));
                if let Err(e) = run_prompt(&client, &sid, &prompt, &rx, &mut next_out_id) {
                    if e.to_string().contains("cancelled") {
                        reply(&id, json!({ "stopReason": "cancelled" }))?;
                    } else {
                        error_reply(&id, -32000, &format!("{e:#}"))?;
                    }
                } else {
                    reply(&id, json!({ "stopReason": "end_turn" }))?;
                }
            }
            "session/cancel" => {
                if let Some(sid) = params.get("sessionId").and_then(|v| v.as_str()) {
                    let _ = client.cancel(sid);
                }
            }
            _ => {
                if id.is_some() {
                    error_reply(&id, -32601, "method not found")?;
                }
            }
        }
    }
    Ok(())
}

fn run_prompt(
    client: &Client,
    sid: &str,
    prompt: &str,
    incoming: &Receiver<Value>,
    next_out_id: &mut u64,
) -> Result<()> {
    let after = client.session(sid).map(|v| v.seq).unwrap_or(0);
    let events = client.subscribe(sid, after)?;
    client.prompt(
        sid,
        &crate::proto::PromptReq {
            prompt: prompt.to_string(),
            model: None,
            mode: Some(AgentMode::Coding),
            plan_mode: false,
            perm_mode: None,
            dry_run: false,
        },
    )?;
    let mut tool_n = 0u32;
    loop {
        while let Ok(msg) = incoming.try_recv() {
            handle_during_prompt(client, sid, &msg)?;
        }
        match events.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(ServerEvent::Delta { text, reset, .. }) => {
                if !reset && !text.is_empty() {
                    notify(
                        "session/update",
                        json!({
                            "sessionId": sid,
                            "update": {
                                "sessionUpdate": "agent_message_chunk",
                                "content": { "type": "text", "text": text }
                            }
                        }),
                    )?;
                }
            }
            Ok(ServerEvent::Activity { msg, .. }) => match msg {
                ActivityMsg::ToolStart {
                    name, arguments, ..
                } => {
                    tool_n += 1;
                    notify(
                        "session/update",
                        json!({
                            "sessionId": sid,
                            "update": {
                                "sessionUpdate": "tool_call",
                                "toolCallId": format!("call_{tool_n}"),
                                "title": name,
                                "name": name,
                                "kind": "other",
                                "status": "in_progress",
                                "rawInput": arguments
                            }
                        }),
                    )?;
                }
                ActivityMsg::ToolDiff { path, diff } => {
                    notify(
                        "session/update",
                        json!({
                            "sessionId": sid,
                            "update": {
                                "sessionUpdate": "tool_call_update",
                                "toolCallId": format!("call_{tool_n}"),
                                "status": "completed",
                                "content": [{
                                    "type": "diff",
                                    "path": path,
                                    "newText": diff
                                }]
                            }
                        }),
                    )?;
                }
                _ => {}
            },
            Ok(ServerEvent::Permission { id, ask, .. }) => {
                let req_id = *next_out_id;
                *next_out_id += 1;
                request(
                    req_id,
                    "session/request_permission",
                    json!({
                        "sessionId": sid,
                        "toolCall": {
                            "toolCallId": format!("call_{tool_n}"),
                            "title": ask.tool,
                            "rawInput": ask.preview
                        },
                        "options": [
                            { "optionId": "allow-once", "name": "Allow once", "kind": "allow_once" },
                            { "optionId": "allow-always", "name": "Allow session", "kind": "allow_always" },
                            { "optionId": "reject-once", "name": "Reject", "kind": "reject_once" }
                        ]
                    }),
                )?;
                let reply = wait_permission_reply(incoming, req_id, client, sid)?;
                client.permission(sid, &id, reply)?;
            }
            Ok(ServerEvent::Askpass { id, prompt, .. }) => {
                let _ = (id, prompt);
            }
            Ok(ServerEvent::Outcome { outcome, .. }) => {
                if outcome.cancelled {
                    bail!("cancelled");
                }
                return Ok(());
            }
            Ok(ServerEvent::Error { error, .. }) => bail!("{error}"),
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => bail!("event stream closed"),
        }
    }
}

fn handle_during_prompt(client: &Client, sid: &str, msg: &Value) -> Result<()> {
    if msg.get("method").and_then(|m| m.as_str()) == Some("session/cancel") {
        let _ = client.cancel(sid);
    }
    Ok(())
}

fn wait_permission_reply(
    incoming: &Receiver<Value>,
    req_id: u64,
    client: &Client,
    sid: &str,
) -> Result<ConfirmReply> {
    loop {
        let msg = incoming.recv()?;
        handle_during_prompt(client, sid, &msg)?;
        if msg.get("id").and_then(|v| v.as_u64()) == Some(req_id)
            || msg.get("id").and_then(|v| v.as_i64()) == Some(req_id as i64)
        {
            let outcome = msg
                .pointer("/result/outcome/outcome")
                .and_then(|v| v.as_str());
            if outcome == Some("cancelled") {
                return Ok(ConfirmReply::Deny);
            }
            let option = msg
                .pointer("/result/outcome/optionId")
                .and_then(|v| v.as_str())
                .unwrap_or("reject-once");
            return Ok(match option {
                "allow-once" => ConfirmReply::AllowOnce,
                "allow-always" => ConfirmReply::AllowSession,
                _ => ConfirmReply::Deny,
            });
        }
    }
}

fn prompt_text(prompt: Option<&Value>) -> String {
    let Some(Value::Array(blocks)) = prompt else {
        return String::new();
    };
    let mut out = String::new();
    for block in blocks {
        match block.get("type").and_then(|v| v.as_str()) {
            Some("text") => {
                if let Some(t) = block.get("text").and_then(|v| v.as_str()) {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(t);
                }
            }
            Some("resource") => {
                if let Some(t) = block.pointer("/resource/text").and_then(|v| v.as_str()) {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(t);
                }
            }
            _ => {}
        }
    }
    out
}

fn replay(session_id: &str, messages: &[haratsan_providers::ChatMessage]) -> Result<()> {
    for msg in messages {
        let Some(text) = msg.content.as_deref() else {
            continue;
        };
        let kind = match msg.role.as_str() {
            "user" => "user_message_chunk",
            "assistant" => "agent_message_chunk",
            _ => continue,
        };
        notify(
            "session/update",
            json!({
                "sessionId": session_id,
                "update": {
                    "sessionUpdate": kind,
                    "content": { "type": "text", "text": text }
                }
            }),
        )?;
    }
    Ok(())
}

fn reply(id: &Option<Value>, result: Value) -> Result<()> {
    let Some(id) = id else {
        return Ok(());
    };
    write_msg(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn error_reply(id: &Option<Value>, code: i64, message: &str) -> Result<()> {
    let Some(id) = id else {
        return Ok(());
    };
    write_msg(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    }))
}

fn notify(method: &str, params: Value) -> Result<()> {
    write_msg(&json!({ "jsonrpc": "2.0", "method": method, "params": params }))
}

fn request(id: u64, method: &str, params: Value) -> Result<()> {
    write_msg(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params
    }))
}

fn write_msg(value: &Value) -> Result<()> {
    let mut stdout = io::stdout();
    writeln!(stdout, "{}", serde_json::to_string(value)?)?;
    stdout.flush()?;
    Ok(())
}
