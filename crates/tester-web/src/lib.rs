use anyhow::{Result, bail};
use std::time::Duration;

const DEFAULT_SEARCH: &str = "https://html.duckduckgo.com/html/";
const USER_AGENT: &str = "tester-agent/0.1";

fn http_client() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()?)
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

pub fn fetch_url(url: &str, max_chars: usize) -> Result<String> {
    let client = http_client()?;
    let resp = client.get(url).send()?;
    if !resp.status().is_success() {
        bail!("HTTP {}", resp.status());
    }
    let text = resp.text()?;
    Ok(truncate_chars(&strip_tags(&text), max_chars))
}

pub fn browse(url: &str, max_chars: usize) -> Result<String> {
    browse_part(url, 1, max_chars)
}

pub fn browse_part(url: &str, part: usize, chunk_chars: usize) -> Result<String> {
    let client = http_client()?;
    let html = client.get(url).send()?.text()?;
    let title = extract_title(&html).unwrap_or_else(|| url.to_string());
    let links = extract_links(&html, url);
    let body = strip_tags(&html);
    let start = (part.saturating_sub(1)) * chunk_chars;
    let slice: String = body.chars().skip(start).take(chunk_chars).collect();
    let mut out = format!("# {title}\nURL: {url}\npart={part}\n\n{slice}\n");
    if !links.is_empty() {
        out.push_str("\n## Links\n");
        for (i, (href, text)) in links.iter().take(40).enumerate() {
            out.push_str(&format!("{}. [{}]({})\n", i + 1, text, href));
        }
    }
    Ok(out)
}

pub fn web_search(query: &str, search_url_opt: Option<&str>, max_chars: usize) -> Result<String> {
    let engine = search_url_opt.unwrap_or(DEFAULT_SEARCH);
    let client = http_client()?;
    let resp = client
        .post(engine)
        .form(&[("q", query)])
        .send()?
        .text()?;
    let results = parse_ddg_results(&resp);
    if results.is_empty() {
        return Ok(format!("(no results for {query})"));
    }
    let mut out = String::new();
    for (i, (title, url, snippet)) in results.iter().take(10).enumerate() {
        out.push_str(&format!(
            "{}. {title}\n   {url}\n   {snippet}\n",
            i + 1
        ));
    }
    Ok(truncate_chars(&out, max_chars))
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut in_script = false;
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !in_tag && lower[i..].starts_with("<script") {
            in_script = true;
        }
        if in_script && lower[i..].starts_with("</script") {
            in_script = false;
        }
        match bytes[i] {
            b'<' => in_tag = true,
            b'>' => in_tag = false,
            b if !in_tag && !in_script => out.push(b as char),
            _ => {}
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title>")? + 7;
    let end = lower[start..].find("</title>")? + start;
    Some(html[start..end].trim().to_string())
}

fn extract_links(html: &str, base: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(rel) = lower[search_from..].find("href=\"") {
        let start = search_from + rel + 6;
        let Some(end_rel) = html[start..].find('"') else {
            break;
        };
        let href = &html[start..start + end_rel];
        search_from = start + end_rel;
        if href.starts_with('#') || href.starts_with("javascript:") {
            continue;
        }
        let abs = if href.starts_with("http") {
            href.to_string()
        } else if href.starts_with("//") {
            format!("https:{href}")
        } else if href.starts_with('/') {
            if let Ok(u) = url::Url::parse(base) {
                format!(
                    "{}://{}{}",
                    u.scheme(),
                    u.host_str().unwrap_or(""),
                    href
                )
            } else {
                href.to_string()
            }
        } else {
            format!("{}/{href}", base.trim_end_matches('/'))
        };
        out.push((abs, href.chars().take(80).collect()));
        if out.len() >= 50 {
            break;
        }
    }
    out
}

fn parse_ddg_results(html: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for chunk in html.split("result__a") {
        if let Some(href_start) = chunk.find("href=\"") {
            let s = href_start + 6;
            if let Some(e) = chunk[s..].find('"') {
                let url = chunk[s..s + e].to_string();
                let title = strip_tags(
                    chunk
                        .find('>')
                        .map(|i| &chunk[i + 1..])
                        .unwrap_or("")
                        .split("</a>")
                        .next()
                        .unwrap_or(""),
                );
                if !url.is_empty() && !title.is_empty() {
                    out.push((title, url, String::new()));
                }
            }
        }
        if out.len() >= 10 {
            break;
        }
    }
    out
}
