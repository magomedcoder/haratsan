use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::workspace_scan::{self, SourceFile, sha256};

const STORE_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    Stale,
    Building,
    Empty,
}

impl Freshness {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Stale => "stale",
            Self::Building => "building",
            Self::Empty => "empty",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MerkleStore {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub leaves: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default)]
pub struct MerkleDiff {
    pub stale: Vec<String>,
    pub removed: Vec<String>,
    pub unchanged: usize,
}

impl MerkleDiff {
    pub fn needs_work(&self) -> bool {
        !self.stale.is_empty() || !self.removed.is_empty()
    }
}

impl MerkleStore {
    pub fn cache_dir(workspace: &Path) -> PathBuf {
        crate::workspace_cache::workspace_cache_dir(workspace, "merkle")
    }

    fn path(dir: &Path) -> PathBuf {
        dir.join("tree.json")
    }

    pub fn load(workspace: &Path) -> Self {
        let dir = Self::cache_dir(workspace);
        let loaded: Option<Self> = std::fs::read_to_string(Self::path(&dir))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok());
        match loaded {
            Some(s) if s.version == STORE_VERSION => s,
            _ => Self::default(),
        }
    }

    pub fn save(&self, workspace: &Path) -> anyhow::Result<()> {
        let dir = Self::cache_dir(workspace);
        std::fs::create_dir_all(&dir)?;
        std::fs::write(Self::path(&dir), serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty() || self.root.is_empty()
    }

    pub fn compute_root(leaves: &BTreeMap<String, String>) -> String {
        let mut body = String::new();
        for (rel, hash) in leaves {
            body.push_str(rel);
            body.push(':');
            body.push_str(hash);
            body.push('\n');
        }
        sha256(&body)
    }

    pub fn from_scan(scan: &[SourceFile]) -> Self {
        let mut leaves = BTreeMap::new();
        for f in scan {
            leaves.insert(f.rel.clone(), f.hash.clone());
        }
        let root = Self::compute_root(&leaves);
        Self {
            version: STORE_VERSION,
            root,
            leaves,
        }
    }

    pub fn rebuild(workspace: &Path) -> anyhow::Result<Self> {
        let scan = workspace_scan::scan_workspace(workspace);
        let store = Self::from_scan(&scan);
        store.save(workspace)?;
        Ok(store)
    }

    pub fn diff_scan(&self, scan: &[SourceFile]) -> MerkleDiff {
        let mut current: HashMap<&str, &str> = HashMap::new();
        for f in scan {
            current.insert(f.rel.as_str(), f.hash.as_str());
        }
        let mut stale = Vec::new();
        let mut unchanged = 0usize;
        for f in scan {
            match self.leaves.get(&f.rel) {
                Some(h) if h == &f.hash => unchanged += 1,
                _ => stale.push(f.rel.clone()),
            }
        }
        let mut removed = Vec::new();
        for rel in self.leaves.keys() {
            if !current.contains_key(rel.as_str()) {
                removed.push(rel.clone());
            }
        }
        MerkleDiff {
            stale,
            removed,
            unchanged,
        }
    }

    pub fn freshness_against(&self, scan: &[SourceFile]) -> Freshness {
        if self.is_empty() {
            return if scan.is_empty() {
                Freshness::Empty
            } else {
                Freshness::Stale
            };
        }
        let diff = self.diff_scan(scan);
        if diff.needs_work() {
            Freshness::Stale
        } else {
            Freshness::Fresh
        }
    }

    pub fn touch(&mut self, updates: &[(String, Option<String>)]) {
        for (rel, hash) in updates {
            match hash {
                Some(h) => {
                    self.leaves.insert(rel.clone(), h.clone());
                }
                None => {
                    self.leaves.remove(rel);
                }
            }
        }
        self.version = STORE_VERSION;
        self.root = Self::compute_root(&self.leaves);
    }

    pub fn apply_scan(&mut self, scan: &[SourceFile]) {
        *self = Self::from_scan(scan);
    }

    pub fn leaf(&self, rel: &str) -> Option<&str> {
        self.leaves.get(rel).map(String::as_str)
    }

    pub fn stale_set(&self, scan: &[SourceFile]) -> HashSet<String> {
        let diff = self.diff_scan(scan);
        diff.stale.into_iter().chain(diff.removed).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_stable_for_same_leaves() {
        let mut a = BTreeMap::new();
        a.insert("a.rs".into(), "h1".into());
        a.insert("b.rs".into(), "h2".into());
        assert_eq!(MerkleStore::compute_root(&a), MerkleStore::compute_root(&a));
        let mut b = a.clone();
        b.insert("c.rs".into(), "h3".into());
        assert_ne!(MerkleStore::compute_root(&a), MerkleStore::compute_root(&b));
    }

    #[test]
    fn diff_detects_stale_and_removed() {
        let mut store = MerkleStore::default();
        store.touch(&[
            ("a.rs".into(), Some("1".into())),
            ("b.rs".into(), Some("2".into())),
        ]);
        let scan = vec![
            SourceFile {
                path: PathBuf::from("a.rs"),
                rel: "a.rs".into(),
                hash: "1".into(),
            },
            SourceFile {
                path: PathBuf::from("c.rs"),
                rel: "c.rs".into(),
                hash: "3".into(),
            },
        ];
        let diff = store.diff_scan(&scan);
        assert_eq!(diff.unchanged, 1);
        assert!(diff.stale.contains(&"c.rs".into()));
        assert!(diff.removed.contains(&"b.rs".into()));
        assert_eq!(store.freshness_against(&scan), Freshness::Stale);
    }

    #[test]
    fn roundtrip_save_load() {
        let dir = tempfile::tempdir().unwrap();
        let ws = dir.path();
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::write(ws.join("src/lib.rs"), "fn x() {}\n").unwrap();
        let store = MerkleStore::rebuild(ws).unwrap();
        assert!(!store.root.is_empty());
        let loaded = MerkleStore::load(ws);
        assert_eq!(loaded.root, store.root);
        assert_eq!(loaded.leaves, store.leaves);
        assert_eq!(
            loaded.freshness_against(&workspace_scan::scan_workspace(ws)),
            Freshness::Fresh
        );
    }
}
