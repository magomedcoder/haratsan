use crate::cache;
use anyhow::Result;
use std::collections::BTreeSet;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct DriftItem {
    pub page: String,
    pub token: String,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct DriftReport {
    pub items: Vec<DriftItem>,
}

impl DriftReport {
    pub fn render(&self) -> String {
        if self.items.is_empty() {
            return "wiki drift: none".into();
        }
        let mut out = format!("wiki drift: {} mismatch(es)\n", self.items.len());
        for item in &self.items {
            out.push_str(&format!(
                "- {} · {} · {}\n",
                item.page, item.token, item.detail
            ));
        }
        out
    }
}

pub fn detect_drift(project_root: &Path) -> Result<DriftReport> {
    let index = cache::load_index(project_root)?;
    if index.pages.is_empty() {
        anyhow::bail!("wiki cache is empty");
    }
    let corpus = collect_code_corpus(project_root);
    let corpus_l = corpus.to_ascii_lowercase();
    let mut items = Vec::new();
    for meta in &index.pages {
        let body = cache::load_page_body(project_root, meta).unwrap_or_default();
        for token in extract_tokens(&format!("{} {}", meta.title, body)) {
            if token.len() < 4 {
                continue;
            }
            if !corpus_l.contains(&token.to_ascii_lowercase()) {
                items.push(DriftItem {
                    page: meta.title.clone(),
                    token: token.clone(),
                    detail: "mentioned in wiki, missing from code".into(),
                });
            }
            if items.len() >= 40 {
                return Ok(DriftReport { items });
            }
        }
    }
    Ok(DriftReport { items })
}

fn extract_tokens(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut in_tick = false;
    let mut buf = String::new();
    for ch in text.chars() {
        if ch == '`' {
            if in_tick {
                let t = buf.trim().to_string();
                if looks_like_ident(&t) {
                    out.insert(t);
                }
                buf.clear();
            }
            in_tick = !in_tick;
            continue;
        }
        if in_tick {
            buf.push(ch);
        }
    }
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            for word in t.trim_start_matches('#').split_whitespace() {
                let w = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '_');
                if looks_like_ident(w) {
                    out.insert(w.to_string());
                }
            }
        }
    }
    out
}

fn looks_like_ident(s: &str) -> bool {
    let s = s.trim();
    if s.len() < 4 || s.contains(' ') {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '/' || c == '-')
        && s.chars().any(|c| c.is_ascii_alphabetic())
}

fn collect_code_corpus(root: &Path) -> String {
    let mut out = String::new();
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        let rel = path.strip_prefix(root).unwrap_or(path);
        let s = rel.to_string_lossy();
        if s.starts_with("target/")
            || s.starts_with("node_modules/")
            || s.starts_with(".git/")
            || s.contains("/.")
        {
            continue;
        }
        if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && matches!(
                ext,
                "rs" | "ts"
                    | "tsx"
                    | "js"
                    | "py"
                    | "go"
                    | "kt"
                    | "php"
                    | "cpp"
                    | "dart"
                    | "html"
                    | "md"
            )
            && let Ok(text) = std::fs::read_to_string(path)
        {
            out.push_str(&text);
            out.push('\n');
            if out.len() > 2_000_000 {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_backtick_idents() {
        let tokens = extract_tokens("call `parse_args` then `ok`");
        assert!(tokens.contains("parse_args"));
        assert!(!tokens.contains("ok"));
    }
}
