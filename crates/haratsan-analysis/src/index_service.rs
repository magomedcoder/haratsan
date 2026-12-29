use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use serde::Serialize;

use crate::chunking::{self, ChunkOptions, ChunkStore};
use crate::embeddings::{EmbeddingClient, EmbeddingIndex};
use crate::graph;
use crate::lexical::{self, LexicalHit, LexicalIndex};
use crate::map;
use crate::merkle::MerkleStore;
use crate::semantic;
use crate::summaries::{self, SummaryStore};
use crate::workspace_scan::{self, SourceFile, sha256};
use haratsan_core::config::AnalysisConfig;
use haratsan_core::config::LlmConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Lexical,
    Semantic,
    Hybrid,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexStatus {
    pub freshness: String,
    pub merkle_root: String,
    pub file_count: usize,
    pub chunk_count: usize,
    pub posting_count: usize,
    pub vector_count: usize,
    pub summary_count: usize,
    pub graph_nodes: usize,
    pub embeddings_enabled: bool,
    pub building: bool,
}

#[derive(Debug, Clone)]
pub struct HybridHit {
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub symbol: Option<String>,
    pub kind: Option<String>,
    pub score: f64,
    pub why: String,
    pub chunk_id: Option<String>,
}

pub struct IndexService;

impl IndexService {
    pub fn status(workspace: &Path, analysis: &AnalysisConfig) -> IndexStatus {
        let scan = workspace_scan::scan_workspace(workspace);
        let merkle = MerkleStore::load(workspace);
        let chunks = ChunkStore::load(workspace);
        let lexical = LexicalIndex::load(workspace);
        let embeddings = EmbeddingIndex::load(workspace);
        let summaries = SummaryStore::load(workspace);
        let graph_nodes = graph::ensure_graph_store(workspace, analysis.graph)
            .map(|g| g.stats().node_count)
            .unwrap_or(0);
        let freshness = merkle.freshness_against(&scan);
        IndexStatus {
            freshness: freshness.as_str().into(),
            merkle_root: merkle.root,
            file_count: scan.len(),
            chunk_count: chunks.len(),
            posting_count: lexical.posting_count(),
            vector_count: embeddings.len(),
            summary_count: summaries.modules.len(),
            graph_nodes,
            embeddings_enabled: analysis.embeddings,
            building: false,
        }
    }

    pub fn status_json(workspace: &Path, analysis: &AnalysisConfig) -> String {
        serde_json::to_string_pretty(&Self::status(workspace, analysis))
            .unwrap_or_else(|_| "{}".into())
    }

    pub fn ensure(
        workspace: &Path,
        analysis: &AnalysisConfig,
        llm: Option<&LlmConfig>,
        cancel: Option<&AtomicBool>,
    ) -> Result<IndexStatus> {
        let scan = workspace_scan::scan_workspace(workspace);
        let mut merkle = MerkleStore::load(workspace);
        let diff = merkle.diff_scan(&scan);

        if !diff.needs_work() && !merkle.is_empty() {
            let _ = ChunkStore::load(workspace);
            let _ = LexicalIndex::load(workspace);
            return Ok(Self::status(workspace, analysis));
        }

        Self::apply_diff(workspace, &scan, &diff, analysis, llm, cancel)?;
        merkle.apply_scan(&scan);
        merkle.save(workspace)?;
        Ok(Self::status(workspace, analysis))
    }

    pub fn rebuild(
        workspace: &Path,
        analysis: &AnalysisConfig,
        llm: Option<&LlmConfig>,
        cancel: Option<&AtomicBool>,
    ) -> Result<IndexStatus> {
        for name in ["merkle", "chunks", "lexical", "embeddings"] {
            let dir = crate::workspace_cache::workspace_cache_dir(workspace, name);
            let _ = std::fs::remove_dir_all(&dir);
        }
        let _ = std::fs::remove_file(summaries::SummaryStore::path(workspace));

        let scan = workspace_scan::scan_workspace(workspace);
        let diff = MerkleDiffAll {
            stale: scan.iter().map(|f| f.rel.clone()).collect(),
            removed: vec![],
        };
        Self::apply_diff(
            workspace,
            &scan,
            &crate::merkle::MerkleDiff {
                stale: diff.stale,
                removed: diff.removed,
                unchanged: 0,
            },
            analysis,
            llm,
            cancel,
        )?;
        let merkle = MerkleStore::from_scan(&scan);
        merkle.save(workspace)?;

        if analysis.graph {
            let _ = graph::ensure_graph_store(workspace, true);
        }
        Ok(Self::status(workspace, analysis))
    }

    pub fn touch(workspace: &Path, rel_paths: &[String], analysis: &AnalysisConfig) -> Result<()> {
        let mut updates = Vec::new();
        let mut stale = Vec::new();
        let mut removed = Vec::new();
        for rel in rel_paths {
            let abs = workspace.join(rel);
            if abs.is_file() {
                if let Ok(content) = std::fs::read_to_string(&abs) {
                    let hash = sha256(&content);
                    updates.push((rel.clone(), Some(hash.clone())));
                    stale.push(rel.clone());
                }
            } else {
                updates.push((rel.clone(), None));
                removed.push(rel.clone());
            }
        }
        let mut merkle = MerkleStore::load(workspace);
        merkle.touch(&updates);
        merkle.save(workspace)?;

        let scan_subset: Vec<SourceFile> = stale
            .iter()
            .filter_map(|rel| {
                let path = workspace.join(rel);
                let content = std::fs::read_to_string(&path).ok()?;
                Some(SourceFile {
                    path,
                    rel: rel.clone(),
                    hash: sha256(&content),
                })
            })
            .collect();

        let opts = ChunkOptions::default();
        let mut chunks = ChunkStore::load(workspace);
        let chunker = chunking::AstChunker::new()?;
        for f in &scan_subset {
            let content = std::fs::read_to_string(&f.path).unwrap_or_default();
            let file_chunks = chunker.chunk_file(&f.path, &f.rel, &content, &opts);
            chunks.replace_file(&f.rel, &f.hash, file_chunks);
        }
        for rel in &removed {
            chunks.replace_file(rel, "", vec![]);
        }
        if !removed.is_empty() {
            chunks.retain_files(|r| !removed.contains(r));
        }
        chunks.save(workspace)?;
        lexical::refresh_from_chunks(workspace, &chunks, &stale, &removed)?;

        let map = map::build_project_map(workspace, 3).ok();
        let _ = summaries::ensure_summaries(workspace, &chunks, map.as_ref(), false);

        if analysis.embeddings {
            let _ = analysis;
        }
        let _ = scan_subset;
        Ok(())
    }

    pub fn search(
        workspace: &Path,
        query: &str,
        mode: SearchMode,
        analysis: &AnalysisConfig,
        llm: Option<&LlmConfig>,
        limit: usize,
    ) -> Result<Vec<HybridHit>> {
        let limit = limit.max(1);
        match mode {
            SearchMode::Lexical => Ok(lexical::lexical_search(workspace, query, limit)
                .into_iter()
                .map(lexical_to_hybrid)
                .collect()),
            SearchMode::Semantic => {
                if !analysis.embeddings {
                    return Ok(lexical::lexical_search(workspace, query, limit)
                        .into_iter()
                        .map(lexical_to_hybrid)
                        .collect());
                }
                let llm = llm.ok_or_else(|| anyhow::anyhow!("llm required for semantic search"))?;
                let json = semantic::semantic_search(workspace, query, llm, analysis, &[])?;
                Ok(parse_semantic_json(&json, limit))
            }
            SearchMode::Hybrid => {
                let mut lexical_hits = lexical::lexical_search(workspace, query, limit);
                let mut out: Vec<HybridHit> =
                    lexical_hits.drain(..).map(lexical_to_hybrid).collect();
                if analysis.embeddings {
                    if let Some(llm) = llm {
                        if let Ok(json) =
                            semantic::semantic_search(workspace, query, llm, analysis, &[])
                        {
                            for h in parse_semantic_json(&json, limit) {
                                if out.iter().any(|o| {
                                    o.file == h.file
                                        && o.start_line == h.start_line
                                        && o.symbol == h.symbol
                                }) {
                                    continue;
                                }
                                let mut h = h;
                                h.score *= 0.5;
                                out.push(h);
                            }
                        }
                    }
                }
                out.sort_by(|a, b| {
                    b.score
                        .partial_cmp(&a.score)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                out.truncate(limit);
                Ok(out)
            }
        }
    }

    fn apply_diff(
        workspace: &Path,
        scan: &[SourceFile],
        diff: &crate::merkle::MerkleDiff,
        analysis: &AnalysisConfig,
        llm: Option<&LlmConfig>,
        cancel: Option<&AtomicBool>,
    ) -> Result<()> {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Ok(());
        }
        let opts = ChunkOptions::default();
        let mut chunks = ChunkStore::load(workspace);
        let chunker = chunking::AstChunker::new()?;

        for rel in &diff.removed {
            chunks.retain_files(|r| r != rel);
        }

        let stale_files: Vec<&SourceFile> = scan
            .iter()
            .filter(|f| diff.stale.iter().any(|s| s == &f.rel))
            .collect();
        for f in stale_files {
            let content = std::fs::read_to_string(&f.path).unwrap_or_default();
            let file_chunks = chunker.chunk_file(&f.path, &f.rel, &content, &opts);
            chunks.replace_file(&f.rel, &f.hash, file_chunks);
        }
        if chunks.is_empty() && !scan.is_empty() {
            for f in scan {
                let content = std::fs::read_to_string(&f.path).unwrap_or_default();
                let file_chunks = chunker.chunk_file(&f.path, &f.rel, &content, &opts);
                chunks.replace_file(&f.rel, &f.hash, file_chunks);
            }
        }
        chunks.save(workspace)?;

        if !chunks.is_empty() && LexicalIndex::load(workspace).chunk_count() == 0 {
            lexical::rebuild_all(workspace, &chunks)?;
        } else {
            lexical::refresh_from_diff(workspace, &chunks, diff)?;
        }

        if analysis.graph {
            let _ = graph::ensure_graph_store(workspace, true);
        }

        if analysis.embeddings {
            if let Some(llm) = llm {
                if let Ok(model) = embeddings_model(llm, analysis) {
                    if let Ok(client) = EmbeddingClient::from_llm(llm, &model) {
                        let _ = EmbeddingIndex::build_or_update(workspace, &client, 0, cancel);
                    }
                }
            }
        }

        let proj_map = map::build_project_map(workspace, 3).ok();
        let _ = summaries::ensure_summaries(workspace, &chunks, proj_map.as_ref(), false);
        Ok(())
    }
}

struct MerkleDiffAll {
    stale: Vec<String>,
    removed: Vec<String>,
}

fn lexical_to_hybrid(h: LexicalHit) -> HybridHit {
    HybridHit {
        file: h.file,
        start_line: h.start_line,
        end_line: h.end_line,
        symbol: h.symbol,
        kind: Some(h.kind),
        score: h.score,
        why: h.why,
        chunk_id: Some(h.chunk_id),
    }
}

fn parse_semantic_json(json: &str, limit: usize) -> Vec<HybridHit> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let hits = v
        .get("hits")
        .and_then(|h| h.as_array())
        .cloned()
        .unwrap_or_default();
    hits.into_iter()
        .take(limit)
        .filter_map(|h| {
            Some(HybridHit {
                file: h.get("path")?.as_str()?.to_string(),
                start_line: h.get("start_line")?.as_u64()? as usize,
                end_line: h.get("end_line")?.as_u64().unwrap_or(0) as usize,
                symbol: h.get("symbol").and_then(|s| s.as_str()).map(str::to_string),
                kind: h.get("kind").and_then(|s| s.as_str()).map(str::to_string),
                score: h.get("score").and_then(|s| s.as_f64()).unwrap_or(0.0),
                why: h
                    .get("why")
                    .and_then(|s| s.as_str())
                    .unwrap_or("semantic")
                    .to_string(),
                chunk_id: None,
            })
        })
        .collect()
}

fn embeddings_model(llm: &LlmConfig, analysis: &AnalysisConfig) -> Result<String> {
    if !analysis.embeddings_model.is_empty() {
        return Ok(analysis.embeddings_model.clone());
    }
    if !llm.model.is_empty() {
        return Ok(llm.model.clone());
    }
    anyhow::bail!("embeddings model required");
}

#[cfg(test)]
mod tests {
    use super::*;
    use haratsan_core::config::AnalysisConfig;

    #[test]
    fn ensure_builds_merkle_chunks_lexical() {
        crate::with_temp_home(|| {
            let dir = tempfile::tempdir().unwrap();
            let ws = dir.path();
            std::fs::create_dir_all(ws.join("src")).unwrap();
            std::fs::write(ws.join("src/lib.rs"), "pub fn hello_world() {}\n").unwrap();
            let cfg = AnalysisConfig {
                embeddings: false,
                graph: false,
                ..AnalysisConfig::default()
            };
            let st = IndexService::ensure(ws, &cfg, None, None).unwrap();
            assert!(st.chunk_count >= 1, "{st:?}");
            assert!(st.posting_count >= 1, "{st:?}");
            assert!(!st.merkle_root.is_empty());
            let hits =
                IndexService::search(ws, "hello", SearchMode::Lexical, &cfg, None, 5).unwrap();
            assert!(!hits.is_empty(), "{hits:?}");
        });
    }

    #[test]
    fn benchmark_ensure_and_search_smoke() {
        crate::with_temp_home(|| {
            let dir = tempfile::tempdir().unwrap();
            let ws = dir.path();
            std::fs::create_dir_all(ws.join("src")).unwrap();
            for i in 0..20 {
                std::fs::write(
                    ws.join(format!("src/m{i}.rs")),
                    format!("pub fn item_{i}() {{}}\npub fn other_{i}() {{}}\n"),
                )
                .unwrap();
            }
            let cfg = AnalysisConfig {
                embeddings: false,
                graph: false,
                ..AnalysisConfig::default()
            };
            let t0 = std::time::Instant::now();
            let st = IndexService::ensure(ws, &cfg, None, None).unwrap();
            let ensure_ms = t0.elapsed().as_millis();
            let t1 = std::time::Instant::now();
            let hits =
                IndexService::search(ws, "item_3", SearchMode::Lexical, &cfg, None, 5).unwrap();
            let search_ms = t1.elapsed().as_millis();
            assert!(st.chunk_count >= 20, "{st:?}");
            assert!(!hits.is_empty());
            assert!(ensure_ms < 30_000, "ensure too slow: {ensure_ms}ms");
            assert!(search_ms < 5_000, "search too slow: {search_ms}ms");
        });
    }

    #[test]
    fn touch_updates_stale_file() {
        crate::with_temp_home(|| {
            let dir = tempfile::tempdir().unwrap();
            let ws = dir.path();
            std::fs::create_dir_all(ws.join("src")).unwrap();
            std::fs::write(ws.join("src/lib.rs"), "pub fn one() {}\n").unwrap();
            let cfg = AnalysisConfig {
                embeddings: false,
                graph: false,
                ..AnalysisConfig::default()
            };
            IndexService::ensure(ws, &cfg, None, None).unwrap();
            std::fs::write(
                ws.join("src/lib.rs"),
                "pub fn one() {}\npub fn two_added() {}\n",
            )
            .unwrap();
            IndexService::touch(ws, &["src/lib.rs".into()], &cfg).unwrap();
            let hits =
                IndexService::search(ws, "two_added", SearchMode::Lexical, &cfg, None, 5).unwrap();
            assert!(!hits.is_empty(), "{hits:?}");
        });
    }
}
