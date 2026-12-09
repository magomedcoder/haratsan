use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use super::chunk::chunk_file;
use super::client::EmbeddingClient;
use crate::chunking::AstChunker;
use crate::graph::store::GraphStore;
use crate::workspace_scan::{self, SourceFile};

const INDEX_VERSION: u32 = 1;
const CHARS_PER_TOKEN_ESTIMATE: usize = 4;
const EMBED_BATCH_TOKEN_BUDGET: usize = 350;
const EMBED_BATCH_CHAR_BUDGET: usize = EMBED_BATCH_TOKEN_BUDGET * CHARS_PER_TOKEN_ESTIMATE;
const EMBED_BATCH_MAX_COUNT: usize = 64;
const EMBED_CONCURRENCY: usize = 4;
const EXPANSION_DECAY: f32 = 0.6;
const DIVERSITY_CANDIDATE_LIMIT: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedChunk {
    pub id: String,
    pub symbol: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub vector: Vec<f32>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EmbeddingIndex {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    file_hashes: HashMap<String, String>,
    #[serde(default)]
    pub module_sketches: HashMap<String, super::sketch::EllipsoidSketch>,
    #[serde(default)]
    chunks: Vec<EmbeddedChunk>,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub id: String,
    pub symbol: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub score: f32,
    pub expanded_from: Option<String>,
    pub snippet: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Meta {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    file_hashes: HashMap<String, String>,
    #[serde(default)]
    module_sketches: HashMap<String, super::sketch::EllipsoidSketch>,
}

impl EmbeddingIndex {
    pub fn cache_dir(workspace: &Path) -> PathBuf {
        crate::workspace_cache::workspace_cache_dir(workspace, "embeddings")
    }

    fn chunks_path(dir: &Path) -> PathBuf {
        dir.join("chunks.json")
    }
    fn meta_path(dir: &Path) -> PathBuf {
        dir.join("meta.json")
    }

    pub fn load(workspace: &Path) -> Self {
        let dir = Self::cache_dir(workspace);
        let meta: Meta = std::fs::read_to_string(Self::meta_path(&dir))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if meta.version != INDEX_VERSION {
            return Self::default();
        }
        let chunks = std::fs::read_to_string(Self::chunks_path(&dir))
            .map(|s| {
                s.lines()
                    .filter_map(|line| serde_json::from_str::<EmbeddedChunk>(line).ok())
                    .collect()
            })
            .unwrap_or_default();
        Self {
            version: INDEX_VERSION,
            file_hashes: meta.file_hashes,
            module_sketches: meta.module_sketches,
            chunks,
        }
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    pub fn build_or_update(
        workspace: &Path,
        client: &EmbeddingClient,
        compile_workers: usize,
        _cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        let scan = workspace_scan::scan_workspace(workspace);
        Self::build_or_update_from_scan(workspace, &scan, client, compile_workers, _cancel)
    }

    pub fn build_or_update_from_scan(
        workspace: &Path,
        scan: &[SourceFile],
        client: &EmbeddingClient,
        compile_workers: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        let mut previous = Self::load(workspace);
        let mut new_hashes: HashMap<String, String> = HashMap::new();
        let mut kept: Vec<EmbeddedChunk> = Vec::new();
        let mut stale_files: Vec<(PathBuf, String, String)> = Vec::new();

        let mut prev_by_file: HashMap<String, Vec<EmbeddedChunk>> = HashMap::new();
        for chunk in std::mem::take(&mut previous.chunks) {
            prev_by_file
                .entry(chunk.file.clone())
                .or_default()
                .push(chunk);
        }

        for file in scan {
            new_hashes.insert(file.rel.clone(), file.hash.clone());
            if previous.file_hashes.get(&file.rel) == Some(&file.hash)
                && let Some(chunks) = prev_by_file.get(&file.rel)
            {
                kept.extend(chunks.iter().cloned());
            } else {
                stale_files.push((file.path.clone(), file.rel.clone(), file.hash.clone()));
            }
        }

        let threads = if compile_workers > 0 {
            compile_workers
        } else {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        };

        let store = crate::chunking::ChunkStore::load(workspace);
        let chunker = AstChunker::new()?;
        let parse_one = |(path, rel, _hash): &(PathBuf, String, String)| {
            let from_store: Vec<_> = store.chunks_for_file(rel).cloned().collect();
            if !from_store.is_empty() {
                let chunks = from_store
                    .into_iter()
                    .map(super::chunk::ast_to_embed_chunk)
                    .collect();
                return Some((rel.clone(), chunks));
            }
            let content = std::fs::read_to_string(path).ok()?;
            Some((rel.clone(), chunk_file(&chunker, path, rel, &content)))
        };

        let parsed: Vec<(String, Vec<super::chunk::Chunk>)> = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()?
            .install(|| stale_files.par_iter().filter_map(parse_one).collect());

        let dir = Self::cache_dir(workspace);
        let mut index = Self {
            version: INDEX_VERSION,
            file_hashes: new_hashes,
            module_sketches: HashMap::new(),
            chunks: kept,
        };
        index.rewrite_cache(&dir)?;

        let chunks_path = Self::chunks_path(&dir);
        for batch in parsed.chunks(EMBED_CONCURRENCY) {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                break;
            }
            let embedded_batch: Vec<FileEmbed> = batch
                .par_iter()
                .filter_map(|(_rel, chunks)| embed_file(client, chunks).ok())
                .collect();
            for embedded in embedded_batch {
                append_chunks(&chunks_path, &embedded)?;
                index.chunks.extend(embedded);
            }
        }

        let mut chunks_by_file: HashMap<String, Vec<&[f32]>> = HashMap::new();
        for chunk in &index.chunks {
            chunks_by_file
                .entry(chunk.file.clone())
                .or_default()
                .push(&chunk.vector);
        }
        for (file, vectors) in chunks_by_file {
            index
                .module_sketches
                .insert(file, super::sketch::EllipsoidSketch::compute(&vectors));
        }
        index.write_meta(&dir)?;
        Ok(index)
    }

    fn rewrite_cache(&self, dir: &Path) -> Result<()> {
        std::fs::create_dir_all(dir)?;
        let mut body = String::new();
        for chunk in &self.chunks {
            if let Ok(line) = serde_json::to_string(chunk) {
                body.push_str(&line);
                body.push('\n');
            }
        }
        std::fs::write(Self::chunks_path(dir), body)?;
        self.write_meta(dir)?;
        Ok(())
    }

    fn write_meta(&self, dir: &Path) -> Result<()> {
        let meta = Meta {
            version: self.version,
            file_hashes: self.file_hashes.clone(),
            module_sketches: self.module_sketches.clone(),
        };
        std::fs::create_dir_all(dir)?;
        std::fs::write(Self::meta_path(dir), serde_json::to_string(&meta)?)?;
        Ok(())
    }

    fn diversify(&self, mut scored: Vec<(usize, f32)>) -> Vec<(usize, f32)> {
        const DIVERSITY_THRESHOLD: f32 = 0.85;
        const DIVERSITY_PENALTY: f32 = 0.5;

        scored.truncate(DIVERSITY_CANDIDATE_LIMIT);
        let mut selected_seed_indices: Vec<usize> = Vec::new();
        let mut penalized_scores: Vec<(usize, f32)> = Vec::with_capacity(scored.len());

        for (idx, original_score) in scored {
            let chunk = &self.chunks[idx];
            let mut score = original_score;
            let mut penalized = false;
            for &s_idx in &selected_seed_indices {
                let sim = cosine(&chunk.vector, &self.chunks[s_idx].vector);
                if sim > DIVERSITY_THRESHOLD {
                    score *= DIVERSITY_PENALTY;
                    penalized = true;
                    break;
                }
            }
            if !penalized {
                selected_seed_indices.push(idx);
            }
            penalized_scores.push((idx, score));
        }

        penalized_scores.sort_by(|a, b| b.1.total_cmp(&a.1));
        penalized_scores
    }

    pub fn search(
        &self,
        query_vector: &[f32],
        graph: Option<&GraphStore>,
        top_k: usize,
        semantic_budget_tokens: usize,
    ) -> Vec<SearchHit> {
        if self.chunks.is_empty() || query_vector.is_empty() {
            return Vec::new();
        }

        let mut candidate_files = std::collections::HashSet::new();
        let threshold = 0.35;
        for (file, sketch) in &self.module_sketches {
            if sketch.matches(query_vector, threshold).inside {
                candidate_files.insert(file.clone());
            }
        }
        let filter_candidates = !candidate_files.is_empty();

        let mut scored: Vec<(usize, f32)> = self
            .chunks
            .iter()
            .enumerate()
            .filter(|(_, c)| !filter_candidates || candidate_files.contains(&c.file))
            .map(|(i, c)| (i, cosine(query_vector, &c.vector)))
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));

        let mut best: HashMap<String, SearchHit> = HashMap::new();
        let id_to_index: HashMap<&str, usize> = self
            .chunks
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.as_str(), i))
            .collect();

        let seed_count = top_k.saturating_mul(2).max(top_k);
        let penalized_scores = self.diversify(scored);

        for &(idx, score) in penalized_scores.iter().take(seed_count) {
            let chunk = &self.chunks[idx];
            insert_hit(&mut best, hit_from(chunk, score, None));

            if let Some(graph) = graph {
                for result in graph.lookup(&chunk.symbol) {
                    if result.node.id != chunk.id {
                        continue;
                    }
                    for edge in result.callers.iter().chain(result.callees.iter()) {
                        if let Some(&nidx) = id_to_index.get(edge.node_id.as_str()) {
                            let n = &self.chunks[nidx];
                            let boosted = score * EXPANSION_DECAY;
                            insert_hit(&mut best, hit_from(n, boosted, Some(chunk.symbol.clone())));
                        }
                    }
                }
            }
        }

        let mut hits: Vec<SearchHit> = best.into_values().collect();
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));

        let mut total_tokens = 0;
        let mut final_hits = Vec::new();
        for hit in hits {
            let chunk_lines = hit.end_line.saturating_sub(hit.start_line) + 1;
            let chunk_tokens = chunk_lines * 10;
            if total_tokens + chunk_tokens > semantic_budget_tokens && !final_hits.is_empty() {
                break;
            }
            total_tokens += chunk_tokens;
            final_hits.push(hit);
            if final_hits.len() >= top_k {
                break;
            }
        }
        final_hits
    }
}

type FileEmbed = Vec<EmbeddedChunk>;

fn embed_file(client: &EmbeddingClient, chunks: &[super::chunk::Chunk]) -> Result<FileEmbed> {
    let mut embedded = Vec::with_capacity(chunks.len());
    for batch in batches_within_budget(chunks) {
        let inputs: Vec<String> = batch.iter().map(|c| c.text.clone()).collect();
        let vectors = client.embed(&inputs)?;
        for (chunk, vector) in batch.iter().zip(vectors) {
            embedded.push(EmbeddedChunk {
                id: chunk.id.clone(),
                symbol: chunk.symbol.clone(),
                file: chunk.file.clone(),
                start_line: chunk.start_line,
                end_line: chunk.end_line,
                vector,
            });
        }
    }
    Ok(embedded)
}

fn insert_hit(best: &mut HashMap<String, SearchHit>, hit: SearchHit) {
    match best.get(&hit.id) {
        Some(existing) if existing.score >= hit.score => {}
        _ => {
            best.insert(hit.id.clone(), hit);
        }
    }
}

fn hit_from(chunk: &EmbeddedChunk, score: f32, expanded_from: Option<String>) -> SearchHit {
    SearchHit {
        id: chunk.id.clone(),
        symbol: chunk.symbol.clone(),
        file: chunk.file.clone(),
        start_line: chunk.start_line,
        end_line: chunk.end_line,
        score,
        expanded_from,
        snippet: None,
    }
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

fn batches_within_budget(chunks: &[super::chunk::Chunk]) -> Vec<&[super::chunk::Chunk]> {
    let mut batches = Vec::new();
    let mut start = 0;
    let mut running_chars = 0usize;
    for (i, chunk) in chunks.iter().enumerate() {
        let len = chunk.text.len();
        let would_exceed = running_chars > 0
            && (running_chars + len > EMBED_BATCH_CHAR_BUDGET
                || i - start >= EMBED_BATCH_MAX_COUNT);
        if would_exceed {
            batches.push(&chunks[start..i]);
            start = i;
            running_chars = 0;
        }
        running_chars += len;
    }
    if start < chunks.len() {
        batches.push(&chunks[start..]);
    }
    batches
}

fn append_chunks(path: &Path, chunks: &[EmbeddedChunk]) -> Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut body = String::new();
    for chunk in chunks {
        if let Ok(line) = serde_json::to_string(chunk) {
            body.push_str(&line);
            body.push('\n');
        }
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    f.write_all(body.as_bytes())?;
    Ok(())
}
