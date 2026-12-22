use crate::theme::Theme;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

pub fn render(theme: &Theme, text: &str, base: Style) -> Vec<Line<'static>> {
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut table_buf: Vec<String> = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") {
            flush_table(theme, base, &mut table_buf, &mut out);
            in_fence = !in_fence;
            let lang = trimmed.trim_start_matches('`').trim();
            let label = if in_fence && !lang.is_empty() {
                format!("``` {lang}")
            } else {
                "```".to_string()
            };
            out.push(Line::from(Span::styled(label, theme.faint())));
            continue;
        }
        if in_fence {
            let style = if raw.starts_with('+') {
                theme.diff_added()
            } else if raw.starts_with('-') && !raw.starts_with("---") {
                theme.diff_removed()
            } else {
                Style::default().fg(theme.fg_muted).bg(theme.bg_raised)
            };
            out.push(Line::from(Span::styled(raw.to_string(), style)));
            continue;
        }
        if is_table_row(raw) {
            table_buf.push(raw.to_string());
            continue;
        }
        flush_table(theme, base, &mut table_buf, &mut out);
        out.push(render_block_line(theme, base, raw));
    }
    flush_table(theme, base, &mut table_buf, &mut out);
    if out.is_empty() {
        out.push(Line::from(Span::styled(String::new(), base)));
    }
    out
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
        let lines = render(&t, "see `x` and **y**\n```\n+ok\n-bad\n```", t.base());
        assert!(lines.len() >= 4);
        let text = flat(&lines);
        assert!(text.contains("x"), "{text}");
        assert!(text.contains("y"), "{text}");
        assert!(!text.contains("**y**"), "{text}");
    }

    #[test]
    fn tables() {
        let t = Theme::default();
        let lines = render(&t, "| a | b |\n|---|---|\n| 1 | 2 |", t.base());
        assert!(lines.len() >= 2);
        let text = flat(&lines);
        assert!(text.contains("a │ b"), "{text}");
        assert!(text.contains("1 │ 2"), "{text}");
    }

    #[test]
    fn headings_lists_and_links() {
        let t = Theme::default();
        let lines = render(
            &t,
            "# Title\n\n- item\n1. next\n\nSee [docs](https://example.test) and *note*",
            t.base(),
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
        let lines = render(&t, "keep foo_bar_baz as is", t.base());
        assert_eq!(flat(&lines), "keep foo_bar_baz as is");
    }
}
