use anyhow::{Context, Result, bail};
use haratsan_askpass::apply;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequest {
    pub number: u64,
    pub title: String,
}

pub fn parse_pull_request_list(stdout: &[u8], platform: &str) -> Result<Vec<PullRequest>> {
    let text = String::from_utf8_lossy(stdout);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let value: serde_json::Value =
        serde_json::from_str(trimmed).context("failed to parse forge pull request list as JSON")?;
    let number_key = if matches!(platform, "gitlab" | "glab") {
        "iid"
    } else {
        "number"
    };
    let requests = value
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| {
            let number = entry.get(number_key)?.as_u64()?;
            let title = entry
                .get("title")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string();
            Some(PullRequest { number, title })
        })
        .collect();
    Ok(requests)
}

pub fn list_prs(root: &Path, platform: &str) -> Result<Vec<PullRequest>> {
    let bin = bin_for(platform);
    let request = if matches!(platform, "gitlab" | "glab") {
        "mr"
    } else {
        "pr"
    };
    let args: Vec<&str> = if bin == "glab" {
        vec![request, "list", "--per-page", "100", "--output", "json"]
    } else {
        vec![
            request,
            "list",
            "--state",
            "open",
            "--limit",
            "100",
            "--json",
            "number,title",
        ]
    };
    let mut cmd = Command::new(bin);
    cmd.args(&args).current_dir(root);
    apply(&mut cmd);
    let output = match cmd.output() {
        Ok(output) => output,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err).context(format!("failed to run {bin}")),
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        bail!(
            "{bin} {request} list failed{}",
            if stderr.is_empty() {
                String::new()
            } else {
                format!(": {stderr}")
            }
        );
    }
    parse_pull_request_list(&output.stdout, platform)
}

fn bin_for(platform: &str) -> &str {
    match platform {
        "gitlab" | "glab" => "glab",
        _ => "gh",
    }
}

pub fn detect_platform(root: &Path) -> String {
    let mut cmd = Command::new("git");
    cmd.args(["remote", "get-url", "origin"]).current_dir(root);
    apply(&mut cmd);
    let url = cmd
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase())
        .unwrap_or_default();
    if url.contains("gitlab") {
        "gitlab".into()
    } else {
        "github".into()
    }
}

fn run_command(mut cmd: Command, bin: &str) -> Result<String> {
    apply(&mut cmd);
    let out = cmd.output()?;
    if !out.status.success() {
        bail!("{bin} failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn create_pull_request(
    root: &Path,
    platform: &str,
    title: &str,
    body: &str,
    base: Option<&str>,
    draft: bool,
) -> Result<String> {
    let bin = bin_for(platform);
    if bin == "glab" {
        let mut cmd = Command::new("glab");
        cmd.args(["mr", "create", "--title", title, "--description", body])
            .current_dir(root);
        if let Some(b) = base {
            cmd.args(["--target-branch", b]);
        }
        if draft {
            cmd.arg("--draft");
        }
        run_command(cmd, bin)
    } else {
        let mut cmd = Command::new("gh");
        cmd.args(["pr", "create", "--title", title, "--body", body])
            .current_dir(root);
        if let Some(b) = base {
            cmd.args(["--base", b]);
        }
        if draft {
            cmd.arg("--draft");
        }
        run_command(cmd, bin)
    }
}

pub fn create_issue(root: &Path, platform: &str, title: &str, body: &str) -> Result<String> {
    let bin = bin_for(platform);
    if bin == "glab" {
        let mut cmd = Command::new("glab");
        cmd.args(["issue", "create", "--title", title, "--description", body])
            .current_dir(root);
        run_command(cmd, bin)
    } else {
        let mut cmd = Command::new("gh");
        cmd.args(["issue", "create", "--title", title, "--body", body])
            .current_dir(root);
        run_command(cmd, bin)
    }
}

pub fn comment_issue(
    root: &Path,
    platform: &str,
    number: u64,
    body: &str,
    kind: &str,
) -> Result<String> {
    let bin = bin_for(platform);
    let num = number.to_string();
    if bin == "glab" {
        let sub = if kind == "issue" { "issue" } else { "mr" };
        let mut cmd = Command::new("glab");
        cmd.args([sub, "note", &num, "-m", body]).current_dir(root);
        run_command(cmd, bin)
    } else {
        let sub = if kind == "issue" { "issue" } else { "pr" };
        let mut cmd = Command::new("gh");
        cmd.args([sub, "comment", &num, "--body", body])
            .current_dir(root);
        run_command(cmd, bin)
    }
}

pub fn close_issue(root: &Path, platform: &str, number: u64, kind: &str) -> Result<String> {
    let bin = bin_for(platform);
    let num = number.to_string();
    if bin == "glab" {
        let sub = if kind == "issue" { "issue" } else { "mr" };
        let mut cmd = Command::new("glab");
        cmd.args([sub, "close", &num]).current_dir(root);
        run_command(cmd, bin)
    } else {
        let sub = if kind == "issue" { "issue" } else { "pr" };
        let mut cmd = Command::new("gh");
        cmd.args([sub, "close", &num]).current_dir(root);
        run_command(cmd, bin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gh_pr_json() {
        let json = r#"[{"number":12,"title":"Fix bug"}]"#;
        let prs = parse_pull_request_list(json.as_bytes(), "github").unwrap();
        assert_eq!(
            prs,
            vec![PullRequest {
                number: 12,
                title: "Fix bug".into()
            }]
        );
    }

    #[test]
    fn parse_glab_mr_json() {
        let json = r#"[{"iid":3,"title":"Draft"}]"#;
        let prs = parse_pull_request_list(json.as_bytes(), "gitlab").unwrap();
        assert_eq!(
            prs,
            vec![PullRequest {
                number: 3,
                title: "Draft".into()
            }]
        );
    }

    #[test]
    fn parse_empty_list() {
        assert!(parse_pull_request_list(b"", "github").unwrap().is_empty());
    }
}
