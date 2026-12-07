use std::path::Path;

pub fn ui_framework() -> &'static str {
    "playwright"
}

pub fn ui_base_url(root: &Path) -> Option<String> {
    for name in [
        "playwright.config.ts",
        "playwright.config.js",
        "playwright.config.mjs",
    ] {
        let path = root.join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(url) = extract_base_url(&text) {
                return Some(url);
            }
        }
    }
    None
}

pub fn ui_start_command(root: &Path) -> Option<String> {
    let pkg = root.join("package.json");
    let text = std::fs::read_to_string(pkg).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let scripts = value.get("scripts")?.as_object()?;
    let script = ["dev", "start:dev", "start"]
        .into_iter()
        .find(|name| scripts.contains_key(*name))?;
    let runner = package_runner(root);
    Some(format!("{runner} run {script}"))
}

fn package_runner(root: &Path) -> &'static str {
    if root.join("pnpm-lock.yaml").is_file() {
        "pnpm"
    } else if root.join("yarn.lock").is_file() {
        "yarn"
    } else if root.join("bun.lockb").is_file() || root.join("bun.lock").is_file() {
        "bun"
    } else {
        "npm"
    }
}

fn extract_base_url(config_source: &str) -> Option<String> {
    let key = config_source
        .find("baseURL")
        .or_else(|| config_source.find("baseUrl"))?;
    let after = &config_source[key..];
    let colon = after.find(':')?;
    let mut rest = after[colon + 1..].trim_start();
    if rest.starts_with(['\'', '"', '`']) {
        let quote = rest.chars().next()?;
        rest = &rest[quote.len_utf8()..];
        let end = rest.find(quote)?;
        let url = rest[..end].trim();
        if url.starts_with("http://") || url.starts_with("https://") {
            return Some(url.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn no_base_without_config() {
        let dir = tempdir().unwrap();
        assert!(ui_base_url(dir.path()).is_none());
    }

    #[test]
    fn reads_playwright_base_url() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("playwright.config.ts"),
            "export default { use: { baseURL: 'http://127.0.0.1:4173' } }\n",
        )
        .unwrap();
        assert_eq!(
            ui_base_url(dir.path()).as_deref(),
            Some("http://127.0.0.1:4173")
        );
    }

    #[test]
    fn start_from_package_json_dev() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("package.json"),
            r#"{"scripts":{"dev":"vite","test":"vitest"}}"#,
        )
        .unwrap();
        assert_eq!(ui_start_command(dir.path()).as_deref(), Some("npm run dev"));
    }
}
