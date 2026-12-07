use std::path::Path;

use crate::chunking::{AstChunk, AstChunker, ChunkOptions};

#[derive(Debug, Clone)]
pub struct Chunk {
    pub id: String,
    pub symbol: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub text: String,
}

pub fn chunk_file(chunker: &AstChunker, path: &Path, rel_path: &str, content: &str) -> Vec<Chunk> {
    let opts = ChunkOptions::default();
    chunker
        .chunk_file(path, rel_path, content, &opts)
        .into_iter()
        .map(ast_to_embed_chunk)
        .collect()
}

pub fn ast_to_embed_chunk(c: AstChunk) -> Chunk {
    let symbol = c
        .qualname
        .clone()
        .or(c.symbol.clone())
        .unwrap_or_else(|| c.chunk_id.clone());
    let header = format!("{} ({}) in {}", symbol, c.kind, c.file);
    let text = format!("{header}\n{}", c.text);
    Chunk {
        id: c.chunk_id,
        symbol,
        file: c.file,
        start_line: c.start_line,
        end_line: c.end_line,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embed_chunks_come_from_ast_boundaries() {
        let src = "pub fn alpha() {}\npub fn beta() {}\n";
        let chunker = AstChunker::new().unwrap();
        let chunks = chunk_file(&chunker, Path::new("lib.rs"), "lib.rs", src);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().any(|c| c.symbol.contains("alpha")));
        assert!(chunks.iter().any(|c| c.symbol.contains("beta")));
    }

    #[test]
    fn non_code_falls_back() {
        let chunker = AstChunker::new().unwrap();
        let src = "hello\nworld\n";
        let chunks = chunk_file(&chunker, Path::new("a.txt"), "a.txt", src);
        assert_eq!(chunks.len(), 1);
        assert!(chunks[0].id.contains("fallback"));
    }
}
