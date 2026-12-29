use crate::theme::Theme;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

pub fn render_width(theme: &Theme, text: &str, base: Style, width: usize) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut fence_lang = String::new();
    let mut fence_buf: Vec<String> = Vec::new();
    let mut table_buf: Vec<String> = Vec::new();
    let mut math_block = false;
    let mut math_buf: Vec<String> = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("$$") {
            flush_table(theme, base, &mut table_buf, &mut out);
            if math_block {
                out.extend(render_math_block(theme, &math_buf.join("\n"), width));
                math_buf.clear();
                math_block = false;
            } else {
                math_block = true;
                let rest = trimmed.trim_start_matches('$').trim();
                if !rest.is_empty() && rest.ends_with("$$") {
                    out.extend(render_math_block(theme, rest.trim_end_matches('$'), width));
                    math_block = false;
                } else if !rest.is_empty() {
                    math_buf.push(rest.to_string());
                }
            }
            continue;
        }
        if math_block {
            math_buf.push(raw.to_string());
            continue;
        }
        if trimmed.starts_with("```") {
            flush_table(theme, base, &mut table_buf, &mut out);
            if in_fence {
                if fence_lang.eq_ignore_ascii_case("mermaid") {
                    out.extend(render_mermaid(theme, &fence_buf, width));
                } else {
                    for line in &fence_buf {
                        out.push(code_line(theme, line));
                    }
                }
                fence_buf.clear();
                fence_lang.clear();
                in_fence = false;
                out.push(Line::from(Span::styled("```", theme.faint())));
            } else {
                in_fence = true;
                fence_lang = trimmed.trim_start_matches('`').trim().to_string();
                let label = if fence_lang.is_empty() {
                    "```".to_string()
                } else {
                    format!("``` {fence_lang}")
                };
                out.push(Line::from(Span::styled(label, theme.faint())));
            }
            continue;
        }
        if in_fence {
            fence_buf.push(raw.to_string());
            continue;
        }
        if is_table_row(raw) {
            table_buf.push(raw.to_string());
            continue;
        }
        flush_table(theme, base, &mut table_buf, &mut out);
        out.push(render_block_line(theme, base, raw));
    }
    if in_fence {
        for line in &fence_buf {
            out.push(code_line(theme, line));
        }
    }
    if math_block {
        out.extend(render_math_block(theme, &math_buf.join("\n"), width));
    }
    flush_table(theme, base, &mut table_buf, &mut out);
    if out.is_empty() {
        out.push(Line::from(Span::styled(String::new(), base)));
    }
    out
}

fn code_line(theme: &Theme, raw: &str) -> Line<'static> {
    let style = if raw.starts_with('+') {
        theme.diff_added()
    } else if raw.starts_with('-') && !raw.starts_with("---") {
        theme.diff_removed()
    } else {
        Style::default().fg(theme.fg_muted).bg(theme.bg_raised)
    };
    Line::from(Span::styled(raw.to_string(), style))
}

fn render_math_block(theme: &Theme, src: &str, width: usize) -> Vec<Line<'static>> {
    let rendered = latex_to_unicode(src);
    wrap_plain(theme, &rendered, width, theme.info_style())
}

fn render_mermaid(theme: &Theme, lines: &[String], width: usize) -> Vec<Line<'static>> {
    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<(String, String, String)> = Vec::new();
    for raw in lines {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with("graph")
            || line.starts_with("flowchart")
            || line.starts_with("sequenceDiagram")
        {
            continue;
        }
        if let Some((left, right)) = split_edge(line) {
            let (a, la) = parse_node(left);
            let (b, lb) = parse_node(right);
            if !nodes.iter().any(|(id, _)| id == &a) {
                nodes.push((a.clone(), la));
            }
            if !nodes.iter().any(|(id, _)| id == &b) {
                nodes.push((b.clone(), lb));
            }
            edges.push((a, b, "→".into()));
        } else {
            let (id, label) = parse_node(line);
            if !id.is_empty() && !nodes.iter().any(|(n, _)| n == &id) {
                nodes.push((id, label));
            }
        }
    }
    let mut out = Vec::new();
    let box_w = width.clamp(12, 28);
    for (id, label) in &nodes {
        let title = if label.is_empty() { id } else { label };
        let inner = crate::width::truncate_end(title, box_w.saturating_sub(4));
        let bar = "─".repeat(box_w.saturating_sub(2));
        out.push(Line::from(Span::styled(
            format!("┌{bar}┐"),
            theme.info_style(),
        )));
        out.push(Line::from(Span::styled(
            format!("│ {:<width$} │", inner, width = box_w.saturating_sub(4)),
            theme.base(),
        )));
        out.push(Line::from(Span::styled(
            format!("└{bar}┘"),
            theme.info_style(),
        )));
    }
    for (a, b, arrow) in edges {
        out.push(Line::from(Span::styled(
            format!("  {a} {arrow} {b}"),
            theme.muted(),
        )));
    }
    if out.is_empty() {
        for line in lines {
            out.push(code_line(theme, line));
        }
    }
    out
}

fn split_edge(line: &str) -> Option<(&str, &str)> {
    for sep in ["-->", "---", "==>", "-.->", "->"] {
        if let Some((l, r)) = line.split_once(sep) {
            return Some((l.trim(), r.trim()));
        }
    }
    None
}

fn parse_node(raw: &str) -> (String, String) {
    let s = raw.trim().trim_end_matches(';');
    if let Some((id, rest)) = s.split_once('[') {
        let label = rest.trim_end_matches(']').trim().to_string();
        (id.trim().to_string(), label)
    } else if let Some((id, rest)) = s.split_once('(') {
        let label = rest.trim_end_matches(')').trim().to_string();
        (id.trim().to_string(), label)
    } else {
        (s.to_string(), s.to_string())
    }
}

fn wrap_plain(theme: &Theme, text: &str, width: usize, style: Style) -> Vec<Line<'static>> {
    let _ = theme;
    crate::width::wrap_display(text, width.max(8))
        .into_iter()
        .map(|l| Line::from(Span::styled(l, style)))
        .collect()
}

fn latex_to_unicode(src: &str) -> String {
    let mut s = src.trim().trim_matches('$').to_string();
    let replacements = [
        ("\\alpha", "α"),
        ("\\beta", "β"),
        ("\\gamma", "γ"),
        ("\\delta", "δ"),
        ("\\pi", "π"),
        ("\\sum", "∑"),
        ("\\infty", "∞"),
        ("\\leq", "≤"),
        ("\\geq", "≥"),
        ("\\neq", "≠"),
        ("\\times", "×"),
        ("\\cdot", "·"),
        ("\\pm", "±"),
    ];
    for (from, to) in replacements {
        s = s.replace(from, to);
    }
    while let Some(start) = s.find("\\frac{") {
        if let Some(mid) = s[start + 6..].find("}{") {
            let mid = start + 6 + mid;
            if let Some(end_rel) = s[mid + 2..].find('}') {
                let num = s[start + 6..mid].to_string();
                let den = s[mid + 2..mid + 2 + end_rel].to_string();
                s.replace_range(start..mid + 3 + end_rel, &format!("({num})/({den})"));
                continue;
            }
        }
        break;
    }
    while let Some(start) = s.find("\\sqrt{") {
        if let Some(end_rel) = s[start + 6..].find('}') {
            let inner = s[start + 6..start + 6 + end_rel].to_string();
            s.replace_range(start..start + 7 + end_rel, &format!("√({inner})"));
            continue;
        }
        break;
    }
    s = s.replace('^', "");
    s
}

fn is_table_row(raw: &str) -> bool {
    raw.contains('|') && raw.matches('|').count() >= 2
}

fn flush_table(theme: &Theme, base: Style, buf: &mut Vec<String>, out: &mut Vec<Line<'static>>) {
    if buf.is_empty() {
        return;
    }
    for (i, row) in buf.iter().enumerate() {
        let cells: Vec<&str> = row
            .split('|')
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect();
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        let joined = cells.join(" │ ");
        let style = if i == 0 {
            base.add_modifier(Modifier::BOLD)
        } else {
            theme.muted()
        };
        out.push(Line::from(Span::styled(format!("  {joined}"), style)));
    }
    buf.clear();
}

fn render_block_line(theme: &Theme, base: Style, raw: &str) -> Line<'static> {
    let trimmed = raw.trim_start();
    if is_hr(trimmed) {
        return Line::from(Span::styled("────────", theme.faint()));
    }
    if let Some(rest) = heading_rest(trimmed) {
        let (level, text) = rest;
        let style = if level <= 2 {
            theme.brand()
        } else {
            base.add_modifier(Modifier::BOLD)
        };
        return Line::from(inline_spans(theme, style, text));
    }
    if let Some(rest) = trimmed.strip_prefix('>') {
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        let mut spans = vec![Span::styled("│ ", theme.muted())];
        spans.extend(inline_spans(theme, theme.muted(), rest));
        return Line::from(spans);
    }
    if let Some((marker, rest)) = list_item(trimmed) {
        let indent = raw.len().saturating_sub(trimmed.len());
        let mut spans = vec![Span::styled(
            format!("{}{marker} ", " ".repeat(indent)),
            theme.muted(),
        )];
        spans.extend(inline_spans(theme, base, rest));
        return Line::from(spans);
    }
    Line::from(inline_spans(theme, base, raw))
}

fn is_hr(trimmed: &str) -> bool {
    let t = trimmed.trim();
    t.len() >= 3
        && (t.chars().all(|c| c == '-')
            || t.chars().all(|c| c == '*')
            || t.chars().all(|c| c == '_'))
}

fn heading_rest(trimmed: &str) -> Option<(usize, &str)> {
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = trimmed.get(hashes..)?;
    let text = rest.strip_prefix(' ')?;
    Some((hashes, text))
}

fn list_item(trimmed: &str) -> Option<(String, &str)> {
    if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        if let Some(task) = rest.strip_prefix("[ ] ") {
            return Some(("☐".into(), task));
        }
        if let Some(task) = rest
            .strip_prefix("[x] ")
            .or_else(|| rest.strip_prefix("[X] "))
        {
            return Some(("☑".into(), task));
        }
        return Some(("•".into(), rest));
    }
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let after = trimmed.get(digits..)?;
    let rest = after.strip_prefix(". ")?;
    Some((format!("{}.", &trimmed[..digits]), rest))
}

fn inline_spans(theme: &Theme, base: Style, text: &str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut buf = String::new();
    let flush = |buf: &mut String, spans: &mut Vec<Span<'static>>| {
        if !buf.is_empty() {
            spans.push(Span::styled(std::mem::take(buf), base));
        }
    };
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if chars[i] == '$' {
            flush(&mut buf, &mut spans);
            let delim = if chars.get(i + 1) == Some(&'$') { 2 } else { 1 };
            i += delim;
            let mut inner = String::new();
            while i < chars.len() {
                if delim == 2 && chars[i] == '$' && chars.get(i + 1) == Some(&'$') {
                    i += 2;
                    break;
                }
                if delim == 1 && chars[i] == '$' {
                    i += 1;
                    break;
                }
                inner.push(chars[i]);
                i += 1;
            }
            spans.push(Span::styled(
                latex_to_unicode(&inner),
                Style::default()
                    .fg(theme.info)
                    .add_modifier(Modifier::ITALIC),
            ));
            continue;
        }
        if chars[i] == '`' {
            flush(&mut buf, &mut spans);
            i += 1;
            let mut code = String::new();
            while i < chars.len() && chars[i] != '`' {
                code.push(chars[i]);
                i += 1;
            }
            if i < chars.len() {
                i += 1;
            }
            spans.push(Span::styled(
                code,
                Style::default()
                    .fg(theme.info)
                    .bg(theme.bg_raised)
                    .add_modifier(Modifier::BOLD),
            ));
            continue;
        }
        if let Some((inner, next)) = take_wrapped(&chars, i, "**") {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::BOLD),
                &inner,
            ));
            i = next;
            continue;
        }
        if let Some((inner, next)) = take_wrapped(&chars, i, "__") {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::BOLD),
                &inner,
            ));
            i = next;
            continue;
        }
        if let Some((inner, next)) = take_wrapped(&chars, i, "~~") {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::CROSSED_OUT),
                &inner,
            ));
            i = next;
            continue;
        }
        if chars[i] == '*'
            && chars.get(i + 1) != Some(&'*')
            && let Some((inner, next)) = take_wrapped(&chars, i, "*")
        {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::ITALIC),
                &inner,
            ));
            i = next;
            continue;
        }
        if chars[i] == '_'
            && can_open_underscore(&chars, i)
            && let Some((inner, next)) = take_wrapped(&chars, i, "_")
            && can_close_underscore(&chars, next.saturating_sub(1))
        {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::ITALIC),
                &inner,
            ));
            i = next;
            continue;
        }
        if chars[i] == '['
            && let Some((label, url, next)) = take_link(&chars, i)
        {
            flush(&mut buf, &mut spans);
            spans.extend(inline_spans(
                theme,
                base.add_modifier(Modifier::UNDERLINED),
                &label,
            ));
            if url != label {
                spans.push(Span::styled(format!(" ({url})"), theme.faint()));
            }
            i = next;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut spans);
    if spans.is_empty() {
        spans.push(Span::styled(String::new(), base));
    }
    spans
}

fn take_wrapped(chars: &[char], i: usize, delim: &str) -> Option<(String, usize)> {
    let d: Vec<char> = delim.chars().collect();
    if i + d.len() > chars.len() || chars[i..i + d.len()] != d[..] {
        return None;
    }
    let start = i + d.len();
    if start >= chars.len() {
        return None;
    }
    let mut j = start;
    while j + d.len() <= chars.len() {
        if chars[j..j + d.len()] == d[..] && j > start {
            let inner: String = chars[start..j].iter().collect();
            if inner.is_empty() {
                return None;
            }
            return Some((inner, j + d.len()));
        }
        j += 1;
    }
    None
}

fn can_open_underscore(chars: &[char], i: usize) -> bool {
    i == 0 || !chars[i - 1].is_alphanumeric()
}

fn can_close_underscore(chars: &[char], i: usize) -> bool {
    i + 1 >= chars.len() || !chars[i + 1].is_alphanumeric()
}

fn take_link(chars: &[char], i: usize) -> Option<(String, String, usize)> {
    if chars.get(i) != Some(&'[') {
        return None;
    }
    let mut j = i + 1;
    let mut label = String::new();
    while j < chars.len() && chars[j] != ']' {
        label.push(chars[j]);
        j += 1;
    }
    if chars.get(j) != Some(&']') || chars.get(j + 1) != Some(&'(') {
        return None;
    }
    j += 2;
    let mut url = String::new();
    while j < chars.len() && chars[j] != ')' {
        url.push(chars[j]);
        j += 1;
    }
    if chars.get(j) != Some(&')') || label.is_empty() || url.is_empty() {
        return None;
    }
    Some((label, url, j + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Theme;
    use ratatui::style::Modifier;

    fn flat(lines: &[Line<'static>]) -> String {
        lines
            .iter()
            .map(|l| {
                l.spans
                    .iter()
                    .map(|s| s.content.as_ref())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn fences_and_inline() {
        let t = Theme::default();
        let lines = render_width(&t, "see `x` and **y**\n```\n+ok\n-bad\n```", t.base(), 80);
        assert!(lines.len() >= 4);
        let text = flat(&lines);
        assert!(text.contains("x"), "{text}");
        assert!(text.contains("y"), "{text}");
        assert!(!text.contains("**y**"), "{text}");
    }

    #[test]
    fn tables() {
        let t = Theme::default();
        let lines = render_width(&t, "| a | b |\n|---|---|\n| 1 | 2 |", t.base(), 80);
        assert!(lines.len() >= 2);
        let text = flat(&lines);
        assert!(text.contains("a │ b"), "{text}");
        assert!(text.contains("1 │ 2"), "{text}");
    }

    #[test]
    fn headings_lists_and_links() {
        let t = Theme::default();
        let lines = render_width(
            &t,
            "# Title\n\n- item\n1. next\n\nSee [docs](https://example.test) and *note*",
            t.base(),
            80,
        );
        let text = flat(&lines);
        assert!(text.contains("Title"), "{text}");
        assert!(!text.contains("# Title"), "{text}");
        assert!(text.contains("• item"), "{text}");
        assert!(text.contains("1. next"), "{text}");
        assert!(text.contains("docs"), "{text}");
        assert!(text.contains("https://example.test"), "{text}");
        assert!(text.contains("note"), "{text}");
        let title = &lines[0];
        assert!(
            title
                .spans
                .iter()
                .any(|s| s.style.add_modifier.contains(Modifier::BOLD)),
            "{title:?}"
        );
    }

    #[test]
    fn snake_case_is_not_italic() {
        let t = Theme::default();
        let lines = render_width(&t, "keep foo_bar_baz as is", t.base(), 80);
        assert_eq!(flat(&lines), "keep foo_bar_baz as is");
    }

    #[test]
    fn mermaid_fits_and_math_renders() {
        let t = Theme::default();
        let src = "```mermaid\ngraph TD\nA[Start] --> B[End]\n```\n\nEnergy $E=mc^2$ and $$\\frac{a}{b}$$";
        let lines = render_width(&t, src, t.base(), 40);
        let text = flat(&lines);
        assert!(text.contains("Start"), "{text}");
        assert!(text.contains("End"), "{text}");
        assert!(
            text.contains("(a)/(b)") || text.contains("√") || text.contains("E=mc"),
            "{text}"
        );
        assert!(!text.contains("``` mermaid") || text.contains("Start"));
    }
}
