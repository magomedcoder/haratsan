use crate::build_info;
use crate::cli::args::OutputFormat;
use anyhow::{Context, Result, bail};
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};

const RELEASES_LATEST: &str = "https://github.com/magomedcoder/haratsan/releases/latest";
const RELEASES_TAG: &str = "https://github.com/magomedcoder/haratsan/releases/tag/";

pub(crate) fn cmd_version(format: OutputFormat) -> Result<ExitCode> {
    let current = normalize_version(build_info::VERSION);
    let latest = match fetch_latest_tag() {
        Ok(tag) => normalize_version(&tag),
        Err(err) => {
            match format {
                OutputFormat::Json => {
                    println!(
                        "{}",
                        serde_json::json!({
                            "current": current,
                            "latest": serde_json::Value::Null,
                            "update_available": serde_json::Value::Null,
                            "error": format!("{err:#}"),
                        })
                    );
                }
                OutputFormat::Text => {
                    println!(
                        "{}",
                        i18n::tr(Msg::VersionCurrent, &[("version", &current)])
                    );
                    eprintln!(
                        "{}",
                        i18n::tr(Msg::VersionCheckFailed, &[("err", &format!("{err:#}"))])
                    );
                }
            }
            return Ok(ExitCode::ERROR);
        }
    };

    let update_available = is_newer(&latest, &current);
    match format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::json!({
                    "current": current,
                    "latest": latest,
                    "update_available": update_available,
                    "url": format!("{RELEASES_TAG}v{latest}"),
                })
            );
        }
        OutputFormat::Text => {
            println!(
                "{}",
                i18n::tr(Msg::VersionCurrent, &[("version", &current)])
            );
            println!("{}", i18n::tr(Msg::VersionLatest, &[("version", &latest)]));
            if update_available {
                println!(
                    "{}",
                    i18n::tr(
                        Msg::VersionUpdateAvailable,
                        &[("latest", &latest), ("current", &current)],
                    )
                );
                println!("{}", i18n::t(Msg::VersionInstallHint));
            } else {
                println!("{}", i18n::t(Msg::VersionUpToDate));
            }
        }
    }
    Ok(ExitCode::OK)
}

fn fetch_latest_tag() -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("haratsan/{}", build_info::VERSION))
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .context("http client")?;
    let resp = client
        .get(RELEASES_LATEST)
        .send()
        .context("request latest release")?
        .error_for_status()
        .context("latest release HTTP error")?;
    tag_from_url(resp.url().as_str())
}

fn tag_from_url(url: &str) -> Result<String> {
    let Some(rest) = url.split("/releases/tag/").nth(1) else {
        bail!("unexpected latest URL: {url}");
    };
    let tag = rest.split(['/', '?', '#']).next().unwrap_or("").trim();
    if tag.is_empty() {
        bail!("empty tag in URL: {url}");
    }
    Ok(tag.to_string())
}

fn normalize_version(raw: &str) -> String {
    raw.trim().trim_start_matches('v').to_string()
}

fn is_newer(latest: &str, current: &str) -> bool {
    cmp_semver(latest, current) == std::cmp::Ordering::Greater
}

fn cmp_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = semver_parts(a);
    let pb = semver_parts(b);
    let n = pa.len().max(pb.len());
    for i in 0..n {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => {}
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

fn semver_parts(v: &str) -> Vec<u64> {
    v.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tag_url() {
        assert_eq!(
            tag_from_url("https://github.com/magomedcoder/haratsan/releases/tag/v0.1.0").unwrap(),
            "v0.1.0"
        );
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.1.10", "0.1.9"));
    }
}
