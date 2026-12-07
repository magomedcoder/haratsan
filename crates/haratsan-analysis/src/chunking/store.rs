use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::AstChunk;

const STORE_VERSION: u32 = 1;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkStoreMeta {
    pub version: u32,
    #[serde(default)]
    pub file_hashes: HashMap<String, String>,
    #[serde(default)]
    pub chunk_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChunkStore {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    file_hashes: HashMap<String, String>,
    #[serde(default)]
    chunks: Vec<AstChunk>,
}

impl ChunkStore {
    pub fn cache_dir(workspace: &Path) -> PathBuf {
        crate::workspace_cache::workspace_cache_dir(workspace, "chunks")
    }

    fn chunks_path(dir: &Path) -> PathBuf {
        dir.join("chunks.jsonl")
    }

    fn meta_path(dir: &Path) -> PathBuf {
        dir.join("meta.json")
    }

    pub fn load(workspace: &Path) -> Self {
        let dir = Self::cache_dir(workspace);
        let meta: ChunkStoreMeta = std::fs::read_to_string(Self::meta_path(&dir))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if meta.version != STORE_VERSION {
            return Self::default();
        }
        let chunks = std::fs::read_to_string(Self::chunks_path(&dir))
            .map(|s| {
                s.lines()
                    .filter_map(|line| serde_json::from_str::<AstChunk>(line).ok())
                    .collect()
            })
            .unwrap_or_default();
        Self {
            version: STORE_VERSION,
            file_hashes: meta.file_hashes,
            chunks,
        }
    }

    pub fn save(&self, workspace: &Path) -> anyhow::Result<()> {
        let dir = Self::cache_dir(workspace);
        std::fs::create_dir_all(&dir)?;
        let mut body = String::new();
        for chunk in &self.chunks {
            body.push_str(&serde_json::to_string(chunk)?);
            body.push('\n');
        }
        std::fs::write(Self::chunks_path(&dir), body)?;
        let meta = ChunkStoreMeta {
            version: STORE_VERSION,
            file_hashes: self.file_hashes.clone(),
            chunk_count: self.chunks.len(),
        };
        std::fs::write(Self::meta_path(&dir), serde_json::to_string_pretty(&meta)?)?;
        Ok(())
    }

    pub fn meta(&self) -> ChunkStoreMeta {
        ChunkStoreMeta {
            version: if self.version == 0 {
                STORE_VERSION
            } else {
                self.version
            },
            file_hashes: self.file_hashes.clone(),
            chunk_count: self.chunks.len(),
        }
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    pub fn all(&self) -> &[AstChunk] {
        &self.chunks
    }

    pub fn file_hash(&self, rel: &str) -> Option<&str> {
        self.file_hashes.get(rel).map(String::as_str)
    }

    pub fn chunks_for_file(&self, rel: &str) -> impl Iterator<Item = &AstChunk> {
        self.chunks.iter().filter(move |c| c.file == rel)
    }

    pub fn retain_files<F: FnMut(&String) -> bool>(&mut self, mut keep: F) {
        self.file_hashes.retain(|k, _| keep(k));
        self.chunks
            .retain(|c| self.file_hashes.contains_key(&c.file));
    }

    pub fn replace_file(&mut self, rel: &str, hash: &str, chunks: Vec<AstChunk>) {
        self.chunks.retain(|c| c.file != rel);
        self.chunks.extend(chunks);
        self.file_hashes.insert(rel.to_string(), hash.to_string());
        self.version = STORE_VERSION;
    }

    pub fn set_file_hashes(&mut self, hashes: HashMap<String, String>) {
        self.file_hashes = hashes;
        self.version = STORE_VERSION;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunking::{AstChunker, ChunkOptions};
    use std::path::Path;

    #[test]
    fn store_roundtrip_keeps_ast_chunks() {
        let dir = tempfile::tempdir().unwrap();
        let ws = dir.path();
        let src = "pub fn one() {}\npub fn two() {}\n";
        let chunker = AstChunker::new().unwrap();
        let chunks =
            chunker.chunk_file(Path::new("lib.rs"), "lib.rs", src, &ChunkOptions::default());
        assert!(chunks.len() >= 2);

        let mut store = ChunkStore::default();
        store.replace_file("lib.rs", "hash1", chunks.clone());
        store.save(ws).unwrap();

        let loaded = ChunkStore::load(ws);
        assert_eq!(loaded.len(), chunks.len());
        assert_eq!(loaded.file_hash("lib.rs"), Some("hash1"));
        assert_eq!(loaded.all()[0].chunk_id, chunks[0].chunk_id);
        assert_eq!(loaded.all()[0].text_hash, chunks[0].text_hash);
    }
}
