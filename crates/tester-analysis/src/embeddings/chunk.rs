use crate::graph::extract::GraphExtractor;

#[derive(Debug, Clone)]
pub struct Chunk {

    pub id: String,

    pub symbol: String,

    pub file: String,

    pub start_line: usize,

    pub end_line: usize,

    pub text: String,
}

fn parse_location(location: &str) -> Option<(usize, usize)> {
    let (start, end) = location.split_once('-')?;
    let start = start.trim_start_matches('L').parse().ok()?;
    let end = end.trim_start_matches('L').parse().ok()?;
    Some((start, end))
}

fn slice_lines(content: &str, start: usize, end: usize) -> String {
    content
        .lines()
        .skip(start.saturating_sub(1))
        .take(end.saturating_sub(start).saturating_add(1))
        .collect::<Vec<_>>()
        .join("\n")
}

const MAX_CHUNK_CHARS: usize = 1_600;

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

pub fn chunk_file(
    extractor: &GraphExtractor,
    path: &std::path::Path,
    rel_path: &str,
    content: &str,
) -> Vec<Chunk> {
    let Ok((nodes, _edges)) = extractor.extract_from_file(path, rel_path, content) else {
        return Vec::new();
    };

    nodes
        .into_iter()
        .filter_map(|node| {
            let (start, end) = parse_location(&node.source_location)?;
            let mut body = slice_lines(content, start, end);
            truncate_on_char_boundary(&mut body, MAX_CHUNK_CHARS);

            let text = format!("{} in {}\n{}", node.label, node.source_file, body);
            Some(Chunk {
                id: node.id,
                symbol: node.label,
                file: node.source_file,
                start_line: start,
                end_line: end,
                text,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_location_reads_line_range() {
        assert_eq!(parse_location("L3-L10"), Some((3, 10)));
        assert_eq!(parse_location("L1-L1"), Some((1, 1)));
        assert_eq!(parse_location("garbage"), None);
    }

    #[test]
    fn slice_lines_extracts_inclusive_range() {
        let src = "a\nb\nc\nd\ne";
        assert_eq!(slice_lines(src, 2, 4), "b\nc\nd");
        assert_eq!(slice_lines(src, 1, 1), "a");
    }

    #[test]
    fn truncate_on_char_boundary_never_splits_a_code_point() {

        let mut text = "a".repeat(1_599) + "é" + "tail";
        truncate_on_char_boundary(&mut text, 1_600);
        assert_eq!(text.len(), 1_599);
        assert!(text.is_char_boundary(text.len()));

        let mut short = "abc".to_string();
        truncate_on_char_boundary(&mut short, 1_600);
        assert_eq!(short, "abc");
    }
}
