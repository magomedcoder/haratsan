use haratsan_core::i18n::{self, Msg};
use haratsan_core::stacktrace::parse_stacktrace;
use std::path::Path;

pub fn analyze_failure(log: &str, root: Option<&Path>) -> String {
    let frames = parse_stacktrace(log);
    let class = haratsan_core::failure::classify_error(log);
    let mut out = i18n::tr(Msg::DebugErrorClass, &[("class", class.as_str())]);
    if let Some(root) = root {
        if let Ok(profile) = haratsan_lang::discover::discover(root) {
            if let Ok(symbols) = haratsan_lang::index::index_symbols(&profile) {
                let hits = haratsan_analysis::changed::stacktrace_to_symbols(&symbols, log);
                if !hits.is_empty() {
                    out.push_str(i18n::t(Msg::DebugStackSymbols));
                    for h in hits.iter().take(12) {
                        let label = h
                            .symbol
                            .as_deref()
                            .unwrap_or_else(|| h.path.to_str().unwrap_or("?"));
                        out.push_str(&format!("- {label}\n"));
                    }
                }
            }
        }
    }
    if frames.is_empty() {
        out.push_str(i18n::t(Msg::DebugFramesNone));
        out.push_str(i18n::t(Msg::DebugAdviceBug));
    } else {
        out.push_str(i18n::t(Msg::DebugFramesHeader));
        for f in frames.iter().take(12) {
            out.push_str(&i18n::tr(
                Msg::DebugFrameLine,
                &[
                    ("file", &f.file),
                    ("line", &f.line.unwrap_or(0).to_string()),
                    ("symbol", f.symbol.as_deref().unwrap_or("?")),
                ],
            ));
        }
        out.push_str(i18n::t(Msg::DebugAdviceReproduce));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rust_panic() {
        let log = r#"
thread 'main' panicked at src/lib.rs:42:5:
called `Result::unwrap()` on an `Err` value
stack backtrace:
   0: demo::multiply
             at ./src/lib.rs:10:5
"#;
        let frames = parse_stacktrace(log);
        assert!(!frames.is_empty(), "{frames:?}");
        assert!(
            frames.iter().any(|f| f.file.contains("lib.rs")),
            "{frames:?}"
        );
    }

    #[test]
    fn analyze_mentions_class() {
        let a = analyze_failure("error[E0308]: mismatched types\n", None);
        assert!(a.contains("compile") || a.contains("класс"));
    }
}
