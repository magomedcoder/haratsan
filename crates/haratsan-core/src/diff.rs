use similar::{ChangeTag, TextDiff};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    pub path: String,
    pub old: String,
    pub new: String,
    pub unified: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    Meta,
    Hunk,
    Context,
    Add,
    Del,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
    pub old_idx: Option<usize>,
    pub new_idx: Option<usize>,
}

pub fn unified(path: &str, old: &str, new: &str) -> String {
    if old == new {
        return String::new();
    }
    let diff = TextDiff::from_lines(old, new);
    let mut out = format!("--- a/{path}\n+++ b/{path}\n");
    out.push_str(
        &diff
            .unified_diff()
            .context_radius(3)
            .header("", "")
            .to_string(),
    );
    out
}

pub fn short_unified(path: &str, old: &str, new: &str, max_lines: usize) -> String {
    let full = unified(path, old, new);
    if full.is_empty() {
        return full;
    }
    let mut lines: Vec<&str> = full.lines().collect();
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        let mut s = lines.join("\n");
        s.push_str("\n…");
        s
    } else {
        full
    }
}

pub fn file_diff(path: &str, old: &str, new: &str) -> FileDiff {
    FileDiff {
        path: path.to_string(),
        old: old.to_string(),
        new: new.to_string(),
        unified: unified(path, old, new),
    }
}

pub fn read_text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

pub fn parse_unified(text: &str) -> Vec<FileDiff> {
    let mut files = Vec::new();
    let mut path = String::new();
    let mut old = String::new();
    let mut new = String::new();
    let mut in_hunk = false;
    let flush = |files: &mut Vec<FileDiff>, path: &str, old: &str, new: &str| {
        if path.is_empty() {
            return;
        }
        files.push(file_diff(path, old, new));
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("+++ ") {
            flush(&mut files, &path, &old, &new);
            path = rest
                .trim()
                .trim_start_matches("b/")
                .trim_start_matches("./")
                .to_string();
            if path == "/dev/null" {
                path.clear();
            }
            old.clear();
            new.clear();
            in_hunk = false;
            continue;
        }
        if line.starts_with("--- ") || line.starts_with("diff ") || line.starts_with("index ") {
            continue;
        }
        if line.starts_with("@@") {
            in_hunk = true;
            continue;
        }
        if !in_hunk || path.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('+') {
            new.push_str(rest);
            new.push('\n');
        } else if let Some(rest) = line.strip_prefix('-') {
            old.push_str(rest);
            old.push('\n');
        } else if let Some(rest) = line.strip_prefix(' ') {
            old.push_str(rest);
            old.push('\n');
            new.push_str(rest);
            new.push('\n');
        } else if line == "\\ No newline at end of file" {
            if old.ends_with('\n') {
                old.pop();
            }
            if new.ends_with('\n') {
                new.pop();
            }
        }
    }
    flush(&mut files, &path, &old, &new);
    files.retain(|f| f.old != f.new || !f.unified.is_empty());
    files
}

pub fn annotate(old: &str, new: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old, new);
    let mut out = Vec::new();
    let mut old_i = 0usize;
    let mut new_i = 0usize;
    for change in diff.iter_all_changes() {
        let text = change.value().trim_end_matches('\n').to_string();
        match change.tag() {
            ChangeTag::Equal => {
                out.push(DiffLine {
                    kind: DiffLineKind::Context,
                    text: format!(" {text}"),
                    old_idx: Some(old_i),
                    new_idx: Some(new_i),
                });
                old_i += 1;
                new_i += 1;
            }
            ChangeTag::Delete => {
                out.push(DiffLine {
                    kind: DiffLineKind::Del,
                    text: format!("-{text}"),
                    old_idx: Some(old_i),
                    new_idx: None,
                });
                old_i += 1;
            }
            ChangeTag::Insert => {
                out.push(DiffLine {
                    kind: DiffLineKind::Add,
                    text: format!("+{text}"),
                    old_idx: None,
                    new_idx: Some(new_i),
                });
                new_i += 1;
            }
        }
    }
    out
}

pub fn split_pairs(old: &str, new: &str) -> Vec<(String, String)> {
    let lines = annotate(old, new);
    let mut rows = Vec::new();
    let mut pending_del: Vec<String> = Vec::new();
    for line in lines {
        match line.kind {
            DiffLineKind::Del => pending_del.push(line.text),
            DiffLineKind::Add => {
                let left = pending_del.pop().unwrap_or_default();
                rows.push((left, line.text));
            }
            DiffLineKind::Context => {
                for d in pending_del.drain(..) {
                    rows.push((d, String::new()));
                }
                rows.push((line.text.clone(), line.text));
            }
            _ => {}
        }
    }
    for d in pending_del {
        rows.push((d, String::new()));
    }
    rows
}

pub fn apply_line_selection(
    old: &str,
    new: &str,
    selected: &HashSet<usize>,
    reject_selected: bool,
) -> String {
    let lines = annotate(old, new);
    let old_lines: Vec<&str> = old.lines().collect();
    let mut out: Vec<String> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let selected_here = selected.contains(&i);
        let take_change = if reject_selected {
            !selected_here
        } else {
            selected_here || selected.is_empty()
        };
        match line.kind {
            DiffLineKind::Context => {
                if let Some(idx) = line.new_idx {
                    let src: Vec<&str> = new.lines().collect();
                    if let Some(v) = src.get(idx) {
                        out.push((*v).to_string());
                    }
                }
            }
            DiffLineKind::Del => {
                if !take_change
                    && let Some(idx) = line.old_idx
                    && let Some(v) = old_lines.get(idx)
                {
                    out.push((*v).to_string());
                }
            }
            DiffLineKind::Add => {
                if take_change && let Some(idx) = line.new_idx {
                    let src: Vec<&str> = new.lines().collect();
                    if let Some(v) = src.get(idx) {
                        out.push((*v).to_string());
                    }
                }
            }
            _ => {}
        }
    }
    let mut text = out.join("\n");
    if (new.ends_with('\n') || old.ends_with('\n')) && !text.is_empty() {
        text.push('\n');
    }
    text
}

pub fn write_selected(
    root: &Path,
    file: &FileDiff,
    selected: &HashSet<usize>,
    reject_selected: bool,
) -> std::io::Result<()> {
    let next = apply_line_selection(&file.old, &file.new, selected, reject_selected);
    let abs = root.join(&file.path);
    if next.is_empty() && file.old.is_empty() {
        if abs.is_file() {
            fs::remove_file(&abs)?;
        }
        return Ok(());
    }
    if let Some(parent) = abs.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(abs, next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_marks_changes() {
        let d = unified("a.rs", "one\n", "two\n");
        assert!(d.contains("-one"));
        assert!(d.contains("+two"));
    }

    #[test]
    fn reject_selected_add_line() {
        let old = "a\nb\n";
        let new = "a\nx\nb\n";
        let lines = annotate(old, new);
        let add = lines
            .iter()
            .position(|l| l.kind == DiffLineKind::Add)
            .unwrap();
        let mut sel = HashSet::new();
        sel.insert(add);
        let out = apply_line_selection(old, new, &sel, true);
        assert_eq!(out, "a\nb\n");
    }

    #[test]
    fn parse_roundtrip_paths() {
        let text = "--- a/foo.rs\n+++ b/foo.rs\n@@ -1 +1 @@\n-old\n+new\n";
        let files = parse_unified(text);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "foo.rs");
    }
}
