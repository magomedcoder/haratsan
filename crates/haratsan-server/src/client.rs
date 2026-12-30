use crate::http::{self, Endpoint};
use crate::paths::{self, read_info};
use crate::proto::{
    AskpassReq, OpenSessionReq, PermissionReq, PromptReq, ServerEvent, SessionView, SteerReq,
};
use anyhow::{Context, Result, bail};
use haratsan_agent::ConfirmReply;
use haratsan_agent::session_store::SessionMeta;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Client {
    endpoint: Endpoint,
}

impl Client {
    pub fn connect(url: &str) -> Result<Self> {
        let endpoint = if url.trim().is_empty() {
            discover_endpoint()?
        } else {
            Endpoint::parse(url)?
        };
        let client = Self { endpoint };
        client.list_sessions()?;
        Ok(client)
    }

    pub fn discover() -> Result<Self> {
        Self::connect("")
    }

    pub fn open_session(&self, workspace: &Path, session_id: Option<&str>) -> Result<SessionView> {
        let body = serde_json::to_vec(&OpenSessionReq {
            workspace: workspace.to_path_buf(),
            session_id: session_id.map(str::to_string),
        })?;
        self.json("POST", "/v1/sessions", Some(&body))
    }

    pub fn session(&self, id: &str) -> Result<SessionView> {
        self.json("GET", &format!("/v1/sessions/{id}"), None)
    }

    pub fn list_sessions(&self) -> Result<Vec<SessionMeta>> {
        self.json("GET", "/v1/sessions", None)
    }

    pub fn prompt(&self, id: &str, req: &PromptReq) -> Result<()> {
        let body = serde_json::to_vec(req)?;
        let resp = http::request(
            &self.endpoint,
            "POST",
            &format!("/v1/sessions/{id}/prompt"),
            Some(&body),
        )?;
        if resp.status != 202 && resp.status != 200 {
            bail!("{}", String::from_utf8_lossy(&resp.body));
        }
        Ok(())
    }

    pub fn steer(&self, id: &str, text: &str) -> Result<()> {
        let body = serde_json::to_vec(&SteerReq {
            text: text.to_string(),
        })?;
        self.ok("POST", &format!("/v1/sessions/{id}/steer"), Some(&body))
    }

    pub fn cancel(&self, id: &str) -> Result<()> {
        self.ok("POST", &format!("/v1/sessions/{id}/cancel"), Some(b"{}"))
    }

    pub fn permission(&self, id: &str, perm_id: &str, reply: ConfirmReply) -> Result<()> {
        let body = serde_json::to_vec(&PermissionReq {
            id: perm_id.to_string(),
            reply,
        })?;
        self.ok(
            "POST",
            &format!("/v1/sessions/{id}/permission"),
            Some(&body),
        )
    }

    pub fn askpass(&self, id: &str, answer: Option<String>) -> Result<()> {
        let body = serde_json::to_vec(&AskpassReq {
            id: id.to_string(),
            answer,
        })?;
        self.ok("POST", "/v1/askpass", Some(&body))
    }

    pub fn subscribe(&self, id: &str, after: u64) -> Result<Receiver<ServerEvent>> {
        let path = format!("/v1/sessions/{id}/events?after={after}");
        let mut reader = http::open_sse(&self.endpoint, &path)?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            while let Ok(Some(data)) = http::read_sse_data(&mut reader) {
                if let Ok(ev) = serde_json::from_str::<ServerEvent>(&data) {
                    if tx.send(ev).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(rx)
    }

    pub fn wait_outcome(&self, id: &str, after: u64) -> Result<haratsan_agent::AgentOutcome> {
        let rx = self.subscribe(id, after)?;
        loop {
            match rx.recv_timeout(Duration::from_secs(3600)) {
                Ok(ServerEvent::Outcome { outcome, .. }) => return Ok(outcome),
                Ok(ServerEvent::Error { error, .. }) => bail!("{error}"),
                Ok(_) => {}
                Err(_) => bail!("daemon event stream closed"),
            }
        }
    }

    fn json<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: Option<&[u8]>,
    ) -> Result<T> {
        let resp = http::request(&self.endpoint, method, path, body)?;
        if resp.status != 200 {
            bail!("{}", String::from_utf8_lossy(&resp.body));
        }
        Ok(serde_json::from_slice(&resp.body)?)
    }

    fn ok(&self, method: &str, path: &str, body: Option<&[u8]>) -> Result<()> {
        let resp = http::request(&self.endpoint, method, path, body)?;
        if resp.status != 200 {
            bail!("{}", String::from_utf8_lossy(&resp.body));
        }
        Ok(())
    }
}

pub fn daemon_alive() -> bool {
    Client::discover().is_ok()
}

pub fn discover_endpoint() -> Result<Endpoint> {
    let info = read_info().context("daemon is not running")?;
    #[cfg(unix)]
    if let Some(sock) = info.socket.as_deref() {
        if Path::new(sock).exists() {
            let ep = Endpoint::Unix { path: sock.into() };
            if crate::runtime::endpoint_ok(&ep) {
                return Ok(ep);
            }
        }
    }
    let ep = Endpoint::parse(&info.http)?;
    if crate::runtime::endpoint_ok(&ep) {
        return Ok(ep);
    }
    bail!("daemon is not running")
}

pub fn stop_daemon() -> Result<()> {
    let client = Client::discover()?;
    let _ = http::request(&client.endpoint, "POST", "/v1/stop", Some(b"{}"));
    for _ in 0..20 {
        if !daemon_alive() {
            paths::clear_info();
            return Ok(());
        }
        thread::sleep(Duration::from_millis(50));
    }
    paths::clear_info();
    Ok(())
}
