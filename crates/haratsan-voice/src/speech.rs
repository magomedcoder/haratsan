pub fn plain_speech(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || trimmed.is_empty() {
            continue;
        }
        let mut cleaned = trimmed
            .trim_start_matches('#')
            .trim_start_matches(['-', '*', '•'])
            .trim()
            .replace("**", "")
            .replace(['`', '*'], "");
        if cleaned.ends_with(':') {
            cleaned.pop();
        }
        if cleaned.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&cleaned);
        if !cleaned.ends_with(['.', '!', '?']) {
            out.push('.');
        }
    }
    let spoken = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if spoken.is_empty() {
        text.trim().to_string()
    } else {
        spoken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spoken_reply_is_plain() {
        let spoken = plain_speech("**Срок** такой:\n- завтра вечером\n`код`");
        assert!(!spoken.contains('*'));
        assert!(!spoken.contains('`'));
        assert!(!spoken.contains('\n'));
        assert!(spoken.contains("завтра"));
    }
}
