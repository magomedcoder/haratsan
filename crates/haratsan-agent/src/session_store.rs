use crate::session::AgentSession;
use anyhow::{Result, bail};
use haratsan_core::db::{self, MessageRow, SessionRow};
use haratsan_core::i18n::{self, Msg};
use haratsan_providers::{ChatMessage, Usage};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMeta {
    pub id: String,
    pub workspace: PathBuf,
    #[serde(default)]
    pub branch: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
    #[serde(default)]
    pub title: String,
}

impl SessionMeta {
    pub fn touch(&mut self) {
        self.updated_at = now_secs();
        if self.branch.is_none() {
            self.branch = git_branch(&self.workspace);
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn new_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    nanos.hash(&mut h);
    std::process::id().hash(&mut h);
    format!("{nanos:016x}{:016x}", h.finish())
}

fn git_branch(workspace: &Path) -> Option<String> {
    let out = Command::new("git")
        .args([
            "-C",
            &workspace.display().to_string(),
            "rev-parse",
            "--abbrev-ref",
            "HEAD",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() || s == "HEAD" {
        None
    } else {
        Some(s)
    }
}

fn canonicalize_workspace(workspace: &Path) -> PathBuf {
    workspace
        .canonicalize()
        .unwrap_or_else(|_| workspace.to_path_buf())
}

fn meta_from_row(row: SessionRow) -> SessionMeta {
    SessionMeta {
        id: row.id,
        workspace: row.workspace,
        branch: row.branch,
        created_at: row.created_at,
        updated_at: row.updated_at,
        title: row.title,
    }
}

fn session_from_rows(row: &SessionRow, messages: Vec<MessageRow>) -> AgentSession {
    AgentSession {
        messages: messages.into_iter().map(message_from_row).collect(),
        usage: Usage {
            prompt_tokens: row.prompt_tokens as u32,
            completion_tokens: row.completion_tokens as u32,
        },
        turns: row.turns,
        tool_calls: row.tool_calls,
    }
}

fn message_from_row(row: MessageRow) -> ChatMessage {
    ChatMessage {
        role: row.role,
        content: row.content,
        tool_calls: row
            .tool_calls
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok()),
        tool_call_id: row.tool_call_id,
        name: row.name,
    }
}

fn message_to_row(msg: &ChatMessage) -> MessageRow {
    MessageRow {
        role: msg.role.clone(),
        content: msg.content.clone(),
        tool_calls: msg
            .tool_calls
            .as_ref()
            .and_then(|c| serde_json::to_string(c).ok()),
        tool_call_id: msg.tool_call_id.clone(),
        name: msg.name.clone(),
    }
}

fn row_from(meta: &SessionMeta, session: &AgentSession) -> SessionRow {
    SessionRow {
        id: meta.id.clone(),
        workspace: meta.workspace.clone(),
        branch: meta.branch.clone(),
        created_at: meta.created_at,
        updated_at: meta.updated_at,
        title: meta.title.clone(),
        parent_id: None,
        prompt_tokens: session.usage.prompt_tokens as u64,
        completion_tokens: session.usage.completion_tokens as u64,
        turns: session.turns,
        tool_calls: session.tool_calls,
    }
}

pub fn read_meta(id: &str) -> Result<SessionMeta> {
    let row = db::session_get(id)?
        .ok_or_else(|| anyhow::anyhow!("{}", i18n::tr(Msg::SessionIdNoMatch, &[("prefix", id)])))?;
    Ok(meta_from_row(row))
}

pub fn set_active(workspace: &Path, id: &str) -> Result<()> {
    db::focus_set(workspace, id)
}

pub fn active_id(workspace: &Path) -> Option<String> {
    let id = db::focus_get(workspace).ok().flatten()?;
    db::session_get(&id).ok().flatten().map(|r| r.id)
}

pub fn create(workspace: &Path) -> Result<(SessionMeta, AgentSession)> {
    let workspace = canonicalize_workspace(workspace);
    let id = new_id();
    let now = now_secs();
    let meta = SessionMeta {
        id: id.clone(),
        workspace: workspace.clone(),
        branch: git_branch(&workspace),
        created_at: now,
        updated_at: now,
        title: String::new(),
    };
    let session = AgentSession::new();
    db::session_insert(&row_from(&meta, &session))?;
    db::messages_replace(&id, &[])?;
    set_active(&workspace, &id)?;
    Ok((meta, session))
}

pub fn save(id: &str, session: &AgentSession) -> Result<()> {
    let mut meta = read_meta(id)?;
    meta.touch();
    if meta.title.is_empty() {
        meta.title = title_from_session(session);
    }
    db::session_update_meta(&row_from(&meta, session))?;
    let rows: Vec<MessageRow> = session.messages.iter().map(message_to_row).collect();
    db::messages_replace(id, &rows)?;
    Ok(())
}

fn title_from_session(session: &AgentSession) -> String {
    session
        .messages
        .iter()
        .find(|m| m.role == "user")
        .and_then(|m| m.content.as_deref())
        .map(|c| {
            let line = c.lines().next().unwrap_or(c).trim();
            let mut t = line.chars().take(48).collect::<String>();
            if line.chars().count() > 48 {
                t.push('…');
            }
            t
        })
        .unwrap_or_default()
}

pub fn load(id: &str) -> Result<(SessionMeta, AgentSession)> {
    let row = db::session_get(id)?
        .ok_or_else(|| anyhow::anyhow!("{}", i18n::tr(Msg::SessionIdNoMatch, &[("prefix", id)])))?;
    let messages = db::messages_load(id)?;
    let meta = meta_from_row(row.clone());
    Ok((meta, session_from_rows(&row, messages)))
}

pub fn delete(id: &str) -> Result<()> {
    db::session_delete(id)
}

pub fn resolve_id(prefix: &str) -> Result<String> {
    let prefix = prefix.trim();
    if prefix.is_empty() {
        bail!("{}", i18n::t(Msg::SessionIdEmpty));
    }
    if db::session_get(prefix)?.is_some() {
        return Ok(prefix.to_string());
    }
    let mut hits = list_all()?
        .into_iter()
        .filter(|m| m.id.starts_with(prefix))
        .collect::<Vec<_>>();
    match hits.len() {
        0 => bail!("{}", i18n::tr(Msg::SessionIdNoMatch, &[("prefix", prefix)])),
        1 => Ok(hits.remove(0).id),
        _ => bail!(
            "{}",
            i18n::tr(
                Msg::SessionIdAmbiguous,
                &[("prefix", prefix), ("n", &hits.len().to_string())]
            )
        ),
    }
}

pub fn list_all() -> Result<Vec<SessionMeta>> {
    Ok(db::session_list()?.into_iter().map(meta_from_row).collect())
}

pub fn list_for_workspace(workspace: &Path) -> Result<Vec<SessionMeta>> {
    let workspace = canonicalize_workspace(workspace);
    Ok(list_all()?
        .into_iter()
        .filter(|m| canonicalize_workspace(&m.workspace) == workspace)
        .collect())
}

pub fn open_for_workspace(workspace: &Path) -> Result<(SessionMeta, AgentSession)> {
    let workspace = canonicalize_workspace(workspace);
    if let Some(id) = active_id(&workspace) {
        let (meta, session) = load(&id)?;
        set_active(&workspace, &id)?;
        return Ok((meta, session));
    }
    if let Some(meta) = list_for_workspace(&workspace)?.into_iter().next() {
        let (_, session) = load(&meta.id)?;
        set_active(&workspace, &meta.id)?;
        return Ok((meta, session));
    }
    create(&workspace)
}

pub fn clear_messages(id: &str) -> Result<()> {
    save(id, &AgentSession::new())
}

#[derive(Debug, Clone)]
pub enum PruneSpec {
    Id(String),
    Workspace(PathBuf),
    OlderThanDays(u64),
    All,
}

pub fn prune(spec: PruneSpec) -> Result<usize> {
    let mut n = 0usize;
    match spec {
        PruneSpec::Id(id) => {
            let id = resolve_id(&id)?;
            delete(&id)?;
            n = 1;
        }
        PruneSpec::Workspace(ws) => {
            for meta in list_for_workspace(&ws)? {
                delete(&meta.id)?;
                n += 1;
            }
        }
        PruneSpec::OlderThanDays(days) => {
            let cutoff = now_secs().saturating_sub(days.saturating_mul(86400));
            for meta in list_all()? {
                if meta.updated_at < cutoff {
                    delete(&meta.id)?;
                    n += 1;
                }
            }
        }
        PruneSpec::All => {
            for meta in list_all()? {
                delete(&meta.id)?;
                n += 1;
            }
        }
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_list_save_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let ws = dir.path().join("proj");
        std::fs::create_dir_all(&ws).unwrap();

        haratsan_core::config::with_haratsan_home(&home, || {
            let (meta, mut session) = create(&ws).unwrap();
            assert_eq!(active_id(&ws).as_deref(), Some(meta.id.as_str()));
            session
                .messages
                .push(haratsan_providers::ChatMessage::user("hello world"));
            save(&meta.id, &session).unwrap();

            let listed = list_for_workspace(&ws).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].id, meta.id);

            let (meta2, session2) = open_for_workspace(&ws).unwrap();
            assert_eq!(meta2.id, meta.id);
            assert_eq!(session2.messages.len(), 1);
            assert!(meta2.title.contains("hello"));

            let (meta3, _) = create(&ws).unwrap();
            assert_ne!(meta3.id, meta.id);
            assert_eq!(list_for_workspace(&ws).unwrap().len(), 2);

            assert_eq!(prune(PruneSpec::Workspace(ws.clone())).unwrap(), 2);
            assert!(list_for_workspace(&ws).unwrap().is_empty());
        });
    }
}
