use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::chunking::{AstChunk, ChunkStore};
use crate::map::ProjectMap;
use crate::workspace_scan::sha256;

const STORE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleSummary {
    pub module: String,
    pub responsibility: String,
    pub public_api: Vec<String>,
    pub dependencies: Vec<String>,
    pub test_roots: Vec<String>,
    pub risks: Vec<String>,
    pub content_hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SummaryStore {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    pub modules: BTreeMap<String, ModuleSummary>,
}

impl SummaryStore {
    pub fn path(workspace: &Path) -> PathBuf {
        haratsan_core::store::project_path(workspace, "summaries.json")
    }

    pub fn load(workspace: &Path) -> Self {
        let loaded: Option<Self> = std::fs::read_to_string(Self::path(workspace))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
        match loaded {
            Some(s) if s.version == STORE_VERSION => s,
            _ => Self::default(),
        }
    }

    pub fn save(&self, workspace: &Path) -> anyhow::Result<()> {
        if let Some(parent) = Self::path(workspace).parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = self.clone();
        out.version = STORE_VERSION;
        std::fs::write(Self::path(workspace), serde_json::to_string_pretty(&out)?)?;
        Ok(())
    }
}

fn module_key(file: &str) -> String {
    let p = Path::new(file);
    if let Some(parent) = p.parent() {
        let s = parent.to_string_lossy().replace('\\', "/");
        if s.is_empty() || s == "." {
            return file.to_string();
        }
        return s;
    }
    file.to_string()
}

fn responsibility_for(module: &str) -> String {
    let m = module.to_lowercase();
    if m.contains("test") {
        return "Test fixtures and cases.".into();
    }
    if m.contains("auth") {
        return "Authentication / authorization related code.".into();
    }
    if m.contains("api") || m.contains("http") || m.contains("rpc") {
        return "API / network boundary.".into();
    }
    if m.contains("db") || m.contains("store") || m.contains("persist") {
        return "Persistence / storage.".into();
    }
    if m.contains("ui") || m.contains("tui") || m.contains("view") {
        return "User interface layer.".into();
    }
    if m.contains("i18n") || m.contains("locale") {
        return "Localization strings and locale helpers.".into();
    }
    format!("Module `{module}` (template summary).")
}

fn risks_for(module: &str, api: &[String]) -> Vec<String> {
    let mut r = Vec::new();
    if api.len() > 40 {
        r.push("Large public API surface.".into());
    }
    if module.contains("unsafe") || module.contains("ffi") {
        r.push("Likely unsafe / FFI boundary.".into());
    }
    r
}

pub fn build_template_summaries(chunks: &ChunkStore, map: Option<&ProjectMap>) -> SummaryStore {
    let mut by_mod: HashMap<String, Vec<&AstChunk>> = HashMap::new();
    for c in chunks.all() {
        by_mod.entry(module_key(&c.file)).or_default().push(c);
    }

    let test_roots: HashSet<String> = map
        .map(|m| m.test_roots.iter().cloned().collect())
        .unwrap_or_default();

    let mut modules = BTreeMap::new();
    for (module, list) in by_mod {
        let mut api: Vec<String> = list
            .iter()
            .filter_map(|c| c.qualname.clone().or_else(|| c.symbol.clone()))
            .collect();
        api.sort();
        api.dedup();
        api.truncate(24);

        let mut deps: Vec<String> = list
            .iter()
            .filter(|c| c.kind == "import" || c.text.contains("use ") || c.text.contains("import "))
            .filter_map(|c| c.symbol.clone())
            .collect();
        deps.sort();
        deps.dedup();
        deps.truncate(16);

        let mut hash_body = String::new();
        for c in &list {
            hash_body.push_str(&c.text_hash);
            hash_body.push('\n');
        }
        let content_hash = sha256(&hash_body);

        let related_tests: Vec<String> = test_roots
            .iter()
            .filter(|t| module.starts_with(t.as_str()) || t.starts_with(&module))
            .take(4)
            .cloned()
            .collect();

        modules.insert(
            module.clone(),
            ModuleSummary {
                responsibility: responsibility_for(&module),
                risks: risks_for(&module, &api),
                public_api: api,
                dependencies: deps,
                test_roots: related_tests,
                content_hash,
                module,
            },
        );
    }

    SummaryStore {
        version: STORE_VERSION,
        modules,
    }
}

pub fn ensure_summaries(
    workspace: &Path,
    chunks: &ChunkStore,
    map: Option<&ProjectMap>,
    force: bool,
) -> anyhow::Result<SummaryStore> {
    let existing = SummaryStore::load(workspace);
    let fresh = build_template_summaries(chunks, map);
    if !force && existing.version == STORE_VERSION && !existing.modules.is_empty() {
        let mut merged = existing;
        for (k, v) in fresh.modules {
            match merged.modules.get(&k) {
                Some(old) if old.content_hash == v.content_hash => {}
                _ => {
                    merged.modules.insert(k, v);
                }
            }
        }

        let keys: Vec<_> = merged.modules.keys().cloned().collect();
        let fresh_keys: HashSet<_> = build_template_summaries(chunks, map)
            .modules
            .keys()
            .cloned()
            .collect();
        for k in keys {
            if !fresh_keys.contains(&k) {
                merged.modules.remove(&k);
            }
        }
        merged.version = STORE_VERSION;
        merged.save(workspace)?;
        return Ok(merged);
    }
    fresh.save(workspace)?;
    Ok(fresh)
}

pub fn render_compact(store: &SummaryStore, want: &[String], max_modules: usize) -> String {
    let mut lines = Vec::new();
    let mut n = 0usize;
    for key in want {
        if let Some(s) = store.modules.get(key) {
            lines.push(format!(
                "- {} - {} api=[{}]",
                s.module,
                s.responsibility,
                s.public_api
                    .iter()
                    .take(6)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            n += 1;
            if n >= max_modules {
                break;
            }
        }
    }
    if lines.is_empty() {
        for s in store.modules.values().take(max_modules) {
            lines.push(format!("- {} - {}", s.module, s.responsibility));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunking::{AstChunker, ChunkOptions};

    #[test]
    fn builds_summary_for_rust_file() {
        let src = "pub fn login() {}\npub fn logout() {}\n";
        let chunker = AstChunker::new().unwrap();
        let chunks = chunker.chunk_file(
            Path::new("auth/mod.rs"),
            "auth/mod.rs",
            src,
            &ChunkOptions::default(),
        );
        let mut store = ChunkStore::default();
        store.replace_file("auth/mod.rs", "h", chunks);
        let summaries = build_template_summaries(&store, None);
        assert!(summaries.modules.contains_key("auth"));
        let s = &summaries.modules["auth"];
        assert!(s.responsibility.to_lowercase().contains("auth"));
    }
}
