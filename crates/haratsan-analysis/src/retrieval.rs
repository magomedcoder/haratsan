use std::path::Path;

use anyhow::Result;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::Symbol;

use crate::chunking::ChunkStore;
use crate::context;
use crate::graph::{self, CodeGraph};
use crate::lexical::{self, LexicalHit};
use crate::map::{self, ProjectMap};
use crate::search::{self, SymbolQuery};

const DEFAULT_BUDGET_CHARS: usize = 12_000;

#[derive(Debug, Clone)]
pub struct EditContextRequest {
    pub symbol: Option<String>,
    pub file: Option<String>,
    pub query: Option<String>,
    pub budget_chars: usize,
    pub graph_depth: usize,
}

impl Default for EditContextRequest {
    fn default() -> Self {
        Self {
            symbol: None,
            file: None,
            query: None,
            budget_chars: DEFAULT_BUDGET_CHARS,
            graph_depth: 2,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EditContextPacket {
    pub text: String,
    pub truncated: bool,
    pub target_files: Vec<String>,
    pub target_symbols: Vec<String>,
}

pub fn prepare_edit_context(
    root: &Path,
    symbols: &[Symbol],
    graph: Option<&CodeGraph>,
    map: Option<&ProjectMap>,
    req: &EditContextRequest,
) -> Result<EditContextPacket> {
    let budget = req.budget_chars.max(2_000);
    let mut parts: Vec<String> = Vec::new();
    let mut files = Vec::new();
    let mut syms = Vec::new();

    let needle = req
        .symbol
        .clone()
        .or_else(|| req.query.clone())
        .unwrap_or_default();

    let mut hits = Vec::new();
    if !needle.is_empty() {
        let lexical_hits = lexical::lexical_search(root, &needle, 8);
        for h in &lexical_hits {
            hits.push(format!(
                "lexical {} {} L{}-{} ({})",
                h.symbol.as_deref().unwrap_or("-"),
                h.file,
                h.start_line,
                h.end_line,
                h.why
            ));
            files.push(h.file.clone());
            if let Some(s) = &h.symbol {
                syms.push(s.clone());
            }
        }
        let q = SymbolQuery {
            name: needle.clone(),
            kind: None,
            file: req.file.clone(),
            module: None,
            visibility: None,
            include_tests: true,
            max: 8,
        };
        let sym_hits = search::find_symbol(symbols, &q);
        for h in sym_hits.iter().take(5) {
            let path = h.path.display().to_string();
            files.push(path.clone());
            if let Some(s) = &h.symbol {
                syms.push(s.clone());
            }
            hits.push(format!(
                "symbol {} {} L{}-{}",
                h.symbol.as_deref().unwrap_or("-"),
                path,
                h.start_line,
                h.end_line
            ));
        }
    }
    if let Some(f) = &req.file {
        files.push(f.clone());
    }
    files.sort();
    files.dedup();
    syms.sort();
    syms.dedup();

    if !hits.is_empty() {
        parts.push(i18n::t(Msg::RetrievalTargets).into());
        parts.extend(hits);
    }

    parts.push(i18n::t(Msg::RetrievalOutlines).into());
    for f in files.iter().take(6) {
        let outline = search::outline_file(symbols, Path::new(f));
        let text = context::outline_as_text(&outline);
        parts.push(format!("## {f}\n{text}"));
    }

    if let Some(g) = graph {
        parts.push(i18n::t(Msg::RetrievalGraphNeighborhood).into());
        let depth = req.graph_depth.max(1);
        for s in syms.iter().take(6) {
            let name = s.rsplit("::").next().unwrap_or(s);
            let callers = graph::callers(g, name, depth);
            let callees = graph::callees(g, name, depth);
            let caller_names: Vec<_> = callers
                .iter()
                .filter_map(|h| h.symbol.clone())
                .take(8)
                .collect();
            let callee_names: Vec<_> = callees
                .iter()
                .filter_map(|h| h.symbol.clone())
                .take(8)
                .collect();
            if !caller_names.is_empty() || !callee_names.is_empty() {
                parts.push(format!(
                    "{name}: callers=[{}] callees=[{}]",
                    caller_names.join(", "),
                    callee_names.join(", ")
                ));
            }
        }
        parts.push(impact_preview(g, &syms));
    }

    if let Some(m) = map {
        let related: Vec<_> = m
            .test_roots
            .iter()
            .filter(|t| {
                files.iter().any(|f| {
                    f.starts_with(t.as_str())
                        || t.as_str().starts_with(
                            Path::new(f)
                                .parent()
                                .map(|p| p.to_string_lossy())
                                .unwrap_or_default()
                                .as_ref(),
                        )
                })
            })
            .take(6)
            .cloned()
            .collect();
        if !related.is_empty() {
            parts.push(i18n::t(Msg::RetrievalRelatedTests).into());
            for t in related {
                parts.push(format!("- {t}"));
            }
        }
    }

    let store = ChunkStore::load(root);
    if !needle.is_empty() {
        let lhits: Vec<LexicalHit> = lexical::lexical_search(root, &needle, 3);
        if !lhits.is_empty() {
            parts.push(i18n::t(Msg::RetrievalChunkSnippets).into());
            for h in lhits {
                if let Some(c) = store.all().iter().find(|c| c.chunk_id == h.chunk_id) {
                    let mut snip = c.text.clone();
                    if snip.len() > 800 {
                        snip.truncate(800);
                        snip.push('…');
                    }
                    parts.push(format!("## {} ({})\n{snip}", c.chunk_id, c.file));
                }
            }
        }
    }

    let mut text = parts.join("\n");
    let mut truncated = false;
    if text.len() > budget {
        let mut cut = budget;
        while cut > 0 && !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
        text.push_str(i18n::t(Msg::RetrievalTruncated));
        truncated = true;
    }

    Ok(EditContextPacket {
        text,
        truncated,
        target_files: files,
        target_symbols: syms,
    })
}

pub fn impact_preview(graph: &CodeGraph, symbols: &[String]) -> String {
    let mut lines = vec![i18n::t(Msg::RetrievalImpactPreview).to_string()];
    for s in symbols.iter().take(8) {
        let name = s.rsplit("::").next().unwrap_or(s);
        let callers = graph::callers(graph, name, 1);
        let names: Vec<_> = callers
            .iter()
            .filter_map(|h| h.symbol.clone())
            .take(10)
            .collect();
        if names.is_empty() {
            lines.push(i18n::tr(Msg::RetrievalNoCallers, &[("name", name)]));
        } else {
            let joined = names.join(", ");
            lines.push(i18n::tr(
                Msg::RetrievalEditImpacts,
                &[("name", name), ("names", &joined)],
            ));
        }
    }
    lines.join("\n")
}

pub fn load_map(root: &Path) -> Option<ProjectMap> {
    map::build_project_map(root, 3).ok()
}
