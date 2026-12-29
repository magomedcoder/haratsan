use crate::cache;
use crate::types::WikiPage;
use anyhow::Result;
use haratsan_providers::Llm;
use std::path::Path;
use std::process::Command;

pub fn update_wiki_from_diff(project_root: &Path, llm: &dyn Llm) -> Result<String> {
    let index = cache::load_index(project_root)?;
    if index.pages.is_empty() {
        anyhow::bail!("wiki cache is empty");
    }
    let diff = git_diff(project_root);
    if diff.trim().is_empty() {
        return Ok("wiki update: working tree is clean".into());
    }
    let mut updated = 0usize;
    for meta in &index.pages {
        let body = cache::load_page_body(project_root, meta)?;
        if !page_mentions_diff(&body, &meta.title, &diff) {
            continue;
        }
        let prompt = format!(
            "Обнови wiki-страницу по diff кода. Сохрани язык страницы. Не выдумывай факты. Верни только тело страницы.\n\n# {}\n\n{}\n\n# diff\n{}",
            meta.title,
            body.chars().take(6_000).collect::<String>(),
            diff.chars().take(8_000).collect::<String>()
        );
        let next = llm.complete("Ты редактор документации. Пиши кратко и точно.", &prompt)?;
        let page = WikiPage {
            id: meta.id.clone(),
            title: meta.title.clone(),
            version: meta.version.clone(),
            url: meta.url.clone(),
            body: next,
            links: meta.links.clone(),
        };
        cache::write_page(project_root, &page)?;
        updated += 1;
    }
    Ok(format!("wiki update: rewritten {updated} page(s)"))
}

fn page_mentions_diff(body: &str, title: &str, diff: &str) -> bool {
    let hay = format!("{title}\n{body}").to_ascii_lowercase();
    for line in diff.lines() {
        let t = line.trim_start_matches(['+', '-', ' ']).trim();
        if t.len() < 5 {
            continue;
        }
        for word in t.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if word.len() >= 5 && hay.contains(&word.to_ascii_lowercase()) {
                return true;
            }
        }
    }
    false
}

fn git_diff(root: &Path) -> String {
    Command::new("git")
        .args(["diff", "HEAD"])
        .current_dir(root)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}
