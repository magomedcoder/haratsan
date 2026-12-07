//! AST Chunking - семантическое разбиение исходников.
//!
//! Одна нарезка на все слои индекса: lexical, embeddings, retrieval.
//! Границы - AST (tree-sitter): функция / метод / класс / модуль / блок.
//! Overlap только на границах (doc/attr + N строк), без склейки целых тел.
//! Fallback: lexical windows с `kind = "fallback"`.

mod store;

pub use store::{ChunkStore, ChunkStoreMeta};

use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use streaming_iterator::StreamingIterator;
use tree_sitter::{Node, Parser, Query, QueryCursor};

use crate::graph::extract::SupportedLanguage;
use crate::workspace_scan::{self, SourceFile};

/// Строк контекста до/после AST-границы (не тела соседних defs)
pub const BOUNDARY_CONTEXT_LINES: usize = 2;

/// Размер lexical fallback-окна (строки)
pub const FALLBACK_WINDOW_LINES: usize = 80;

/// Overlap между соседними fallback-окнами (строки)
pub const FALLBACK_OVERLAP_LINES: usize = 8;

/// Мягкий лимит символов в text (индексный сниппет); range остаётся полным
pub const MAX_CHUNK_TEXT_CHARS: usize = 8_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunk {
    pub chunk_id: String,
    pub file: String,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualname: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_chunk_id: Option<String>,
    pub text_hash: String,
    pub text: String,
    pub text_start_line: usize,
    pub text_end_line: usize,
}

#[derive(Debug, Clone)]
pub struct ChunkOptions {
    pub boundary_context_lines: usize,
    pub fallback_window_lines: usize,
    pub fallback_overlap_lines: usize,
    pub max_text_chars: usize,
}

impl Default for ChunkOptions {
    fn default() -> Self {
        Self {
            boundary_context_lines: BOUNDARY_CONTEXT_LINES,
            fallback_window_lines: FALLBACK_WINDOW_LINES,
            fallback_overlap_lines: FALLBACK_OVERLAP_LINES,
            max_text_chars: MAX_CHUNK_TEXT_CHARS,
        }
    }
}

pub struct AstChunker {
    rust: Query,
    python: Query,
    javascript: Query,
    typescript: Query,
    tsx: Query,
    go: Query,
    cpp: Query,
    dart: Query,
    kotlin: Query,
    php: Query,
}

impl AstChunker {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            rust: compile_defs(SupportedLanguage::Rust)?,
            python: compile_defs(SupportedLanguage::Python)?,
            javascript: compile_defs(SupportedLanguage::JavaScript)?,
            typescript: compile_defs(SupportedLanguage::TypeScript)?,
            tsx: compile_defs(SupportedLanguage::Tsx)?,
            go: compile_defs(SupportedLanguage::Go)?,
            cpp: compile_defs(SupportedLanguage::Cpp)?,
            dart: compile_defs(SupportedLanguage::Dart)?,
            kotlin: compile_defs(SupportedLanguage::Kotlin)?,
            php: compile_defs(SupportedLanguage::Php)?,
        })
    }

    fn query(&self, lang: SupportedLanguage) -> &Query {
        match lang {
            SupportedLanguage::Rust => &self.rust,
            SupportedLanguage::Python => &self.python,
            SupportedLanguage::JavaScript => &self.javascript,
            SupportedLanguage::TypeScript => &self.typescript,
            SupportedLanguage::Tsx => &self.tsx,
            SupportedLanguage::Go => &self.go,
            SupportedLanguage::Cpp => &self.cpp,
            SupportedLanguage::Dart => &self.dart,
            SupportedLanguage::Kotlin => &self.kotlin,
            SupportedLanguage::Php => &self.php,
        }
    }

    pub fn chunk_file(
        &self,
        path: &Path,
        rel_path: &str,
        content: &str,
        opts: &ChunkOptions,
    ) -> Vec<AstChunk> {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let Some(lang) = SupportedLanguage::from_extension(ext) else {
            return fallback_windows(rel_path, content, opts);
        };

        match self.chunk_ast(lang, rel_path, content, opts) {
            Ok(chunks) if !chunks.is_empty() => chunks,
            _ => fallback_windows(rel_path, content, opts),
        }
    }

    fn chunk_ast(
        &self,
        lang: SupportedLanguage,
        rel_path: &str,
        content: &str,
        opts: &ChunkOptions,
    ) -> anyhow::Result<Vec<AstChunk>> {
        let mut parser = Parser::new();
        parser
            .set_language(&lang.ts_language())
            .map_err(|e| anyhow::anyhow!("set_language: {e}"))?;
        let tree = parser
            .parse(content, None)
            .ok_or_else(|| anyhow::anyhow!("parse failed"))?;
        let root = tree.root_node();
        let bytes = content.as_bytes();
        let query = self.query(lang);

        let mut raw: Vec<RawDef> = Vec::new();
        {
            let mut cursor = QueryCursor::new();
            let mut matches = cursor.matches(query, root, bytes);
            while let Some(m) = matches.next() {
                let mut name: Option<String> = None;
                let mut def_node: Option<Node> = None;
                let mut kind = String::from("block");
                for cap in m.captures() {
                    let cname = query.capture_names()[cap.index as usize];
                    if cname == "name" {
                        name = Some(node_text(cap.node, bytes));
                    } else {
                        let replace = def_node.is_none_or(|prev| {
                            let prev_span = prev.end_byte().saturating_sub(prev.start_byte());
                            let span = cap.node.end_byte().saturating_sub(cap.node.start_byte());
                            span >= prev_span
                        });
                        if replace {
                            def_node = Some(cap.node);
                            kind = normalize_kind(cname);
                        }
                    }
                }
                let Some(node) = def_node else {
                    continue;
                };
                raw.push(RawDef {
                    name,
                    kind,
                    start_byte: node.start_byte(),
                    end_byte: node.end_byte(),
                    start_line: node.start_position().row + 1,
                    end_line: node.end_position().row + 1,
                });
            }
        }

        if raw.is_empty() {
            return Ok(Vec::new());
        }

        raw.sort_by(|a, b| {
            a.start_byte
                .cmp(&b.start_byte)
                .then(b.end_byte.cmp(&a.end_byte))
        });
        raw.dedup_by(|a, b| a.start_byte == b.start_byte && a.end_byte == b.end_byte);

        let line_starts = line_start_offsets(content);
        let file_stem = path_stem(rel_path);

        let mut chunks: Vec<AstChunk> = Vec::with_capacity(raw.len());
        for (i, def) in raw.iter().enumerate() {
            let symbol = def.name.clone();
            let qualname = symbol.as_ref().map(|s| format!("{file_stem}::{s}"));
            let chunk_id = match &qualname {
                Some(q) => format!("{q}@{}", def.start_line),
                None => format!(
                    "{file_stem}::{}@{}-{}",
                    def.kind, def.start_line, def.end_line
                ),
            };

            let mut parent_chunk_id = None;
            let mut best_span = usize::MAX;
            for (j, other) in raw.iter().enumerate() {
                if i == j {
                    continue;
                }
                if other.start_byte <= def.start_byte && other.end_byte >= def.end_byte {
                    let span = other.end_byte.saturating_sub(other.start_byte);
                    if span < best_span && span > def.end_byte.saturating_sub(def.start_byte) {
                        best_span = span;
                        let parent_symbol = other.name.as_ref();
                        parent_chunk_id = Some(match parent_symbol {
                            Some(s) => format!("{file_stem}::{s}@{}", other.start_line),
                            None => format!(
                                "{file_stem}::{}@{}-{}",
                                other.kind, other.start_line, other.end_line
                            ),
                        });
                    }
                }
            }

            let core = safe_slice(content, def.start_byte, def.end_byte);
            let text_hash = sha256_hex(core);

            let (text_start_byte, text_end_byte) =
                boundary_span(content, &line_starts, &raw, i, opts.boundary_context_lines);
            let mut text = safe_slice(content, text_start_byte, text_end_byte).to_string();
            truncate_on_char_boundary(&mut text, opts.max_text_chars);

            let text_start_line = byte_to_line(&line_starts, text_start_byte);
            let text_end_line = byte_to_line_end(&line_starts, text_end_byte, content.len());

            chunks.push(AstChunk {
                chunk_id,
                file: rel_path.to_string(),
                start_line: def.start_line,
                end_line: def.end_line,
                start_byte: def.start_byte,
                end_byte: def.end_byte,
                kind: def.kind.clone(),
                symbol,
                qualname,
                parent_chunk_id,
                text_hash,
                text,
                text_start_line,
                text_end_line,
            });
        }

        Ok(chunks)
    }
}

impl Default for AstChunker {
    fn default() -> Self {
        Self::new().expect("AstChunker::new")
    }
}

pub fn chunk_file(path: &Path, rel_path: &str, content: &str) -> Vec<AstChunk> {
    let opts = ChunkOptions::default();
    match AstChunker::new() {
        Ok(c) => c.chunk_file(path, rel_path, content, &opts),
        Err(_) => fallback_windows(rel_path, content, &opts),
    }
}

pub fn chunk_scan(scan: &[SourceFile], opts: &ChunkOptions) -> anyhow::Result<Vec<AstChunk>> {
    let chunker = AstChunker::new()?;
    let mut out = Vec::new();
    for file in scan {
        let Ok(content) = std::fs::read_to_string(&file.path) else {
            continue;
        };
        out.extend(chunker.chunk_file(&file.path, &file.rel, &content, opts));
    }
    Ok(out)
}

pub fn ensure_chunk_store(
    workspace: &Path,
    opts: &ChunkOptions,
) -> anyhow::Result<(ChunkStore, Vec<AstChunk>)> {
    let scan = workspace_scan::scan_workspace(workspace);
    let mut store = ChunkStore::load(workspace);
    let chunker = AstChunker::new()?;

    let current: std::collections::HashSet<&str> = scan.iter().map(|f| f.rel.as_str()).collect();
    store.retain_files(|rel| current.contains(rel.as_str()));

    let mut all = Vec::new();
    let mut new_hashes = std::collections::HashMap::new();

    for file in &scan {
        new_hashes.insert(file.rel.clone(), file.hash.clone());
        if store.file_hash(&file.rel) == Some(file.hash.as_str()) {
            all.extend(store.chunks_for_file(&file.rel).cloned());
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&file.path) else {
            continue;
        };
        let chunks = chunker.chunk_file(&file.path, &file.rel, &content, opts);
        store.replace_file(&file.rel, &file.hash, chunks.clone());
        all.extend(chunks);
    }

    store.set_file_hashes(new_hashes);
    store.save(workspace)?;
    Ok((store, all))
}

struct RawDef {
    name: Option<String>,
    kind: String,
    start_byte: usize,
    end_byte: usize,
    start_line: usize,
    end_line: usize,
}

fn compile_defs(lang: SupportedLanguage) -> anyhow::Result<Query> {
    Query::new(&lang.ts_language(), lang.defs_query_str())
        .map_err(|e| anyhow::anyhow!("defs query {:?}: {e}", lang))
}

fn normalize_kind(capture: &str) -> String {
    match capture {
        "fn" => "function".into(),
        "method" => "method".into(),
        "class" | "struct" | "enum" | "trait" | "union" | "interface" | "impl" => {
            if capture == "class" || capture == "interface" {
                "class".into()
            } else if capture == "impl" {
                "block".into()
            } else {
                "class".into()
            }
        }
        "module" | "mod" => "module".into(),
        "type" | "type_alias" | "macro" => "block".into(),
        other => other.to_string(),
    }
}

fn node_text(node: Node<'_>, src: &[u8]) -> String {
    std::str::from_utf8(&src[node.start_byte()..node.end_byte()])
        .unwrap_or("")
        .to_string()
}

fn safe_slice(content: &str, start: usize, end: usize) -> &str {
    let len = content.len();
    let start = start.min(len);
    let end = end.min(len).max(start);
    let mut s = start;
    let mut e = end;
    while s < len && !content.is_char_boundary(s) {
        s += 1;
    }
    while e > s && !content.is_char_boundary(e) {
        e -= 1;
    }
    &content[s..e]
}

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn path_stem(rel: &str) -> String {
    Path::new(rel)
        .with_extension("")
        .to_string_lossy()
        .replace(['\\', '/'], "_")
}

fn line_start_offsets(content: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (i, b) in content.bytes().enumerate() {
        if b == b'\n' && i + 1 < content.len() {
            starts.push(i + 1);
        }
    }
    starts
}

fn byte_to_line(line_starts: &[usize], byte: usize) -> usize {
    match line_starts.binary_search(&byte) {
        Ok(i) => i + 1,
        Err(i) => i.max(1),
    }
}

fn byte_to_line_end(line_starts: &[usize], byte: usize, content_len: usize) -> usize {
    if byte >= content_len && !line_starts.is_empty() {
        return line_starts.len();
    }
    if byte == 0 {
        return 1;
    }
    match line_starts.binary_search(&byte) {
        Ok(i) => i + 1,
        Err(i) => i.max(1),
    }
}

fn line_byte_range(line_starts: &[usize], content_len: usize, line: usize) -> (usize, usize) {
    if line_starts.is_empty() {
        return (0, content_len);
    }
    let idx = line.saturating_sub(1).min(line_starts.len() - 1);
    let start = line_starts[idx];
    let end = if idx + 1 < line_starts.len() {
        line_starts[idx + 1]
    } else {
        content_len
    };
    (start, end)
}

fn boundary_span(
    content: &str,
    line_starts: &[usize],
    defs: &[RawDef],
    idx: usize,
    context_lines: usize,
) -> (usize, usize) {
    let def = &defs[idx];
    let content_len = content.len();
    let bytes = content.as_bytes();
    let trivia_start = expand_leading_trivia(bytes, def.start_byte);
    let trivia_line = byte_to_line(line_starts, trivia_start);
    let ctx_line = trivia_line.saturating_sub(context_lines).max(1);
    let (mut start, _) = line_byte_range(line_starts, content_len, ctx_line);

    if idx > 0 {
        let prev = &defs[idx - 1];
        let nested_in_prev = prev.start_byte <= def.start_byte && prev.end_byte >= def.end_byte;
        if !nested_in_prev && start < prev.end_byte {
            start = prev.end_byte;
            if start < content_len && bytes[start] == b'\n' {
                start += 1;
            }
        }
    }
    start = start.min(def.start_byte);

    let trail_line = def
        .end_line
        .saturating_add(context_lines)
        .min(line_starts.len().max(1));
    let (_, mut end) = line_byte_range(line_starts, content_len, trail_line);
    end = end.max(def.end_byte);

    if let Some(next) = defs
        .iter()
        .skip(idx + 1)
        .find(|n| n.start_byte >= def.end_byte)
    {
        let next_trivia = expand_leading_trivia(bytes, next.start_byte);
        let limit = next_trivia.min(next.start_byte);
        if end > limit {
            end = limit;
        }
    }

    end = end.max(def.end_byte).min(content_len);
    (start.min(content_len), end)
}

fn expand_leading_trivia(bytes: &[u8], node_start: usize) -> usize {
    let mut start = node_start;
    loop {
        let mut i = start;
        while i > 0 && (bytes[i - 1] == b' ' || bytes[i - 1] == b'\t' || bytes[i - 1] == b'\r') {
            i -= 1;
        }
        if i == 0 || bytes[i - 1] != b'\n' {
            break;
        }
        let line_end = i - 1;
        let mut line_start = line_end;
        while line_start > 0 && bytes[line_start - 1] != b'\n' {
            line_start -= 1;
        }
        let line = std::str::from_utf8(&bytes[line_start..line_end]).unwrap_or("");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            start = line_start;
            continue;
        }
        if is_doc_or_attr_line(trimmed) {
            start = line_start;
            continue;
        }
        break;
    }
    start
}

fn is_doc_or_attr_line(trimmed: &str) -> bool {
    trimmed.starts_with("///")
        || trimmed.starts_with("//!")
        || trimmed.starts_with("//")
        || trimmed.starts_with("#[")
        || trimmed.starts_with("#![")
        || trimmed.starts_with("# ")
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
        || trimmed.starts_with("'''")
        || trimmed.starts_with("\"\"\"")
        || trimmed.starts_with('@')
}

fn truncate_on_char_boundary(text: &mut String, limit: usize) {
    if text.len() <= limit {
        return;
    }
    let mut cut = limit;
    while cut > 0 && !text.is_char_boundary(cut) {
        cut -= 1;
    }
    text.truncate(cut);
}

pub fn fallback_windows(rel_path: &str, content: &str, opts: &ChunkOptions) -> Vec<AstChunk> {
    let lines: Vec<&str> = content.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let window = opts.fallback_window_lines.max(1);
    let overlap = opts.fallback_overlap_lines.min(window.saturating_sub(1));
    let step = (window - overlap).max(1);
    let file_stem = path_stem(rel_path);
    let mut out = Vec::new();
    let mut start_idx = 0usize;
    let mut part = 0usize;
    while start_idx < lines.len() {
        let end_idx = (start_idx + window).min(lines.len());
        let start_line = start_idx + 1;
        let end_line = end_idx;
        let text_body = lines[start_idx..end_idx].join("\n");
        let text_hash = sha256_hex(&text_body);
        let mut text = text_body;
        truncate_on_char_boundary(&mut text, opts.max_text_chars);
        let chunk_id = format!("{file_stem}::fallback@{start_line}-{end_line}");
        let (start_byte, end_byte) = approx_bytes(content, start_line, end_line);
        out.push(AstChunk {
            chunk_id,
            file: rel_path.to_string(),
            start_line,
            end_line,
            start_byte,
            end_byte,
            kind: "fallback".into(),
            symbol: None,
            qualname: None,
            parent_chunk_id: None,
            text_hash,
            text,
            text_start_line: start_line,
            text_end_line: end_line,
        });
        part += 1;
        let _ = part;
        if end_idx >= lines.len() {
            break;
        }
        start_idx += step;
    }
    out
}

fn approx_bytes(content: &str, start_line: usize, end_line: usize) -> (usize, usize) {
    let starts = line_start_offsets(content);
    let (s, _) = line_byte_range(&starts, content.len(), start_line);
    let (_, e) = line_byte_range(&starts, content.len(), end_line);
    (s, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_functions_become_ast_chunks_with_parent_impl_or_mod() {
        let src = r#"
/// Docs for foo
#[inline]
pub fn foo() -> i32 {
    1
}

pub fn bar() {
    foo();
}
"#;
        let chunker = AstChunker::new().unwrap();
        let chunks = chunker.chunk_file(
            Path::new("lib.rs"),
            "src/lib.rs",
            src,
            &ChunkOptions::default(),
        );
        assert!(
            chunks.iter().any(|c| c.symbol.as_deref() == Some("foo")),
            "expected foo chunk: {chunks:?}"
        );
        let foo = chunks
            .iter()
            .find(|c| c.symbol.as_deref() == Some("foo"))
            .unwrap();
        assert_eq!(foo.kind, "function");
        assert!(
            foo.text.contains("Docs for foo"),
            "overlap docs: {}",
            foo.text
        );
        assert!(foo.text.contains("#[inline]"), "overlap attr: {}", foo.text);
        assert!(!foo.text_hash.is_empty());
        assert!(foo.chunk_id.contains("foo"));
        let bar = chunks
            .iter()
            .find(|c| c.symbol.as_deref() == Some("bar"))
            .unwrap();
        assert_ne!(foo.chunk_id, bar.chunk_id);
        assert!(foo.end_line < bar.start_line || foo.end_byte <= bar.start_byte);
    }

    #[test]
    fn nested_method_gets_parent_chunk() {
        let src = r#"
class Greeter {
  hello() {
    return 1;
  }
}
"#;
        let chunker = AstChunker::new().unwrap();
        let chunks = chunker.chunk_file(Path::new("a.ts"), "a.ts", src, &ChunkOptions::default());
        let hello = chunks
            .iter()
            .find(|c| c.symbol.as_deref() == Some("hello"))
            .expect("hello method");
        assert_eq!(hello.kind, "method");
        assert!(
            hello.parent_chunk_id.is_some(),
            "method should nest under class: {chunks:?}"
        );
    }

    #[test]
    fn unknown_extension_uses_fallback_kind() {
        let src = (0..100)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let chunks = chunk_file(Path::new("notes.txt"), "notes.txt", &src);
        assert!(!chunks.is_empty());
        assert!(chunks.iter().all(|c| c.kind == "fallback"));
        assert!(
            chunks.len() >= 2,
            "expected multiple windows, got {}",
            chunks.len()
        );
    }

    #[test]
    fn parse_fail_empty_defs_falls_back() {
        let src = "// just a comment\nconst x = 1;\n";
        let chunker = AstChunker::new().unwrap();
        let chunks = chunker.chunk_file(Path::new("x.js"), "x.js", src, &ChunkOptions::default());
        assert!(!chunks.is_empty());
        assert!(chunks.iter().all(|c| !c.text_hash.is_empty()));
    }

    #[test]
    fn text_hash_stable_for_same_core() {
        let a = sha256_hex("fn foo() {}");
        let b = sha256_hex("fn foo() {}");
        assert_eq!(a, b);
        assert_ne!(sha256_hex("fn foo() {}"), sha256_hex("fn bar() {}"));
    }

    #[test]
    fn fallback_windows_respect_overlap_step() {
        let opts = ChunkOptions {
            fallback_window_lines: 10,
            fallback_overlap_lines: 2,
            ..ChunkOptions::default()
        };
        let src = (1..=25)
            .map(|i| format!("L{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let chunks = fallback_windows("f.txt", &src, &opts);
        assert!(chunks.len() >= 3);
        assert_eq!(chunks[0].start_line, 1);
        assert_eq!(chunks[0].end_line, 10);
        assert_eq!(chunks[1].start_line, 9);
        assert_eq!(chunks[0].kind, "fallback");
    }
}
