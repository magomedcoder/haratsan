use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::extract::{Confidence, ExtractedEdge, ExtractedNode};
use super::store::{GraphNode, GraphStore};

const CACHE_VERSION: u32 = 3;

#[derive(Debug, Serialize, Deserialize)]
struct CachedEdge {
    source: String,
    target: String,
    relation: String,
    confidence: Confidence,
    source_location: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct CacheFile {
    version: u32,

    file_hashes: HashMap<String, String>,
    nodes: Vec<GraphNode>,
    edges: Vec<CachedEdge>,
}

pub struct GraphCache {

    pub file_hashes: HashMap<String, String>,
}

impl GraphCache {

    pub fn cache_path(workspace: &Path) -> std::path::PathBuf {
        crate::workspace_cache::workspace_cache_dir(workspace, "graph").join("cache.json")
    }

    pub fn load(path: &Path) -> Option<(GraphCache, GraphStore)> {
        let content = std::fs::read_to_string(path).ok()?;
        let cached: CacheFile = serde_json::from_str(&content).ok()?;

        if cached.version != CACHE_VERSION {
            return None;
        }

        let mut store = GraphStore::new();

        for node in cached.nodes {
            store.add_node(ExtractedNode {
                id: node.id,
                label: node.label,
                source_file: node.source_file,
                source_location: node.source_location,
                kind: node.kind,
            });
        }

        for edge in cached.edges {
            store.add_edge(ExtractedEdge {
                source: edge.source,
                target: edge.target,
                relation: edge.relation,
                confidence: edge.confidence,
                source_location: edge.source_location,
            });
        }

        Some((
            GraphCache {
                file_hashes: cached.file_hashes,
            },
            store,
        ))
    }

    pub fn save(path: &Path, store: &GraphStore, file_hashes: &HashMap<String, String>) {
        let edges: Vec<CachedEdge> = store
            .extracted_edges()
            .iter()
            .map(|edge| CachedEdge {
                source: edge.source.clone(),
                target: edge.target.clone(),
                relation: edge.relation.clone(),
                confidence: edge.confidence.clone(),
                source_location: edge.source_location.clone(),
            })
            .collect();

        let cache_file = CacheFile {
            version: CACHE_VERSION,
            file_hashes: file_hashes.clone(),
            nodes: store.all_nodes().into_iter().cloned().collect(),
            edges,
        };

        let Ok(json) = serde_json::to_string_pretty(&cache_file) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&temporary, json).is_ok() && std::fs::rename(&temporary, path).is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
    }

    pub fn is_stale(&self, path_key: &str, current_hash: &str) -> bool {
        match self.file_hashes.get(path_key) {
            Some(cached) => cached != current_hash,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::extract::ExtractedNode;

    #[test]
    fn a_saved_cache_loads_back_and_leaves_no_temporary() {
        let dir = tempfile::tempdir().expect("cache dir");
        let path = dir.path().join("graph").join("cache.json");
        let mut store = GraphStore::new();
        store.add_node(ExtractedNode {
            id: "cached::symbol".to_string(),
            label: "symbol".to_string(),
            source_file: "src/lib.rs".to_string(),
            source_location: "1".to_string(),
            kind: "function".to_string(),
        });
        let hashes = HashMap::from([("src/lib.rs".to_string(), "abc".to_string())]);

        GraphCache::save(&path, &store, &hashes);

        let (cache, loaded) = GraphCache::load(&path).expect("cache loads back");
        assert_eq!(loaded.stats().node_count, 1);
        assert!(!cache.is_stale("src/lib.rs", "abc"));
        assert!(cache.is_stale("src/lib.rs", "def"));

        let left_behind: Vec<String> = std::fs::read_dir(path.parent().expect("parent"))
            .expect("cache dir")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(left_behind, vec!["cache.json".to_string()]);
    }
}
