#![allow(
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::obfuscated_if_else,
    clippy::ptr_arg,
    clippy::collapsible_if
)]

pub mod audit_index;
pub mod changed;
pub mod chunking;
pub mod context;
pub mod embeddings;
#[cfg(test)]
mod eval;
pub mod graph;
pub mod index_service;
pub mod lexical;
pub mod map;
pub mod merkle;
mod openai_endpoint;
pub mod retrieval;
pub mod search;
pub mod semantic;
pub mod summaries;
mod workspace_cache;
pub mod workspace_scan;

#[cfg(test)]
pub(crate) fn with_temp_home<T>(f: impl FnOnce() -> T) -> T {
    let home = tempfile::tempdir().unwrap();
    haratsan_core::config::with_haratsan_home(home.path(), f)
}

use haratsan_core::model::Symbol;
use serde::Serialize;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisHit {
    pub path: PathBuf,
    pub start_line: usize,
    pub end_line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    pub score: f64,
    pub why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

impl AnalysisHit {
    pub fn from_symbol(sym: &Symbol, score: f64, why: impl Into<String>) -> Self {
        Self {
            path: sym.file.clone(),
            start_line: sym.start_line,
            end_line: sym.end_line,
            symbol: Some(if sym.qualname.is_empty() {
                sym.name.clone()
            } else {
                sym.qualname.clone()
            }),
            kind: Some(sym.kind.clone()),
            signature: Some(sym.signature.clone()),
            score,
            why: why.into(),
            snippet: None,
        }
    }

    pub fn with_snippet(mut self, snip: impl Into<String>) -> Self {
        self.snippet = Some(snip.into());
        self
    }
}

pub fn truncate_hits(hits: &[AnalysisHit], max: usize) -> (Vec<AnalysisHit>, usize) {
    if hits.len() <= max {
        return (hits.to_vec(), 0);
    }
    (hits[..max].to_vec(), hits.len() - max)
}

pub fn format_hits_json(hits: &[AnalysisHit], truncated: usize) -> String {
    let mut v = serde_json::json!({
        "hits": hits,
        "count": hits.len(),
    });
    if truncated > 0 {
        v["truncated"] = serde_json::json!(truncated);
        v["note"] = serde_json::json!(format!("and {truncated} more"));
    }
    serde_json::to_string_pretty(&v).unwrap_or_else(|_| "[]".into())
}

const DUP_SCAN_MAX_BYTES: u64 = 2_000_000;

pub fn find_duplicate_files(root: &Path, max: usize) -> String {
    let mut by_hash: HashMap<u64, Vec<String>> = HashMap::new();
    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.len() == 0 || meta.len() > DUP_SCAN_MAX_BYTES {
            continue;
        }
        let bytes = match std::fs::read(entry.path()) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let h = {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            bytes.hash(&mut hasher);
            hasher.finish()
        };
        let path = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .display()
            .to_string();
        by_hash.entry(h).or_default().push(path);
    }
    let mut lines = Vec::new();
    for (_h, paths) in by_hash.into_iter().filter(|(_, p)| p.len() > 1) {
        lines.push(format!(
            "duplicates ({}):\n  {}",
            paths.len(),
            paths.join("\n  ")
        ));
        if lines.len() >= max {
            break;
        }
    }
    if lines.is_empty() {
        "(no duplicates)".into()
    } else {
        lines.join("\n\n")
    }
}

pub fn infill_prompt(prefix: &str, suffix: &str, path: &str) -> String {
    format!(
        "Complete the missing code between PREFIX and SUFFIX. Return only the middle.\nPATH: {path}\nPREFIX:\n{prefix}\nSUFFIX:\n{suffix}"
    )
}
