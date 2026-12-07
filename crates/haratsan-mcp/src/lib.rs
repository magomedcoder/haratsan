mod stdio;

use anyhow::{Context, Result, bail};
use haratsan_core::config::{McpConfig, McpServerConfig, haratsan_home};
use haratsan_core::i18n::{self, Msg};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;

const RESULT_CAP: usize = 20_000;

fn truncate_chars(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

fn build_client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(Into::into)
}

fn post_json(url: &str, body: &Value, headers: &BTreeMap<String, String>) -> Result<Value> {
    let client = build_client()?;
    let mut req = client
        .post(url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .json(body);
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let resp = req.send()?;
    if !resp.status().is_success() {
        bail!("MCP HTTP {}", resp.status());
    }
    Ok(resp.json()?)
}

pub fn initialize(url: &str, headers: &BTreeMap<String, String>) -> Result<()> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {
                "name": "haratsan",
                "version": env!("CARGO_PKG_VERSION"),
            }
        }
    });
    let v = post_json(url, &body, headers)?;
    if v.get("error").is_some() {
        bail!("MCP initialize error: {}", v["error"]);
    }
    Ok(())
}

pub fn list_tools(url: &str, headers: &BTreeMap<String, String>) -> Result<Vec<Value>> {
    let _ = initialize(url, headers);
    let body = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {}
    });
    let v = post_json(url, &body, headers)?;
    let tools = v
        .pointer("/result/tools")
        .and_then(|t| t.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(tools)
}

pub fn call_tool(
    url: &str,
    headers: &BTreeMap<String, String>,
    name: &str,
    arguments: Value,
    max_chars: usize,
) -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {"name": name, "arguments": arguments}
    });
    let mut req = client
        .post(url)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .json(&body);
    for (k, v) in headers {
        req = req.header(k.as_str(), v.as_str());
    }
    let resp = req.send()?;
    if !resp.status().is_success() {
        bail!("MCP tools/call HTTP {}", resp.status());
    }
    let v: Value = resp.json()?;
    if let Some(err) = v.get("error") {
        bail!("MCP error: {err}");
    }
    let cap = if max_chars == 0 {
        RESULT_CAP
    } else {
        max_chars
    };
    Ok(truncate_chars(&v["result"].to_string(), cap))
}

pub fn discover_tools(url: &str, headers: &BTreeMap<String, String>) -> Result<Vec<Value>> {
    list_tools(url, headers)
}

pub fn approval_doc() -> &'static str {
    i18n::t(Msg::McpApprovalDoc)
}

pub fn normalize_approval_mode(mode: &str) -> Result<String> {
    let m = mode.trim().to_ascii_lowercase();
    match m.as_str() {
        "once" | "always" | "never" => Ok(m),
        _ => bail!(
            "{}",
            i18n::tr(Msg::McpApprovalInvalid, &[("doc", approval_doc())])
        ),
    }
}

pub fn persist_mcp_config(cfg: &McpConfig) -> Result<()> {
    let home = haratsan_home();
    fs::create_dir_all(&home).context("create haratsan home")?;
    let path = home.join("haratsan.toml");
    let mut table: toml::Table = if path.is_file() {
        let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        text.parse().unwrap_or_else(|_| toml::Table::new())
    } else {
        toml::Table::new()
    };
    let mcp_value =
        toml::Value::try_from(cfg.clone()).context("serialize [mcp] for haratsan.toml")?;
    table.insert("mcp".into(), mcp_value);
    let out = toml::to_string_pretty(&table).context("encode haratsan.toml")?;
    let tmp = home.join("haratsan.toml.tmp");
    fs::write(&tmp, &out).with_context(|| format!("write {}", tmp.display()))?;
    fs::rename(&tmp, &path).with_context(|| format!("commit {}", path.display()))?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct DynamicToolDescriptor {
    pub exposed_name: String,
    pub server_name: String,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub tool_name: String,
    pub description: String,
    pub parameters: Value,
    pub approval_mode: String,
}

fn server_disabled(mcp: &McpConfig, name: &str) -> bool {
    mcp.disabled.iter().any(|d| d == name)
}

fn expose_name(server_name: &str, tool_name: &str) -> String {
    format!("mcp_{server_name}_{tool_name}")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect()
}

pub fn discover_dynamic_tools(mcp: &McpConfig) -> Vec<DynamicToolDescriptor> {
    if !mcp.enabled {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (name, server) in &mcp.servers {
        if server_disabled(mcp, name) {
            continue;
        }
        if let Ok(defs) = list_tools(&server.url, &server.headers) {
            out.extend(descriptor_defs(name, server, defs));
fn list_tools_for_server(server: &McpServerConfig) -> Result<Vec<Value>> {
    if server.is_stdio() {
        let cmd = server.command.as_deref().unwrap_or("");
        stdio::list_tools_stdio(cmd, &server.args)
    } else if server.is_http() {
        list_tools(&server.url, &server.headers)
    } else {
        bail!("MCP server has neither url nor command")
    }
}

pub fn call_tool_for_transport(
    transport: &McpTransport,
    name: &str,
    arguments: Value,
    max_chars: usize,
) -> Result<String> {
    match transport {
        McpTransport::Http { url, headers } => call_tool(url, headers, name, arguments, max_chars),
        McpTransport::Stdio { command, args } => {
            let result = stdio::call_tool_stdio(command, args, name, arguments)?;
            let cap = if max_chars == 0 {
                RESULT_CAP
            } else {
                max_chars
            };
            Ok(truncate_chars(&result.to_string(), cap))
        }
    }
}

pub fn discover_dynamic_tools(mcp: &McpConfig) -> Vec<DynamicToolDescriptor> {
    if !mcp.enabled {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (name, server) in &mcp.servers {
        if server_disabled(mcp, name) {
            continue;
        }
        if let Ok(defs) = list_tools_for_server(server) {
            out.extend(descriptor_defs(name, server, defs));
        }
    }
    out
}

fn descriptor_defs(
    server_name: &str,
    server: &McpServerConfig,
    defs: Vec<Value>,
) -> Vec<DynamicToolDescriptor> {
    let transport = if server.is_stdio() {
        McpTransport::Stdio {
            command: server.command.clone().unwrap_or_default(),
            args: server.args.clone(),
        }
    } else {
        McpTransport::Http {
            url: server.url.clone(),
            headers: server.headers.clone(),
        }
    };
    let mut out = Vec::new();
    for def in defs {
        let tool_name = def
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("tool")
            .to_string();
        let desc = def
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("MCP tool")
            .to_string();
        let schema = def
            .get("inputSchema")
            .cloned()
            .unwrap_or_else(|| json!({"type":"object","properties":{}}));
        out.push(DynamicToolDescriptor {
            exposed_name: expose_name(server_name, &tool_name),
            server_name: server_name.to_string(),
            transport: transport.clone(),
        return i18n::t(Msg::McpDisabled).to_string();
    }
    let mut lines = vec![i18n::t(Msg::McpServersHeader).to_string()];
    let mut required_errors = Vec::new();
    for (name, s) in &mcp.servers {
        if server_disabled(mcp, name) {
            lines.push(i18n::tr(Msg::McpServerDisabled, &[("name", name)]));
            continue;
        }
        let probe = list_tools(&s.url, &s.headers)
            .map(|t| i18n::tr(Msg::McpProbeOk, &[("n", &t.len().to_string())]))
            .unwrap_or_else(|e| {
                let err = format!("{e:#}");
                let msg = i18n::tr(Msg::McpProbeFail, &[("err", &err)]);
                if mcp.required.iter().any(|r| r == name) {
                    required_errors.push(i18n::tr(
                        Msg::McpRequiredFailed,
                        &[("name", name), ("err", &err)],
                    ));
                }
        let endpoint = if s.is_stdio() {
            format!(
                "stdio:{} {}",
                s.command.as_deref().unwrap_or(""),
                s.args.join(" ")
            )
        } else {
            s.url.clone()
        };
        let probe = list_tools_for_server(s)
            .map(|t| i18n::tr(Msg::McpProbeOk, &[("n", &t.len().to_string())]))
            .unwrap_or_else(|e| {
                let err = format!("{e:#}");
                let msg = i18n::tr(Msg::McpProbeFail, &[("err", &err)]);
                if mcp.required.iter().any(|r| r == name) {
                    required_errors.push(i18n::tr(
                        Msg::McpRequiredFailed,
                        &[("name", name), ("err", &err)],
                    ));
                }
                msg
            });
        lines.push(i18n::tr(
            Msg::McpServerLine,
            &[("name", name), ("url", &endpoint), ("probe", &probe)],
            }
        }
    }
    lines.join("\n")
}

pub fn refresh_hint() -> String {
    i18n::t(Msg::McpRefreshHint).to_string()
}

pub fn handle_mcp_slash(mcp: &mut McpConfig, rest: &str) -> String {
    let rest = rest.trim();
    if rest.is_empty() || rest == "list" {
        return status_report(mcp);
    }
    let mut parts = rest.split_whitespace();
    let sub = parts.next().unwrap_or("");
    match sub {
        "list" | "status" => status_report(mcp),
        "refresh" => refresh_hint(),
        "add" => {
            let name = parts.next().unwrap_or("");
            let url = parts.next().unwrap_or("");
            if name.is_empty() || url.is_empty() {
                return i18n::tr(Msg::McpUsageAdd, &[("doc", approval_doc())]);
            }
            let approval = match normalize_approval_mode(parts.next().unwrap_or("once")) {
                Ok(m) => m,
                Err(e) => return format!("{e:#}"),
            };
            mcp.servers.insert(
                name.to_string(),
                McpServerConfig {
                    url: url.to_string(),
                    approval_mode: approval,
                    headers: BTreeMap::new(),
                },
            );
            mcp.enabled = true;
            match persist_mcp_config(mcp) {
                Ok(()) => i18n::tr(Msg::McpAdded, &[("name", name), ("url", url)]),
                Err(e) => i18n::tr(
                    Msg::McpAddedMemory,
                    &[("name", name), ("err", &format!("{e:#}"))],
                ),
                    command: None,
                    args: Vec::new(),
            }
        }
        "remove" => {
            let name = parts.next().unwrap_or("");
            if name.is_empty() {
                return i18n::t(Msg::McpUsageRemove).to_string();
            }
            if mcp.servers.remove(name).is_some() {
                match persist_mcp_config(mcp) {
                    Ok(()) => i18n::tr(Msg::McpRemoved, &[("name", name)]),
                    Err(e) => i18n::tr(
                        Msg::McpRemovedMemory,
                        &[("name", name), ("err", &format!("{e:#}"))],
                    ),
                }
            } else {
                i18n::tr(Msg::McpNoServer, &[("name", name)])
            }
        }
        other => i18n::tr(Msg::McpUnknownSub, &[("sub", other)]),
    }
}
