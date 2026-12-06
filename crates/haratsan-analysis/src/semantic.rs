use super::{AnalysisHit, format_hits_json, truncate_hits};
use crate::embeddings::{EmbeddingClient, EmbeddingIndex};
use crate::graph::ensure_graph_store;
use anyhow::{Result, bail};
use haratsan_core::config::{AnalysisConfig, LlmConfig};
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::Symbol;
use std::path::Path;

pub fn build_embeddings(
    root: &Path,
    _symbols: &[Symbol],
    llm: &LlmConfig,
    analysis: &AnalysisConfig,
) -> Result<usize> {
    if !analysis.embeddings {
        bail!("{}", i18n::t(Msg::ErrEmbeddingsDisabled));
    }
    let model = embeddings_model(llm, analysis)?;
    let client = EmbeddingClient::from_llm(llm, &model)?;
    let index = EmbeddingIndex::build_or_update(root, &client, 0, None)?;
    Ok(index.len())
}

pub fn semantic_search(
    root: &Path,
    query: &str,
    llm: &LlmConfig,
    analysis: &AnalysisConfig,
    symbols: &[Symbol],
) -> Result<String> {
    if !analysis.embeddings {
        bail!("{}", i18n::t(Msg::ErrSemanticSearchNeedsEmbeddings));
    }

    let model = embeddings_model(llm, analysis)?;
    let client = EmbeddingClient::from_llm(llm, &model)?;

    let mut index = EmbeddingIndex::load(root);
    if index.is_empty() {
        let _ = build_embeddings(root, symbols, llm, analysis)?;
        index = EmbeddingIndex::load(root);
    }

    if index.is_empty() {
        return Ok(r#"{"hits":[],"count":0}"#.into());
    }

    let q_emb = client.embed_one(query)?;
    let graph_store = ensure_graph_store(root, analysis.graph).ok();
    let graph_ref = graph_store.as_ref();
    let top_k = analysis.semantic_top_k.max(1) as usize;
    let budget = analysis.max_map_tokens as usize * 4;
    let search_hits = index.search(&q_emb, graph_ref, top_k, budget);

    let hits: Vec<AnalysisHit> = search_hits
        .into_iter()
        .map(|h| {
            let mut why = "semantic".to_string();
            if let Some(via) = &h.expanded_from {
                why = format!("semantic+graph via {via}");
            }
            AnalysisHit {
                path: std::path::PathBuf::from(&h.file),
                start_line: h.start_line,
                end_line: h.end_line,
                symbol: Some(h.symbol),
                kind: Some("chunk".into()),
                signature: None,
                score: h.score as f64,
                why,
                snippet: h.snippet,
            }
        })
        .collect();

    let (shown, trunc) = truncate_hits(&hits, top_k);
    Ok(format_hits_json(&shown, trunc))
}

fn embeddings_model(llm: &LlmConfig, analysis: &AnalysisConfig) -> Result<String> {
    if !analysis.embeddings_model.is_empty() {
        return Ok(analysis.embeddings_model.clone());
    }
    if llm.model.is_empty() {
        bail!("{}", i18n::t(Msg::ErrEmbeddingsModelRequired));
    }
    Ok(llm.model.clone())
}
