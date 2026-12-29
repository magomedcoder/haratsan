pub fn resolve_nl(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_ascii_lowercase();

    static PHRASES: &[(&[&str], &str)] = &[
        (
            &[
                "покажи статус",
                "show status",
                "git status",
                "статус репозитория",
            ],
            "git status",
        ),
        (
            &["undo last", "отмени последнее", "откати последний ход"],
            "undo",
        ),
        (
            &["review changes", "ревью изменений", "проверь изменения"],
            "review",
        ),
        (
            &["show permissions", "покажи разрешения"],
            "permissions show",
        ),
        (&["compact context", "сожми контекст"], "compact"),
        (&["clear session", "очисти сессию"], "clear"),
        (&["list tools", "список инструментов"], "tools"),
        (&["plan mode", "режим плана"], "plan_mode"),
        (&["mcp status", "статус mcp"], "mcp"),
    ];

    for (phrases, cmd) in PHRASES {
        for p in *phrases {
            if lower == *p {
                return Some((*cmd).into());
            }
        }
    }

    match lower.as_str() {
        "сделай коммит" | "make commit" | "git commit" => None,
        "коммит" | "commit" => Some("git commit".into()),
        "пуш" | "push" => Some("git push".into()),
        "пулл" | "pull" => Some("git pull".into()),
        "лог" | "log" => Some("git log".into()),
        "помощь" | "help" => Some("help".into()),
        _ => {
            if lower.starts_with("найди ") || lower.starts_with("search ") {
                let q = s
                    .split_once(char::is_whitespace)
                    .map(|x| x.1)
                    .unwrap_or("")
                    .trim();
                if !q.is_empty() {
                    return Some(format!("search {q}"));
                }
            }
            if lower.starts_with("grep ") {
                return Some(s.to_string());
            }
            None
        }
    }
}
