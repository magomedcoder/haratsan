use crate::config::haratsan_home;
use crate::store::project_key;
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const SCHEMA_VERSION: i32 = 1;

struct Slot {
    path: PathBuf,
    conn: Connection,
}

fn slot() -> &'static Mutex<Option<Slot>> {
    static SLOT: OnceLock<Mutex<Option<Slot>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

pub(crate) fn path() -> PathBuf {
    haratsan_home().join("haratsan.db")
}

pub fn reset() {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn ensure() -> Result<()> {
    with_conn(|_| Ok(()))
}

fn with_conn<T>(f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    let mut guard = slot().lock().unwrap_or_else(|e| e.into_inner());
    let db_path = path();
    let reopen = guard.as_ref().is_none_or(|s| s.path != db_path);
    if reopen {
        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = open_conn(&db_path)?;
        *guard = Some(Slot {
            path: db_path,
            conn,
        });
    }
    let slot = guard.as_mut().expect("db slot");
    f(&slot.conn)
}

fn open_conn(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path).with_context(|| format!("open {}", path.display()))?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "busy_timeout", 5000)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    migrate(&conn)?;
    conn.execute_batch("DROP TABLE IF EXISTS messages_fts;")?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<()> {
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version >= SCHEMA_VERSION {
        return Ok(());
    }
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY,
            workspace TEXT NOT NULL,
            branch TEXT,
            title TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            parent_id TEXT,
            prompt_tokens INTEGER NOT NULL DEFAULT 0,
            completion_tokens INTEGER NOT NULL DEFAULT 0,
            turns INTEGER NOT NULL DEFAULT 0,
            tool_calls INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS sessions_workspace_updated
            ON sessions(workspace, updated_at);
        CREATE INDEX IF NOT EXISTS sessions_parent ON sessions(parent_id);

        CREATE TABLE IF NOT EXISTS messages (
            session_id TEXT NOT NULL,
            seq INTEGER NOT NULL,
            role TEXT NOT NULL,
            content TEXT,
            tool_calls TEXT,
            tool_call_id TEXT,
            name TEXT,
            PRIMARY KEY (session_id, seq),
            FOREIGN KEY (session_id) REFERENCES sessions(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS workspace_focus (
            workspace_hash TEXT PRIMARY KEY,
            session_id TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS recents (
            path TEXT PRIMARY KEY,
            opened_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS permissions (
            scope TEXT NOT NULL,
            scope_id TEXT NOT NULL,
            rule TEXT NOT NULL,
            decision TEXT NOT NULL,
            PRIMARY KEY (scope, scope_id, rule)
        );

        CREATE TABLE IF NOT EXISTS audit (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            workspace_hash TEXT NOT NULL,
            session_id TEXT,
            ts INTEGER NOT NULL,
            kind TEXT NOT NULL,
            tool TEXT,
            target TEXT,
            result TEXT,
            payload TEXT
        );
        CREATE INDEX IF NOT EXISTS audit_workspace_ts ON audit(workspace_hash, ts);

        CREATE TABLE IF NOT EXISTS turn_events (
            session_id TEXT NOT NULL,
            seq INTEGER NOT NULL,
            ts INTEGER NOT NULL,
            kind TEXT NOT NULL,
            payload TEXT NOT NULL,
            PRIMARY KEY (session_id, seq)
        );
        CREATE INDEX IF NOT EXISTS turn_events_session_seq ON turn_events(session_id, seq);

        CREATE TABLE IF NOT EXISTS pipeline_state (
            workspace_hash TEXT NOT NULL,
            kind TEXT NOT NULL,
            body TEXT NOT NULL,
            PRIMARY KEY (workspace_hash, kind)
        );

        CREATE TABLE IF NOT EXISTS pipeline_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            workspace_hash TEXT NOT NULL,
            kind TEXT NOT NULL,
            ts INTEGER NOT NULL,
            payload TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS ssh_sessions (
            workspace_hash TEXT NOT NULL,
            host TEXT NOT NULL,
            payload TEXT NOT NULL,
            PRIMARY KEY (workspace_hash, host)
        );

        CREATE TABLE IF NOT EXISTS checkpoints (
            workspace_hash TEXT NOT NULL,
            session_id TEXT,
            turn_id INTEGER NOT NULL,
            prompt TEXT NOT NULL,
            started_at INTEGER NOT NULL,
            finished INTEGER NOT NULL DEFAULT 0,
            git INTEGER NOT NULL DEFAULT 0,
            body TEXT NOT NULL,
            PRIMARY KEY (workspace_hash, turn_id)
        );

        CREATE TABLE IF NOT EXISTS checkpoint_redo (
            workspace_hash TEXT PRIMARY KEY,
            body TEXT NOT NULL
        );
        "#,
    )?;
    conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub workspace: PathBuf,
    pub branch: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
    pub title: String,
    pub parent_id: Option<String>,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub turns: u32,
    pub tool_calls: u32,
}

#[derive(Debug, Clone)]
pub struct MessageRow {
    pub role: String,
    pub content: Option<String>,
    pub tool_calls: Option<String>,
    pub tool_call_id: Option<String>,
    pub name: Option<String>,
}

pub fn session_insert(row: &SessionRow) -> Result<()> {
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO sessions (id, workspace, branch, title, created_at, updated_at, parent_id,
             prompt_tokens, completion_tokens, turns, tool_calls)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                row.id,
                row.workspace.to_string_lossy(),
                row.branch,
                row.title,
                row.created_at as i64,
                row.updated_at as i64,
                row.parent_id,
                row.prompt_tokens as i64,
                row.completion_tokens as i64,
                row.turns as i64,
                row.tool_calls as i64,
            ],
        )?;
        Ok(())
    })
}

pub fn session_get(id: &str) -> Result<Option<SessionRow>> {
    with_conn(|conn| {
        conn.query_row(
            "SELECT id, workspace, branch, title, created_at, updated_at, parent_id,
                    prompt_tokens, completion_tokens, turns, tool_calls
             FROM sessions WHERE id = ?1",
            params![id],
            map_session,
        )
        .optional()
        .map_err(Into::into)
    })
}

pub fn session_list() -> Result<Vec<SessionRow>> {
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, workspace, branch, title, created_at, updated_at, parent_id,
                    prompt_tokens, completion_tokens, turns, tool_calls
             FROM sessions ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], map_session)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn session_update_meta(row: &SessionRow) -> Result<()> {
    with_conn(|conn| {
        conn.execute(
            "UPDATE sessions SET workspace=?2, branch=?3, title=?4, updated_at=?5, parent_id=?6,
             prompt_tokens=?7, completion_tokens=?8, turns=?9, tool_calls=?10 WHERE id=?1",
            params![
                row.id,
                row.workspace.to_string_lossy(),
                row.branch,
                row.title,
                row.updated_at as i64,
                row.parent_id,
                row.prompt_tokens as i64,
                row.completion_tokens as i64,
                row.turns as i64,
                row.tool_calls as i64,
            ],
        )?;
        Ok(())
    })
}

pub fn session_delete(id: &str) -> Result<()> {
    with_conn(|conn| {
        conn.execute("DELETE FROM messages WHERE session_id = ?1", params![id])?;
        conn.execute("DELETE FROM turn_events WHERE session_id = ?1", params![id])?;
        conn.execute(
            "DELETE FROM permissions WHERE scope = 'session' AND scope_id = ?1",
            params![id],
        )?;
        conn.execute(
            "DELETE FROM workspace_focus WHERE session_id = ?1",
            params![id],
        )?;
        conn.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
        Ok(())
    })
}

pub fn messages_replace(session_id: &str, messages: &[MessageRow]) -> Result<()> {
    with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM messages WHERE session_id = ?1",
            params![session_id],
        )?;
        {
            let mut ins = tx.prepare(
                "INSERT INTO messages (session_id, seq, role, content, tool_calls, tool_call_id, name)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for (seq, msg) in messages.iter().enumerate() {
                ins.execute(params![
                    session_id,
                    seq as i64,
                    msg.role,
                    msg.content,
                    msg.tool_calls,
                    msg.tool_call_id,
                    msg.name,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    })
}

pub fn messages_load(session_id: &str) -> Result<Vec<MessageRow>> {
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT role, content, tool_calls, tool_call_id, name
             FROM messages WHERE session_id = ?1 ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map(params![session_id], |row| {
            Ok(MessageRow {
                role: row.get(0)?,
                content: row.get(1)?,
                tool_calls: row.get(2)?,
                tool_call_id: row.get(3)?,
                name: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn focus_set(workspace: &Path, session_id: &str) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO workspace_focus (workspace_hash, session_id) VALUES (?1, ?2)
             ON CONFLICT(workspace_hash) DO UPDATE SET session_id = excluded.session_id",
            params![hash, session_id],
        )?;
        Ok(())
    })
}

pub fn focus_get(workspace: &Path) -> Result<Option<String>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.query_row(
            "SELECT session_id FROM workspace_focus WHERE workspace_hash = ?1",
            params![hash],
            |row| row.get(0),
        )
        .optional()
        .map_err(Into::into)
    })
}

pub fn recents_load() -> Result<Vec<PathBuf>> {
    with_conn(|conn| {
        let mut stmt = conn.prepare("SELECT path FROM recents ORDER BY opened_at DESC")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(PathBuf::from(row?));
        }
        Ok(out)
    })
}

pub fn recents_save(paths: &[PathBuf]) -> Result<()> {
    with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM recents", [])?;
        let now = now_secs() as i64;
        {
            let mut ins = tx.prepare("INSERT INTO recents (path, opened_at) VALUES (?1, ?2)")?;
            for (i, path) in paths.iter().enumerate() {
                ins.execute(params![path.to_string_lossy(), now - i as i64])?;
            }
        }
        tx.commit()?;
        Ok(())
    })
}

pub fn permissions_load(scope: &str, scope_id: &str) -> Result<(Vec<String>, Vec<String>)> {
    with_conn(|conn| {
        let mut stmt = conn
            .prepare("SELECT rule, decision FROM permissions WHERE scope = ?1 AND scope_id = ?2")?;
        let rows = stmt.query_map(params![scope, scope_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut allow = Vec::new();
        let mut deny = Vec::new();
        for row in rows {
            let (rule, decision) = row?;
            if decision == "deny" {
                deny.push(rule);
            } else {
                allow.push(rule);
            }
        }
        Ok((allow, deny))
    })
}

pub fn permissions_save(
    scope: &str,
    scope_id: &str,
    allow: &[String],
    deny: &[String],
) -> Result<()> {
    with_conn(|conn| {
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM permissions WHERE scope = ?1 AND scope_id = ?2",
            params![scope, scope_id],
        )?;
        {
            let mut ins = tx.prepare(
                "INSERT INTO permissions (scope, scope_id, rule, decision) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for rule in allow {
                ins.execute(params![scope, scope_id, rule, "allow"])?;
            }
            for rule in deny {
                ins.execute(params![scope, scope_id, rule, "deny"])?;
            }
        }
        tx.commit()?;
        Ok(())
    })
}

pub fn audit_append(
    workspace: &Path,
    session_id: Option<&str>,
    kind: &str,
    tool: &str,
    target: &str,
    result: &str,
    payload: Option<&str>,
) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO audit (workspace_hash, session_id, ts, kind, tool, target, result, payload)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                hash,
                session_id,
                now_secs() as i64,
                kind,
                tool,
                target,
                result,
                payload
            ],
        )?;
        Ok(())
    })
}

#[derive(Debug, Clone)]
pub struct AuditRow {
    pub ts: u64,
    pub kind: String,
    pub tool: String,
    pub target: String,
    pub result: String,
    pub payload: Option<String>,
}

pub fn audit_list(workspace: &Path) -> Result<Vec<AuditRow>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT ts, kind, tool, target, result, payload FROM audit
             WHERE workspace_hash = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![hash], |row| {
            Ok(AuditRow {
                ts: row.get::<_, i64>(0)? as u64,
                kind: row.get(1)?,
                tool: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                target: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                result: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
                payload: row.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn turn_event_append(session_id: &str, seq: u64, kind: &str, payload: &str) -> Result<()> {
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO turn_events (session_id, seq, ts, kind, payload)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(session_id, seq) DO UPDATE SET ts=excluded.ts, kind=excluded.kind, payload=excluded.payload",
            params![session_id, seq as i64, now_secs() as i64, kind, payload],
        )?;
        Ok(())
    })
}

pub fn turn_events_load(session_id: &str) -> Result<Vec<(u64, String, String)>> {
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT seq, kind, payload FROM turn_events WHERE session_id = ?1 ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map(params![session_id], |row| {
            Ok((
                row.get::<_, i64>(0)? as u64,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn pipeline_state_set(workspace: &Path, kind: &str, body: &str) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO pipeline_state (workspace_hash, kind, body) VALUES (?1, ?2, ?3)
             ON CONFLICT(workspace_hash, kind) DO UPDATE SET body = excluded.body",
            params![hash, kind, body],
        )?;
        Ok(())
    })
}

pub fn pipeline_state_get(workspace: &Path, kind: &str) -> Result<Option<String>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.query_row(
            "SELECT body FROM pipeline_state WHERE workspace_hash = ?1 AND kind = ?2",
            params![hash, kind],
            |row| row.get(0),
        )
        .optional()
        .map_err(Into::into)
    })
}

pub fn pipeline_state_delete(workspace: &Path, kind: &str) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "DELETE FROM pipeline_state WHERE workspace_hash = ?1 AND kind = ?2",
            params![hash, kind],
        )?;
        Ok(())
    })
}

pub fn pipeline_log_append(workspace: &Path, kind: &str, payload: &str) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO pipeline_log (workspace_hash, kind, ts, payload) VALUES (?1, ?2, ?3, ?4)",
            params![hash, kind, now_secs() as i64, payload],
        )?;
        Ok(())
    })
}

pub fn pipeline_log_list(workspace: &Path, kind: &str) -> Result<Vec<String>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT payload FROM pipeline_log WHERE workspace_hash = ?1 AND kind = ?2 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![hash, kind], |row| row.get(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn ssh_upsert(workspace: &Path, host: &str) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO ssh_sessions (workspace_hash, host, payload) VALUES (?1, ?2, '')
             ON CONFLICT(workspace_hash, host) DO UPDATE SET payload = excluded.payload",
            params![hash, host],
        )?;
        Ok(())
    })
}

pub fn ssh_list(workspace: &Path) -> Result<Vec<String>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        let mut stmt = conn.prepare("SELECT host FROM ssh_sessions WHERE workspace_hash = ?1")?;
        let rows = stmt.query_map(params![hash], |row| row.get(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn ssh_delete(workspace: &Path, host: &str) -> Result<usize> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        let n = conn.execute(
            "DELETE FROM ssh_sessions WHERE workspace_hash = ?1 AND host = ?2",
            params![hash, host],
        )?;
        Ok(n)
    })
}

pub fn checkpoint_save(
    workspace: &Path,
    session_id: Option<&str>,
    turn_id: u64,
    prompt: &str,
    started_at: u64,
    finished: bool,
    git: bool,
    body: &str,
) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO checkpoints (workspace_hash, session_id, turn_id, prompt, started_at, finished, git, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(workspace_hash, turn_id) DO UPDATE SET
               session_id=excluded.session_id, prompt=excluded.prompt, started_at=excluded.started_at,
               finished=excluded.finished, git=excluded.git, body=excluded.body",
            params![
                hash,
                session_id,
                turn_id as i64,
                prompt,
                started_at as i64,
                finished as i64,
                git as i64,
                body
            ],
        )?;
        Ok(())
    })
}

pub fn checkpoint_list(workspace: &Path) -> Result<Vec<(u64, String)>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        let mut stmt = conn.prepare(
            "SELECT turn_id, body FROM checkpoints WHERE workspace_hash = ?1 ORDER BY turn_id ASC",
        )?;
        let rows = stmt.query_map(params![hash], |row| {
            Ok((row.get::<_, i64>(0)? as u64, row.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    })
}

pub fn checkpoint_delete(workspace: &Path, turn_id: u64) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.execute(
            "DELETE FROM checkpoints WHERE workspace_hash = ?1 AND turn_id = ?2",
            params![hash, turn_id as i64],
        )?;
        Ok(())
    })
}

pub fn checkpoint_redo_save(workspace: &Path, body: Option<&str>) -> Result<()> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        match body {
            Some(body) => {
                conn.execute(
                    "INSERT INTO checkpoint_redo (workspace_hash, body) VALUES (?1, ?2)
                     ON CONFLICT(workspace_hash) DO UPDATE SET body = excluded.body",
                    params![hash, body],
                )?;
            }
            None => {
                conn.execute(
                    "DELETE FROM checkpoint_redo WHERE workspace_hash = ?1",
                    params![hash],
                )?;
            }
        }
        Ok(())
    })
}

pub fn checkpoint_redo_load(workspace: &Path) -> Result<Option<String>> {
    let hash = project_key(workspace);
    with_conn(|conn| {
        conn.query_row(
            "SELECT body FROM checkpoint_redo WHERE workspace_hash = ?1",
            params![hash],
            |row| row.get(0),
        )
        .optional()
        .map_err(Into::into)
    })
}

fn map_session(row: &rusqlite::Row<'_>) -> rusqlite::Result<SessionRow> {
    Ok(SessionRow {
        id: row.get(0)?,
        workspace: PathBuf::from(row.get::<_, String>(1)?),
        branch: row.get(2)?,
        title: row.get(3)?,
        created_at: row.get::<_, i64>(4)? as u64,
        updated_at: row.get::<_, i64>(5)? as u64,
        parent_id: row.get(6)?,
        prompt_tokens: row.get::<_, i64>(7)? as u64,
        completion_tokens: row.get::<_, i64>(8)? as u64,
        turns: row.get::<_, i64>(9)? as u32,
        tool_calls: row.get::<_, i64>(10)? as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_and_session_roundtrip() {
        let home = tempfile::tempdir().unwrap();
        crate::config::with_haratsan_home(home.path(), || {
            ensure().unwrap();
            assert!(path().is_file());
            let row = SessionRow {
                id: "abc".into(),
                workspace: PathBuf::from("/tmp/ws"),
                branch: Some("dev".into()),
                created_at: 1,
                updated_at: 2,
                title: "hi".into(),
                parent_id: None,
                prompt_tokens: 3,
                completion_tokens: 4,
                turns: 1,
                tool_calls: 2,
            };
            session_insert(&row).unwrap();
            messages_replace(
                "abc",
                &[MessageRow {
                    role: "user".into(),
                    content: Some("hello sqlite".into()),
                    tool_calls: None,
                    tool_call_id: None,
                    name: None,
                }],
            )
            .unwrap();
            let loaded = session_get("abc").unwrap().unwrap();
            assert_eq!(loaded.title, "hi");
            assert_eq!(messages_load("abc").unwrap().len(), 1);
            session_delete("abc").unwrap();
            assert!(session_get("abc").unwrap().is_none());
        });
    }
}
