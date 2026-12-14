use anyhow::{Context, Result, bail};
use haratsan_core::config::haratsan_home;
use haratsan_core::i18n::{self, Msg};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const RELEASES_LATEST: &str = "https://github.com/magomedcoder/haratsan/releases/latest";
const RELEASES_BASE: &str = "https://github.com/magomedcoder/haratsan/releases";
const CHECK_CACHE_SECS: u64 = 6 * 60 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatus {
    pub current: String,
    pub latest: String,
    pub update_available: bool,
    pub url: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateResult {
    pub status: UpdateStatus,
    pub installed: bool,
    pub binary: Option<String>,
}

pub fn current_version() -> String {
    normalize_version(crate::build_info::VERSION)
}

pub fn check() -> Result<UpdateStatus> {
    let current = current_version();
    let latest_tag = fetch_latest_tag()?;
    let latest = normalize_version(&latest_tag);
    let target = detect_target()?;
    Ok(UpdateStatus {
        update_available: is_newer(&latest, &current),
        url: format!("{RELEASES_BASE}/tag/v{latest}"),
        current,
        latest,
        target,
    })
}

pub fn check_cached() -> Result<UpdateStatus> {
    if let Some(cached) = read_check_cache() {
        return Ok(cached);
    }
    let status = check()?;
    let _ = write_check_cache(&status);
    Ok(status)
}

pub fn apply(force: bool) -> Result<UpdateResult> {
    let status = check()?;
    if !status.update_available && !force {
        return Ok(UpdateResult {
            status,
            installed: false,
            binary: None,
        });
    }

    let tag = format!("v{}", status.latest);
    let dest = install_destination()?;
    let asset = asset_name(&tag, &status.target);
    let url = format!("{RELEASES_BASE}/download/{tag}/{asset}");

    let tmp = tempfile_dir()?;
    let archive = tmp.join(&asset);
    download(&url, &archive).with_context(|| format!("download {url}"))?;

    let extracted = extract_binary(&archive, &tmp, &status.target)?;
    install_binary(&extracted, &dest)?;

    let _ = write_check_cache(&UpdateStatus {
        update_available: false,
        current: status.latest.clone(),
        latest: status.latest.clone(),
        url: status.url.clone(),
        target: status.target.clone(),
    });

    Ok(UpdateResult {
        binary: Some(dest.display().to_string()),
        status,
        installed: true,
    })
}

pub fn print_status(status: &UpdateStatus, text: bool) {
    if !text {
        println!(
            "{}",
            serde_json::to_string_pretty(status).unwrap_or_default()
        );
        return;
    }
    println!(
        "{}",
        i18n::tr(Msg::VersionCurrent, &[("version", &status.current)])
    );
    println!(
        "{}",
        i18n::tr(Msg::VersionLatest, &[("version", &status.latest)])
    );
    if status.update_available {
        println!(
            "{}",
            i18n::tr(
                Msg::VersionUpdateAvailable,
                &[("latest", &status.latest), ("current", &status.current)],
            )
        );
        println!("{}", i18n::t(Msg::VersionUpdateHint));
    } else {
        println!("{}", i18n::t(Msg::VersionUpToDate));
    }
}

pub fn print_result(result: &UpdateResult, text: bool) {
    if !text {
        println!(
            "{}",
            serde_json::to_string_pretty(result).unwrap_or_default()
        );
        return;
    }
    print_status(&result.status, true);
    if result.installed {
        let path = result.binary.as_deref().unwrap_or("haratsan");
        println!(
            "{}",
            i18n::tr(
                Msg::VersionUpdated,
                &[("version", &result.status.latest), ("path", path)],
            )
        );
        println!("{}", i18n::t(Msg::VersionRestartHint));
    }
}

fn fetch_latest_tag() -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("haratsan/{}", crate::build_info::VERSION))
        .redirect(reqwest::redirect::Policy::limited(10))
        .timeout(Duration::from_secs(20))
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

fn download(url: &str, dest: &Path) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(format!("haratsan/{}", crate::build_info::VERSION))
        .timeout(Duration::from_secs(180))
        .build()
        .context("http client")?;
    let mut resp = client
        .get(url)
        .send()
        .context("download request")?
        .error_for_status()
        .context("download HTTP error")?;
    let mut file = fs::File::create(dest).with_context(|| i18n::io_ctx(Msg::IoWrite, dest))?;
    resp.copy_to(&mut file).context("write download")?;
    file.flush()?;
    Ok(())
}

fn extract_binary(archive: &Path, tmp: &Path, target: &str) -> Result<PathBuf> {
    let out = tmp.join("out");
    fs::create_dir_all(&out)?;
    if target.contains("windows") {
        extract_zip(archive, &out)?;
        let exe = out.join("haratsan.exe");
        if exe.is_file() {
            return Ok(exe);
        }
        bail!("haratsan.exe not found in archive");
    }
    let status = Command::new("tar")
        .args(["-xzf"])
        .arg(archive)
        .arg("-C")
        .arg(&out)
        .status()
        .context("tar extract")?;
    if !status.success() {
        bail!("tar extract failed");
    }
    let bin = out.join("haratsan");
    if bin.is_file() {
        return Ok(bin);
    }
    bail!("haratsan binary not found in archive");
}

fn extract_zip(archive: &Path, out: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        let status = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                    archive.display(),
                    out.display()
                ),
            ])
            .status()
            .context("Expand-Archive")?;
        if !status.success() {
            bail!("Expand-Archive failed");
        }
        return Ok(());
    }
    #[cfg(not(windows))]
    {
        let _ = (archive, out);
        bail!("zip updates are only supported on Windows");
    }
}

fn install_binary(src: &Path, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).with_context(|| i18n::io_ctx(Msg::IoCreate, parent))?;
    }
    let staging = dest.with_extension("new");
    fs::copy(src, &staging).with_context(|| format!("copy to {}", staging.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&staging)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&staging, perms)?;
    }

    if dest.exists() {
        let backup = dest.with_extension("old");
        let _ = fs::remove_file(&backup);
        fs::rename(dest, &backup).with_context(|| format!("backup {}", dest.display()))?;
        match fs::rename(&staging, dest) {
            Ok(()) => {
                let _ = fs::remove_file(&backup);
            }
            Err(err) => {
                let _ = fs::rename(&backup, dest);
                return Err(err).with_context(|| format!("replace {}", dest.display()));
            }
        }
    } else {
        fs::rename(&staging, dest).with_context(|| format!("install {}", dest.display()))?;
    }
    Ok(())
}

fn install_destination() -> Result<PathBuf> {
    if let Ok(dir) = std::env::var("INSTALL_DIR") {
        let dir = PathBuf::from(dir);
        #[cfg(windows)]
        {
            return Ok(dir.join("haratsan.exe"));
        }
        #[cfg(not(windows))]
        {
            return Ok(dir.join("haratsan"));
        }
    }
    let exe = std::env::current_exe().context("current_exe")?;
    let exe = fs::canonicalize(&exe).unwrap_or(exe);

    if can_replace(&exe) {
        return Ok(exe);
    }
    let home_bin = dirs_local_bin();
    #[cfg(windows)]
    {
        Ok(home_bin.join("haratsan.exe"))
    }
    #[cfg(not(windows))]
    {
        Ok(home_bin.join("haratsan"))
    }
}

fn can_replace(path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    if !parent.is_dir() {
        return false;
    }
    let probe = parent.join(".haratsan-write-probe");
    match fs::File::create(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn dirs_local_bin() -> PathBuf {
    #[cfg(windows)]
    {
        haratsan_home()
            .parent()
            .map(|p| p.join(".local").join("bin"))
            .unwrap_or_else(|| PathBuf::from(r".\.local\bin"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/"))
            .join(".local")
            .join("bin")
    }
}

fn detect_target() -> Result<String> {
    let built = crate::build_info::TARGET;
    if built != "unknown" && !built.is_empty() {
        return Ok(built.to_string());
    }
    runtime_target()
}

fn runtime_target() -> Result<String> {
    #[cfg(windows)]
    {
        return Ok("x86_64-pc-windows-msvc".into());
    }
    #[cfg(not(windows))]
    {
        let os = Command::new("uname")
            .arg("-s")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        let arch = Command::new("uname")
            .arg("-m")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        let os = os.trim();
        let arch = arch.trim();
        let arch = match arch {
            "x86_64" => "x86_64",
            "aarch64" | "arm64" => "aarch64",
            other => bail!("unsupported architecture: {other}"),
        };
        match os {
            "Linux" => Ok(format!("{arch}-linux-gnu")),
            "Darwin" => Ok(format!("{arch}-apple-darwin")),
            other => bail!("unsupported OS: {other}"),
        }
    }
}

fn asset_label(target: &str) -> String {
    target.replace("-unknown-linux-", "-linux-")
}

fn asset_name(tag: &str, target: &str) -> String {
    let label = asset_label(target);
    if label.contains("windows") {
        format!("haratsan-{tag}-{label}.zip")
    } else {
        format!("haratsan-{tag}-{label}.tar.gz")
    }
}

fn tempfile_dir() -> Result<PathBuf> {
    let base = std::env::temp_dir().join(format!(
        "haratsan-update-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&base)?;
    Ok(base)
}

fn check_cache_path() -> PathBuf {
    haratsan_home().join("update-check.json")
}

#[derive(Debug, Deserialize, Serialize)]
struct CheckCache {
    checked_at: u64,
    status: UpdateStatus,
}

fn read_check_cache() -> Option<UpdateStatus> {
    let text = fs::read_to_string(check_cache_path()).ok()?;
    let cached: CheckCache = serde_json::from_str(&text).ok()?;
    let now = now_secs();
    if now.saturating_sub(cached.checked_at) > CHECK_CACHE_SECS {
        return None;
    }
    Some(cached.status)
}

fn write_check_cache(status: &UpdateStatus) -> Result<()> {
    let path = check_cache_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let cached = CheckCache {
        checked_at: now_secs(),
        status: status.clone(),
    };
    fs::write(path, serde_json::to_string_pretty(&cached)?)?;
    Ok(())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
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
            tag_from_url("https://github.com/magomedcoder/haratsan/releases/tag/v0.2.0").unwrap(),
            "v0.2.0"
        );
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.1.10", "0.1.9"));
    }

    #[test]
    fn asset_names() {
        assert_eq!(
            asset_name("v0.2.0", "x86_64-unknown-linux-gnu"),
            "haratsan-v0.2.0-x86_64-linux-gnu.tar.gz"
        );
        assert_eq!(
            asset_name("v0.2.0", "x86_64-linux-musl"),
            "haratsan-v0.2.0-x86_64-linux-musl.tar.gz"
        );
        assert_eq!(
            asset_name("v0.2.0", "x86_64-pc-windows-msvc"),
            "haratsan-v0.2.0-x86_64-pc-windows-msvc.zip"
        );
    }
}
