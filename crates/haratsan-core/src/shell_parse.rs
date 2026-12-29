#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedShell {
    pub argv: Vec<String>,
    pub unparseable: bool,
}

pub fn parse_shell(command: &str) -> ParsedShell {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return ParsedShell {
            argv: Vec::new(),
            unparseable: true,
        };
    }
    match split_argv(trimmed) {
        Some(argv) if !argv.is_empty() => ParsedShell {
            argv,
            unparseable: false,
        },
        _ => ParsedShell {
            argv: vec![trimmed.to_string()],
            unparseable: true,
        },
    }
}

fn split_argv(input: &str) -> Option<Vec<String>> {
    let mut argv = Vec::new();
    let mut cur = String::new();
    let mut chars = input.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(ch) = chars.next() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else if ch == '\\' && q == '"' {
                    let next = chars.next()?;
                    cur.push(next);
                } else {
                    cur.push(ch);
                }
            }
            None => match ch {
                '\'' | '"' => quote = Some(ch),
                '\\' => {
                    let next = chars.next()?;
                    cur.push(next);
                }
                c if c.is_whitespace() => {
                    if !cur.is_empty() {
                        argv.push(std::mem::take(&mut cur));
                    }
                }
                '|' | '&' | ';' | '<' | '>' | '(' | ')' | '`' | '$' => {
                    if !cur.is_empty() {
                        argv.push(std::mem::take(&mut cur));
                    }
                    let mut op = ch.to_string();
                    if matches!(ch, '|' | '&' | '>' | '<') && chars.peek() == Some(&ch) {
                        op.push(chars.next().unwrap());
                    }
                    argv.push(op);
                }
                _ => cur.push(ch),
            },
        }
    }
    if quote.is_some() {
        return None;
    }
    if input.ends_with('\\') {
        return None;
    }
    if !cur.is_empty() {
        argv.push(cur);
    }
    Some(argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_simple_argv() {
        let p = parse_shell("cargo test --offline");
        assert!(!p.unparseable);
        assert_eq!(p.argv, vec!["cargo", "test", "--offline"]);
    }

    #[test]
    fn unclosed_quote_is_unparseable() {
        let p = parse_shell("echo 'oops");
        assert!(p.unparseable);
    }
}
