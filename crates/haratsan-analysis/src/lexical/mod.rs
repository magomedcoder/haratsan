mod sparse;
mod store;

pub use sparse::{sparse_grams_for_text, tokenize_query};
pub use store::{LexicalHit, LexicalIndex};

use std::path::Path;

use crate::chunking::{AstChunk, ChunkStore};
use crate::merkle::MerkleDiff;

pub fn refresh_from_chunks(
    workspace: &Path,
    chunks: &ChunkStore,
    stale_rels: &[String],
    removed_rels: &[String],
) -> anyhow::Result<LexicalIndex> {
    let mut index = LexicalIndex::load(workspace);
    for rel in removed_rels {
        index.remove_file(rel);
    }
    for rel in stale_rels {
        let file_chunks: Vec<AstChunk> = chunks.chunks_for_file(rel).cloned().collect();
        index.replace_file(rel, &file_chunks);
    }
    index.save(workspace)?;
    Ok(index)
}

pub fn refresh_from_diff(
    workspace: &Path,
    chunks: &ChunkStore,
    diff: &MerkleDiff,
) -> anyhow::Result<LexicalIndex> {
    refresh_from_chunks(workspace, chunks, &diff.stale, &diff.removed)
}

pub fn rebuild_all(workspace: &Path, chunks: &ChunkStore) -> anyhow::Result<LexicalIndex> {
    let mut index = LexicalIndex::default();
    let mut by_file: std::collections::HashMap<String, Vec<AstChunk>> =
        std::collections::HashMap::new();
    for c in chunks.all() {
        by_file.entry(c.file.clone()).or_default().push(c.clone());
    }
    for (rel, file_chunks) in by_file {
        index.replace_file(&rel, &file_chunks);
    }
    index.save(workspace)?;
    Ok(index)
}

pub fn lexical_search(workspace: &Path, query: &str, limit: usize) -> Vec<LexicalHit> {
    LexicalIndex::load(workspace).search(query, limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunking::{AstChunker, ChunkOptions, ChunkStore};

    #[test]
    fn finds_symbol_via_sparse_index() {
        crate::with_temp_home(|| {
            let dir = tempfile::tempdir().unwrap();
            let ws = dir.path();
            let src = "pub fn authenticate_user() {}\npub fn other() {}\n";
            let chunker = AstChunker::new().unwrap();
            let chunks = chunker.chunk_file(
                std::path::Path::new("lib.rs"),
                "lib.rs",
                src,
                &ChunkOptions::default(),
            );
            let mut store = ChunkStore::default();
            store.replace_file("lib.rs", "h1", chunks);
            store.save(ws).unwrap();
            let idx = rebuild_all(ws, &store).unwrap();
            let hits = idx.search("authenticate", 5);
            assert!(!hits.is_empty(), "{hits:?}");
            assert!(
                hits[0]
                    .symbol
                    .as_deref()
                    .unwrap_or("")
                    .contains("authenticate")
                    || hits[0].chunk_id.contains("authenticate")
            );
        });
    }
}
