use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

struct StdioSession {
    child: Child,
    stdin: ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
    next_id: u64,
    initialized: bool,
}

impl StdioSession {
    fn spawn(command: &str, args: &[String]) -> Result<Self> {
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("spawn MCP stdio `{command}`"))?;
        let stdin = child.stdin.take().context("MCP stdio stdin")?;
        let stdout = child.stdout.take().context("MCP stdio stdout")?;
        Ok(Self {
            child,
            stdin,
            reader: BufReader::new(stdout),
            next_id: 1,
            initialized: false,
        })
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let body = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        writeln!(self.stdin, "{body}").context("write MCP stdio request")?;
        self.stdin.flush().context("flush MCP stdio")?;

        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            if std::time::Instant::now() > deadline {
                bail!("MCP stdio timeout waiting for id={id}");
            }
            let mut line = String::new();
            let n = self.reader.read_line(&mut line).context("read MCP stdio")?;
            if n == 0 {
                bail!("MCP stdio EOF");
            }
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(line).context("parse MCP stdio JSON")?;
            if v.get("id").and_then(|x| x.as_u64()) == Some(id)
                || v.get("id").and_then(|x| x.as_i64()) == Some(id as i64)
            {
                if let Some(err) = v.get("error") {
                    bail!("MCP stdio error: {err}");
                }
                return Ok(v.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    fn ensure_initialized(&mut self) -> Result<()> {
        if self.initialized {
            return Ok(());
        }
        let _ = self.request(
            "initialize",
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {
                    "name": "haratsan",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }),
        )?;
        let note = json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized",
            "params": {}
        });
        let _ = writeln!(self.stdin, "{note}");
        let _ = self.stdin.flush();
        self.initialized = true;
        Ok(())
    }
}

impl Drop for StdioSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn sessions() -> &'static Mutex<HashMap<String, StdioSession>> {
    static SESSIONS: OnceLock<Mutex<HashMap<String, StdioSession>>> = OnceLock::new();
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn session_key(command: &str, args: &[String]) -> String {
    format!("{command}\0{}", args.join("\0"))
}

pub fn list_tools_stdio(command: &str, args: &[String]) -> Result<Vec<Value>> {
    let key = session_key(command, args);
    let mut map = sessions().lock().expect("mcp stdio lock");
    let session = match map.get_mut(&key) {
        Some(s) => s,
        None => {
            let session = StdioSession::spawn(command, args)?;
            map.insert(key.clone(), session);
            map.get_mut(&key).expect("just inserted")
        }
    };
    session.ensure_initialized()?;
    let result = session.request("tools/list", json!({}))?;
    Ok(result
        .get("tools")
        .and_then(|t| t.as_array())
        .cloned()
        .unwrap_or_default())
}

pub fn call_tool_stdio(
    command: &str,
    args: &[String],
    name: &str,
    arguments: Value,
) -> Result<Value> {
    let key = session_key(command, args);
    let mut map = sessions().lock().expect("mcp stdio lock");
    let session = match map.get_mut(&key) {
        Some(s) => s,
        None => {
            let session = StdioSession::spawn(command, args)?;
            map.insert(key.clone(), session);
            map.get_mut(&key).expect("just inserted")
        }
    };
    session.ensure_initialized()?;
    session.request(
        "tools/call",
        json!({
            "name": name,
            "arguments": arguments,
        }),
    )
}
