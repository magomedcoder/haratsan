use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::sparse::{sparse_grams_for_text, tokenize_query};
use crate::chunking::AstChunk;

const STORE_VERSION: u32 = 1;
const DF_DROP_RATIO: f32 = 0.55;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexicalHit {
    pub chunk_id: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub symbol: Option<String>,
    pub kind: String,
    pub score: f64,
    pub why: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ChunkMeta {
    chunk_id: String,
    file: String,
    start_line: usize,
    end_line: usize,
    symbol: Option<String>,
    kind: String,
    text_hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LexicalIndex {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    postings: HashMap<String, Vec<String>>,
    #[serde(default)]
    chunks: HashMap<String, ChunkMeta>,
    #[serde(default)]
    file_chunks: HashMap<String, Vec<String>>,
}

impl LexicalIndex {
    pub fn cache_dir(workspace: &Path) -> PathBuf {
        crate::workspace_cache::workspace_cache_dir(workspace, "lexical")
    }

    fn path(dir: &Path) -> PathBuf {
        dir.join("index.json")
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
        std::fs::write(Self::path(&dir), serde_json::to_string(self)?)?;
        Ok(())
    }

    pub fn posting_count(&self) -> usize {
        self.postings.len()
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn remove_file(&mut self, rel: &str) {
        let Some(ids) = self.file_chunks.remove(rel) else {
            return;
        };
        for id in ids {
            self.remove_chunk(&id);
        }
    }

    fn remove_chunk(&mut self, chunk_id: &str) {
        if self.chunks.remove(chunk_id).is_none() {
            return;
        }
        self.postings.retain(|_, ids| {
            ids.retain(|id| id != chunk_id);
            !ids.is_empty()
        });
    }

    pub fn replace_file(&mut self, rel: &str, chunks: &[AstChunk]) {
        self.remove_file(rel);
        let mut ids = Vec::new();
        for c in chunks {
            self.index_chunk(c);
            ids.push(c.chunk_id.clone());
        }
        if !ids.is_empty() {
            self.file_chunks.insert(rel.to_string(), ids);
        }
        self.version = STORE_VERSION;
        self.drop_high_df_grams();
    }

    fn index_chunk(&mut self, c: &AstChunk) {
        let grams = sparse_grams_for_text(&c.text, c.symbol.as_deref(), &c.file);
        self.chunks.insert(
            c.chunk_id.clone(),
            ChunkMeta {
                chunk_id: c.chunk_id.clone(),
                file: c.file.clone(),
                start_line: c.start_line,
                end_line: c.end_line,
                symbol: c.symbol.clone().or(c.qualname.clone()),
                kind: c.kind.clone(),
                text_hash: c.text_hash.clone(),
            },
        );
        for g in grams {
            self.postings.entry(g).or_default().push(c.chunk_id.clone());
        }
    }

    fn drop_high_df_grams(&mut self) {
        if self.chunks.len() < 8 {
            return;
        }
        let n = self.chunks.len() as f32;
        self.postings.retain(|_, ids| {
            let df = ids.len() as f32 / n;
            df < DF_DROP_RATIO
        });
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<LexicalHit> {
        let toks = tokenize_query(query);
        if toks.is_empty() || self.chunks.is_empty() {
            return Vec::new();
        }
        let q_lower = query.to_lowercase();
        let mut scores: HashMap<String, f64> = HashMap::new();
        let mut why: HashMap<String, String> = HashMap::new();

        for (i, tok) in toks.iter().enumerate() {
            let weight = if i == 0 { 3.0 } else { 1.0 };
            if let Some(ids) = self.postings.get(tok) {
                let idf = 1.0 + (self.chunks.len() as f64 / (1 + ids.len()) as f64).ln();
                for id in ids {
                    *scores.entry(id.clone()).or_default() += weight * idf;
                    why.entry(id.clone())
                        .or_insert_with(|| format!("lexical:{tok}"));
                }
            }
        }

        for (id, meta) in &self.chunks {
            if let Some(sym) = &meta.symbol {
                let s = sym.to_lowercase();
                if s == q_lower || s.ends_with(&format!("::{q_lower}")) {
                    *scores.entry(id.clone()).or_default() += 50.0;
                    why.insert(id.clone(), "lexical:exact_symbol".into());
                } else if s.contains(&q_lower) {
                    *scores.entry(id.clone()).or_default() += 10.0;
                    why.entry(id.clone())
                        .or_insert_with(|| "lexical:symbol_substr".into());
                }
            }
        }

        let mut ranked: Vec<_> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        ranked.truncate(limit);

        ranked
            .into_iter()
            .filter_map(|(id, score)| {
                let meta = self.chunks.get(&id)?;
                Some(LexicalHit {
                    chunk_id: meta.chunk_id.clone(),
                    file: meta.file.clone(),
                    start_line: meta.start_line,
                    end_line: meta.end_line,
                    symbol: meta.symbol.clone(),
                    kind: meta.kind.clone(),
                    score,
                    why: why.get(&id).cloned().unwrap_or_else(|| "lexical".into()),
                })
            })
            .collect()
    }

    pub fn chunk_ids_for_query(&self, query: &str, limit: usize) -> HashSet<String> {
        self.search(query, limit)
            .into_iter()
            .map(|h| h.chunk_id)
            .collect()
    }
}
