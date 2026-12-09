use std::collections::HashSet;

const MAX_N: usize = 3;
const MIN_ANCHOR_LEN: usize = 2;
const MAX_GRAMS_PER_ANCHOR: usize = 12;

fn is_stop(tok: &str) -> bool {
    matches!(
        tok,
        "the"
            | "and"
            | "for"
            | "with"
            | "this"
            | "that"
            | "from"
            | "into"
            | "self"
            | "super"
            | "crate"
            | "pub"
            | "fn"
            | "let"
            | "mut"
            | "use"
            | "mod"
            | "impl"
            | "struct"
            | "enum"
            | "trait"
            | "const"
            | "static"
            | "return"
            | "if"
            | "else"
            | "match"
            | "while"
            | "loop"
            | "true"
            | "false"
            | "null"
            | "void"
            | "var"
            | "class"
            | "function"
            | "import"
            | "export"
            | "default"
            | "type"
            | "as"
            | "in"
            | "of"
            | "to"
            | "on"
            | "is"
            | "it"
            | "an"
            | "or"
            | "be"
            | "by"
    )
}

fn normalize_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn split_identifier(ident: &str) -> Vec<String> {
    let mut parts = Vec::new();
    for piece in ident.split(['_', '-', '/', '\\', '.']) {
        if piece.is_empty() {
            continue;
        }
        let mut cur = String::new();
        let chars: Vec<char> = piece.chars().collect();
        for (i, &ch) in chars.iter().enumerate() {
            if ch.is_uppercase()
                && i > 0
                && (chars[i - 1].is_lowercase()
                    || (i + 1 < chars.len() && chars[i + 1].is_lowercase()))
            {
                if !cur.is_empty() {
                    parts.push(cur.to_lowercase());
                    cur.clear();
                }
            }
            cur.push(ch);
        }
        if !cur.is_empty() {
            parts.push(cur.to_lowercase());
        }
    }
    parts.retain(|p| p.len() >= MIN_ANCHOR_LEN && !is_stop(p));
    parts
}

fn char_ngrams(s: &str, n: usize) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() < n {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 0..=chars.len() - n {
        out.push(chars[i..i + n].iter().collect());
    }
    out
}

fn grams_for_anchor(anchor: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let push = |g: String, out: &mut Vec<String>, seen: &mut HashSet<String>| {
        if g.len() < MIN_ANCHOR_LEN || is_stop(&g) {
            return;
        }
        if seen.insert(g.clone()) {
            out.push(g);
        }
    };

    push(anchor.to_string(), &mut out, &mut seen);
    for part in split_identifier(anchor) {
        push(part.clone(), &mut out, &mut seen);
        let chars: Vec<char> = part.chars().collect();
        for len in (MIN_ANCHOR_LEN..=chars.len().min(8)).step_by(1) {
            if len == chars.len() {
                continue;
            }

            push(chars[..len].iter().collect(), &mut out, &mut seen);
        }
        for n in 2..=MAX_N {
            for g in char_ngrams(&part, n).into_iter().take(4) {
                push(g, &mut out, &mut seen);
            }
        }
        if out.len() >= MAX_GRAMS_PER_ANCHOR {
            break;
        }
    }
    out.truncate(MAX_GRAMS_PER_ANCHOR);
    out
}

pub fn sparse_grams_for_text(text: &str, symbol: Option<&str>, file: &str) -> Vec<String> {
    let mut anchors = Vec::new();
    let mut seen_a = HashSet::new();

    let add_anchor = |raw: &str, anchors: &mut Vec<String>, seen_a: &mut HashSet<String>| {
        let t = normalize_token(raw);
        if t.len() >= MIN_ANCHOR_LEN && !is_stop(&t) && seen_a.insert(t.clone()) {
            anchors.push(t);
        }
    };

    if let Some(sym) = symbol {
        add_anchor(sym, &mut anchors, &mut seen_a);
        for part in sym.split("::") {
            add_anchor(part, &mut anchors, &mut seen_a);
        }
    }
    for seg in file.split(['/', '\\']) {
        add_anchor(
            seg.trim_end_matches(".rs").trim_end_matches(".ts"),
            &mut anchors,
            &mut seen_a,
        );
    }

    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            cur.push(ch);
        } else if !cur.is_empty() {
            add_anchor(&cur, &mut anchors, &mut seen_a);
            cur.clear();
        }
    }
    if !cur.is_empty() {
        add_anchor(&cur, &mut anchors, &mut seen_a);
    }

    anchors.truncate(64);

    let mut grams = Vec::new();
    let mut seen_g = HashSet::new();
    for a in &anchors {
        for g in grams_for_anchor(a) {
            if seen_g.insert(g.clone()) {
                grams.push(g);
            }
        }
    }
    grams
}

pub fn tokenize_query(query: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let mut seen = HashSet::new();
    for raw in query.split_whitespace() {
        let t = normalize_token(raw);
        if t.len() < MIN_ANCHOR_LEN || is_stop(&t) {
            continue;
        }
        for g in grams_for_anchor(&t) {
            if seen.insert(g.clone()) {
                toks.push(g);
            }
        }
    }
    if toks.is_empty() {
        let t = normalize_token(query);
        if t.len() >= MIN_ANCHOR_LEN {
            toks.push(t);
        }
    }
    toks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camel_and_snake_split() {
        let parts = split_identifier("authenticateUser");
        assert!(parts.contains(&"authenticate".into()));
        assert!(parts.contains(&"user".into()));
        let snake = split_identifier("authenticate_user");
        assert!(snake.contains(&"authenticate".into()));
    }

    #[test]
    fn sparse_includes_symbol_not_dense_file() {
        let grams = sparse_grams_for_text("fn foo_bar() {}", Some("foo_bar"), "src/auth.rs");
        assert!(grams.iter().any(|g| g.contains("foo")));
        assert!(grams.iter().any(|g| g == "auth" || g.contains("auth")));

        assert!(grams.len() < 200, "too dense: {}", grams.len());
    }
}
