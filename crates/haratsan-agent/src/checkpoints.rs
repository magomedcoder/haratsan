use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_TURNS: usize = 50;
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Fingerprint {
    Absent,
    Content(String),
    Directory,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FileEntry {
    path: String,

    #[serde(default)]
    blob: Option<String>,

    #[serde(default)]
    created: bool,

    #[serde(default)]
    index: Option<String>,

    #[serde(default)]
    after: Option<Fingerprint>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Manifest {
    id: u64,
    prompt: String,
    started_at: u64,
    files: Vec<FileEntry>,
    #[serde(default)]
    finished: bool,
    #[serde(default)]
    git: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnSummary {
    pub id: u64,
    pub prompt: String,
    pub files: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Restored {
    pub turns: Vec<TurnSummary>,
    pub written: Vec<String>,
    pub removed: Vec<String>,
    pub overwritten: Vec<String>,
    pub prompt: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RedoFile {
    path: String,
    created_now: bool,
    blob: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RedoTurn {
    id: u64,
    prompt: String,
    started_at: u64,
    files: Vec<RedoFile>,
    manifest: Manifest,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RestoreError {
    Nothing,
    NoSuchTurn(u64),
    Changed(Vec<String>),
    Failed(String),
}

impl std::fmt::Display for RestoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Nothing => write!(f, "no agent changes to undo"),
            Self::NoSuchTurn(id) => write!(f, "no saved turn {id}"),
            Self::Changed(paths) => write!(
                f,
                "changed since the agent wrote them (use force): {}",
                paths.join(", ")
            ),
            Self::Failed(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for RestoreError {}

#[derive(Clone)]
pub struct Checkpoints {
    inner: Arc<Mutex<State>>,
}

struct State {
    workspace: PathBuf,
    dir: Option<PathBuf>,
    open: Option<OpenTurn>,
    git_root: Option<Option<PathBuf>>,
}

struct OpenTurn {
    prompt: String,
    started_at: u64,
    manifest: Option<Manifest>,
    seen: HashSet<String>,
}

impl Checkpoints {
    pub fn new(workspace: &Path, dir: Option<PathBuf>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(State {
                workspace: workspace.to_path_buf(),
                dir,
                open: None,
                git_root: None,
            })),
        }
    }

    pub fn disabled() -> Self {
        Self::new(Path::new("."), None)
    }

    pub fn begin_turn(&self, prompt: &str) {
        let Ok(mut state) = self.inner.lock() else {
            return;
        };
        state.finish();
        if state.dir.is_none() {
            return;
        }
        state.open = Some(OpenTurn {
            prompt: first_line(prompt),
            started_at: unix_now(),
            manifest: None,
            seen: HashSet::new(),
        });
        state.clear_redo();
    }

    pub fn finish_turn(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.finish();
        }
    }

    pub fn record_rels(&self, rels: &[String]) {
        let Ok(mut state) = self.inner.lock() else {
            return;
        };
        state.record_rels(rels);
    }

    pub fn list(&self) -> Vec<TurnSummary> {
        let Ok(mut state) = self.inner.lock() else {
            return Vec::new();
        };
        state.finish();
        state
            .manifests()
            .into_iter()
            .map(|m| TurnSummary {
                id: m.id,
                prompt: m.prompt,
                files: m.files.into_iter().map(|f| f.path).collect(),
            })
            .collect()
    }

    pub fn undo(&self, force: bool) -> Result<Restored, RestoreError> {
        let Ok(mut state) = self.inner.lock() else {
            return Err(RestoreError::Failed("checkpoint lock poisoned".into()));
        };
        state.finish();
        let last = state
            .manifests()
            .last()
            .map(|m| m.id)
            .ok_or(RestoreError::Nothing)?;
        state.restore_from(last, force, true)
    }

    pub fn redo(&self, force: bool) -> Result<Restored, RestoreError> {
        let Ok(mut state) = self.inner.lock() else {
            return Err(RestoreError::Failed("checkpoint lock poisoned".into()));
        };
        state.finish();
        state.redo_last(force)
    }

    pub fn last_turn_files(&self) -> Vec<(String, String, String)> {
        let Ok(mut state) = self.inner.lock() else {
            return Vec::new();
        };
        state.finish();
        let Some(id) = state.manifests().last().map(|m| m.id) else {
            return Vec::new();
        };
        drop(state);
        self.turn_files(id)
    }

    pub fn turn_files(&self, id: u64) -> Vec<(String, String, String)> {
        let Ok(state) = self.inner.lock() else {
            return Vec::new();
        };
        let Some(manifest) = state.manifests().into_iter().find(|m| m.id == id) else {
            return Vec::new();
        };
        let Some(dir) = state.dir.clone() else {
            return Vec::new();
        };
        let turn_dir = dir.join(manifest.id.to_string());
        let mut out = Vec::new();
        for entry in &manifest.files {
            let old = if entry.created {
                String::new()
            } else if let Some(blob) = &entry.blob {
                fs::read_to_string(turn_dir.join(blob)).unwrap_or_default()
            } else {
                String::new()
            };
            let new = match &entry.after {
                Some(Fingerprint::Content(_)) => {
                    fs::read_to_string(state.workspace.join(&entry.path)).unwrap_or_default()
                }
                Some(Fingerprint::Absent) => String::new(),
                _ => fs::read_to_string(state.workspace.join(&entry.path)).unwrap_or_default(),
            };
            out.push((entry.path.clone(), old, new));
        }
        out
    }

    pub fn rewind(&self, id: u64, force: bool) -> Result<Restored, RestoreError> {
        let Ok(mut state) = self.inner.lock() else {
            return Err(RestoreError::Failed("checkpoint lock poisoned".into()));
        };
        state.finish();
        state.restore_from(id, force, false)
    }
}

impl State {
    fn finish(&mut self) {
        let Some(mut open) = self.open.take() else {
            return;
        };
        let Some(mut manifest) = open.manifest.take() else {
            return;
        };
        let Some(dir) = self.dir.clone() else {
            return;
        };
        for entry in &mut manifest.files {
            let abs = self.workspace.join(&entry.path);
            entry.after = Some(fingerprint(&abs));
        }
        manifest.finished = true;
        let turn_dir = dir.join(manifest.id.to_string());
        let _ = fs::create_dir_all(&turn_dir);
        if let Ok(body) = serde_json::to_string(&manifest) {
            let _ = haratsan_core::db::checkpoint_save(
                &self.workspace,
                None,
                manifest.id,
                &manifest.prompt,
                manifest.started_at,
                manifest.finished,
                manifest.git,
                &body,
            );
        }
        let mut ids: Vec<u64> = self.manifests().into_iter().map(|m| m.id).collect();
        ids.sort_unstable();
        while ids.len() > MAX_TURNS {
            if let Some(old) = ids.first().copied() {
                ids.remove(0);
                let _ = fs::remove_dir_all(dir.join(old.to_string()));
                let _ = haratsan_core::db::checkpoint_delete(&self.workspace, old);
            } else {
                break;
            }
        }
    }

    fn manifests(&self) -> Vec<Manifest> {
        if self.dir.is_none() {
            return Vec::new();
        }
        haratsan_core::db::checkpoint_list(&self.workspace)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(_, body)| serde_json::from_str(&body).ok())
            .collect()
    }

    fn next_id(&self) -> u64 {
        self.manifests().last().map(|m| m.id + 1).unwrap_or(1)
    }

    fn git_root(&mut self) -> Option<PathBuf> {
        if self.git_root.is_none() {
            let root = Command::new("git")
                .arg("-C")
                .arg(&self.workspace)
                .args(["rev-parse", "--show-toplevel"])
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| PathBuf::from(s.trim_end_matches(['\n', '\r'])))
                .filter(|p| !p.as_os_str().is_empty());
            self.git_root = Some(root);
        }
        self.git_root.clone().flatten()
    }

    fn repo_relative(&mut self, rel: &str) -> Option<String> {
        let root = self.git_root()?.canonicalize().ok()?;
        let abs = self.workspace.join(rel).canonicalize().ok()?;
        abs.strip_prefix(&root)
            .ok()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
    }

    fn index_entry(&mut self, rel: &str) -> Option<String> {
        let root = self.git_root()?;
        let repo_rel = self.repo_relative(rel)?;
        let output = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["ls-files", "-s", "-z", "--", &repo_rel])
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let record = output.stdout.split(|&b| b == 0).next()?;
        let record = String::from_utf8_lossy(record);
        let (meta, _) = record.split_once('\t')?;
        let fields: Vec<&str> = meta.split(' ').collect();
        match fields.as_slice() {
            [mode, object, "0"] => Some(format!("{mode} {object}")),
            _ => None,
        }
    }

    fn record_rels(&mut self, rels: &[String]) {
        if self.dir.is_none() {
            return;
        }
        if self.open.is_none() {
            self.open = Some(OpenTurn {
                prompt: "(background)".into(),
                started_at: unix_now(),
                manifest: None,
                seen: HashSet::new(),
            });
        }
        let need_manifest = self.open.as_ref().is_some_and(|o| o.manifest.is_none());
        if need_manifest {
            let id = self.next_id();
            let (prompt, started_at) = self
                .open
                .as_ref()
                .map(|o| (o.prompt.clone(), o.started_at))
                .unwrap_or_else(|| ("(background)".into(), unix_now()));
            let git = self.git_root().is_some();
            if let Some(open) = self.open.as_mut() {
                open.manifest = Some(Manifest {
                    id,
                    prompt,
                    started_at,
                    files: Vec::new(),
                    finished: false,
                    git,
                });
            }
        }
        let id = self
            .open
            .as_ref()
            .and_then(|o| o.manifest.as_ref())
            .map(|m| m.id)
            .unwrap_or(1);
        let turn_dir = match &self.dir {
            Some(d) => d.join(id.to_string()),
            None => return,
        };
        let _ = fs::create_dir_all(&turn_dir);
        let workspace = self.workspace.clone();

        let indices: HashMap<String, Option<String>> = {
            let mut map = HashMap::new();
            for rel in rels {
                let rel = rel.replace('\\', "/");
                if rel.is_empty() || rel.contains("..") {
                    continue;
                }
                map.insert(rel.clone(), self.index_entry(&rel));
            }
            map
        };

        let Some(open) = self.open.as_mut() else {
            return;
        };
        for rel in rels {
            let rel = rel.replace('\\', "/");
            if rel.is_empty() || rel.contains("..") {
                continue;
            }
            if !open.seen.insert(rel.clone()) {
                continue;
            }
            let abs = workspace.join(&rel);
            let created = !abs.exists();
            let index = indices.get(&rel).cloned().flatten();
            let blob = if abs.is_file() {
                match fs::metadata(&abs) {
                    Ok(meta) if meta.len() <= MAX_FILE_BYTES => {
                        let name = format!("blob-{}", open.seen.len());
                        if fs::copy(&abs, turn_dir.join(&name)).is_ok() {
                            Some(name)
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            } else {
                None
            };
            if let Some(manifest) = open.manifest.as_mut() {
                if index.is_some() {
                    manifest.git = true;
                }
                manifest.files.push(FileEntry {
                    path: rel,
                    blob,
                    created,
                    index,
                    after: None,
                });
            }
        }
    }

    fn load_redo(&self) -> Vec<RedoTurn> {
        if self.dir.is_none() {
            return Vec::new();
        }
        haratsan_core::db::checkpoint_redo_load(&self.workspace)
            .ok()
            .flatten()
            .and_then(|b| serde_json::from_str(&b).ok())
            .unwrap_or_default()
    }

    fn save_redo(&self, stack: &[RedoTurn]) {
        if self.dir.is_none() {
            return;
        }
        if stack.is_empty() {
            let _ = haratsan_core::db::checkpoint_redo_save(&self.workspace, None);
            return;
        }
        if let Ok(body) = serde_json::to_string(stack) {
            let _ = haratsan_core::db::checkpoint_redo_save(&self.workspace, Some(&body));
        }
    }

    fn clear_redo(&self) {
        self.save_redo(&[]);
        if let Some(dir) = &self.dir {
            let _ = fs::remove_dir_all(dir.join("redo-blobs"));
        }
    }

    fn snapshot_redo(&self, manifests: &[Manifest]) -> Result<Vec<RedoTurn>, RestoreError> {
        let Some(dir) = &self.dir else {
            return Err(RestoreError::Failed("no checkpoint dir".into()));
        };
        let blob_root = dir.join("redo-blobs");
        let _ = fs::create_dir_all(&blob_root);
        let mut turns = Vec::new();
        for manifest in manifests {
            let turn_blobs = blob_root.join(manifest.id.to_string());
            let _ = fs::create_dir_all(&turn_blobs);
            let mut files = Vec::new();
            for (i, entry) in manifest.files.iter().enumerate() {
                let abs = self.workspace.join(&entry.path);
                let created_now = !abs.exists();
                let blob = if abs.is_file() {
                    let name = format!("blob-{i}");
                    if fs::copy(&abs, turn_blobs.join(&name)).is_ok() {
                        Some(name)
                    } else {
                        None
                    }
                } else {
                    None
                };
                files.push(RedoFile {
                    path: entry.path.clone(),
                    created_now,
                    blob,
                });
            }
            turns.push(RedoTurn {
                id: manifest.id,
                prompt: manifest.prompt.clone(),
                started_at: manifest.started_at,
                files,
                manifest: manifest.clone(),
            });
        }
        Ok(turns)
    }

    fn redo_last(&mut self, force: bool) -> Result<Restored, RestoreError> {
        let mut stack = self.load_redo();
        let Some(turn) = stack.pop() else {
            return Err(RestoreError::Nothing);
        };
        let mut changed = Vec::new();
        for file in &turn.files {
            let abs = self.workspace.join(&file.path);
            if file.created_now {
                if abs.exists() {
                    changed.push(file.path.clone());
                }
            } else if !abs.exists() {
                changed.push(file.path.clone());
            }
        }
        if !changed.is_empty() && !force {
            stack.push(turn);
            return Err(RestoreError::Changed(changed));
        }
        let blob_root = self
            .dir
            .as_ref()
            .ok_or_else(|| RestoreError::Failed("no checkpoint dir".into()))?
            .join("redo-blobs")
            .join(turn.id.to_string());
        let mut restored = Restored {
            prompt: turn.prompt.clone(),
            overwritten: if force { changed } else { Vec::new() },
            ..Restored::default()
        };
        for file in &turn.files {
            let abs = self.workspace.join(&file.path);
            if file.created_now {
                if abs.is_file() {
                    let _ = fs::remove_file(&abs);
                    restored.removed.push(file.path.clone());
                }
            } else if let Some(blob) = &file.blob {
                if let Some(parent) = abs.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                if fs::copy(blob_root.join(blob), &abs).is_ok() {
                    restored.written.push(file.path.clone());
                }
            }
        }
        let turn_dir = self
            .dir
            .as_ref()
            .ok_or_else(|| RestoreError::Failed("no checkpoint dir".into()))?
            .join(turn.manifest.id.to_string());
        let _ = fs::create_dir_all(&turn_dir);
        let orig_dir_guess = turn_dir.clone();
        let _ = orig_dir_guess;
        if let Some(src_dir) = self.dir.as_ref() {
            let archived = src_dir
                .join("redo-turns")
                .join(turn.manifest.id.to_string());
            if archived.is_dir() {
                let _ = copy_dir(&archived, &turn_dir);
                let _ = fs::remove_dir_all(&archived);
            }
        }
        if let Ok(body) = serde_json::to_string(&turn.manifest) {
            let _ = haratsan_core::db::checkpoint_save(
                &self.workspace,
                None,
                turn.manifest.id,
                &turn.manifest.prompt,
                turn.manifest.started_at,
                turn.manifest.finished,
                turn.manifest.git,
                &body,
            );
        }
        restored.turns.push(TurnSummary {
            id: turn.id,
            prompt: turn.prompt,
            files: turn.files.iter().map(|f| f.path.clone()).collect(),
        });
        self.save_redo(&stack);
        Ok(restored)
    }

    fn restore_from(
        &mut self,
        id: u64,
        force: bool,
        keep_redo: bool,
    ) -> Result<Restored, RestoreError> {
        let manifests = self.manifests();
        let start = manifests
            .iter()
            .position(|m| m.id == id)
            .ok_or(RestoreError::NoSuchTurn(id))?;
        let to_undo: Vec<Manifest> = manifests[start..].iter().cloned().rev().collect();
        if to_undo.is_empty() {
            return Err(RestoreError::Nothing);
        }

        let mut checked = HashSet::new();
        let mut changed = Vec::new();
        for manifest in &to_undo {
            for entry in &manifest.files {
                if !checked.insert(entry.path.clone()) {
                    continue;
                }
                if let Some(after) = &entry.after {
                    let abs = self.workspace.join(&entry.path);
                    if fingerprint(&abs) != *after {
                        changed.push(entry.path.clone());
                    }
                }
            }
        }
        if !changed.is_empty() && !force {
            return Err(RestoreError::Changed(changed));
        }

        let redo_turns = if keep_redo {
            self.snapshot_redo(&to_undo)?
        } else {
            Vec::new()
        };
        let prompt = to_undo
            .first()
            .map(|m| m.prompt.clone())
            .unwrap_or_default();

        let mut restored = Restored {
            overwritten: if force { changed } else { Vec::new() },
            prompt,
            ..Restored::default()
        };
        for manifest in &to_undo {
            let turn_dir = self
                .dir
                .as_ref()
                .ok_or_else(|| RestoreError::Failed("no checkpoint dir".into()))?
                .join(manifest.id.to_string());
            for entry in manifest.files.iter().rev() {
                let abs = self.workspace.join(&entry.path);
                if entry.created {
                    if abs.is_file() {
                        let _ = fs::remove_file(&abs);
                        restored.removed.push(entry.path.clone());
                    } else if abs.is_dir() {
                        let _ = fs::remove_dir(&abs);
                        restored.removed.push(entry.path.clone());
                    }
                } else if let Some(blob) = &entry.blob {
                    let src = turn_dir.join(blob);
                    if let Some(parent) = abs.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    if fs::copy(&src, &abs).is_ok() {
                        restored.written.push(entry.path.clone());
                    }
                }
            }
            if manifest.git {
                let _ = self.restore_index(manifest);
            }
            restored.turns.push(TurnSummary {
                id: manifest.id,
                prompt: manifest.prompt.clone(),
                files: manifest.files.iter().map(|f| f.path.clone()).collect(),
            });
            if keep_redo {
                if let Some(dir) = &self.dir {
                    let archived = dir.join("redo-turns").join(manifest.id.to_string());
                    let _ = fs::create_dir_all(dir.join("redo-turns"));
                    let _ = fs::rename(&turn_dir, &archived);
                }
            } else {
                let _ = fs::remove_dir_all(&turn_dir);
            }
            let _ = haratsan_core::db::checkpoint_delete(&self.workspace, manifest.id);
        }
        if keep_redo {
            let mut stack = self.load_redo();
            stack.extend(redo_turns);
            self.save_redo(&stack);
        } else {
            self.clear_redo();
        }
        Ok(restored)
    }

    fn restore_index(&mut self, manifest: &Manifest) -> Result<(), RestoreError> {
        let Some(root) = self.git_root() else {
            return Ok(());
        };
        let mut set = String::new();
        let mut remove = Vec::new();
        for entry in &manifest.files {
            let Some(rel) = self.repo_relative(&entry.path) else {
                continue;
            };
            let current = self.index_entry(&entry.path);
            if entry.index == current {
                continue;
            }
            match &entry.index {
                Some(index) => set.push_str(&format!("{index}\t{rel}\n")),
                None => remove.push(rel),
            }
        }
        if !set.is_empty() {
            let mut child = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["update-index", "--index-info"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| RestoreError::Failed(e.to_string()))?;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(set.as_bytes());
            }
            let _ = child.wait();
        }
        if !remove.is_empty() {
            let _ = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["update-index", "--force-remove", "--"])
                .args(&remove)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        Ok(())
    }
}

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

fn fingerprint(path: &Path) -> Fingerprint {
    match fs::metadata(path) {
        Err(_) => Fingerprint::Absent,
        Ok(meta) if meta.is_dir() => Fingerprint::Directory,
        Ok(_) => match fs::read(path) {
            Ok(bytes) => {
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                bytes.hash(&mut hasher);
                Fingerprint::Content(format!("{:016x}", hasher.finish()))
            }
            Err(_) => Fingerprint::Absent,
        },
    }
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").chars().take(120).collect()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn with_home(f: impl FnOnce(&std::path::Path)) {
        let home = tempdir().unwrap();
        let dir = tempdir().unwrap();
        haratsan_core::config::with_haratsan_home(home.path(), || f(dir.path()));
    }

    #[test]
    fn undo_restores_written_file() {
        with_home(|root| {
            fs::write(root.join("a.txt"), "old").unwrap();
            let cp = Checkpoints::new(root, Some(root.join("checkpoints")));
            cp.begin_turn("edit a");
            cp.record_rels(&["a.txt".into()]);
            fs::write(root.join("a.txt"), "new").unwrap();
            cp.finish_turn();
            let out = cp.undo(false).unwrap();
            assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "old");
            assert!(out.written.iter().any(|p| p == "a.txt"));
            assert_eq!(out.prompt, "edit a");
            let redo = cp.redo(false).unwrap();
            assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "new");
            assert_eq!(redo.prompt, "edit a");
        });
    }

    #[test]
    fn undo_removes_created_file() {
        with_home(|root| {
            let cp = Checkpoints::new(root, Some(root.join("checkpoints")));
            cp.begin_turn("create b");
            cp.record_rels(&["b.txt".into()]);
            fs::write(root.join("b.txt"), "x").unwrap();
            cp.finish_turn();
            let out = cp.undo(false).unwrap();
            assert!(!root.join("b.txt").exists());
            assert!(out.removed.iter().any(|p| p == "b.txt"));
        });
    }

    #[test]
    fn undo_refuses_changed_without_force() {
        with_home(|root| {
            fs::write(root.join("a.txt"), "old").unwrap();
            let cp = Checkpoints::new(root, Some(root.join("checkpoints")));
            cp.begin_turn("edit a");
            cp.record_rels(&["a.txt".into()]);
            fs::write(root.join("a.txt"), "new").unwrap();
            cp.finish_turn();

            fs::write(root.join("a.txt"), "manual").unwrap();
            match cp.undo(false) {
                Err(RestoreError::Changed(paths)) => assert!(paths.iter().any(|p| p == "a.txt")),
                other => panic!("expected Changed, got {other:?}"),
            }
            let out = cp.undo(true).unwrap();
            assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "old");
            assert!(out.overwritten.iter().any(|p| p == "a.txt"));
        });
    }
}
