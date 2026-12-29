use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::sys::{ensure_native_lib, native_lib_dir};

const VOSK_VERSION: &str = "0.3.45";
const MODEL_PRE_URL: &str = "https://alphacephei.com/vosk/models/";
const MODEL_LIST_URL: &str = "https://alphacephei.com/vosk/models/model-list.json";

#[derive(Debug, Deserialize)]
struct ModelListEntry {
    name: String,
}

#[derive(Debug, Clone, Copy)]
pub enum FetchProgress {
    Bytes {
        downloaded: u64,
        total: Option<u64>,
    },
    Extract,
}

fn archive_name() -> Result<String> {
    let os = if cfg!(target_os = "windows") {
        "win64"
    } else if cfg!(target_os = "macos") {
        return Err(Error::NativeLib(
            "для macOS положите libvosk.dylib в ~/.haratsan/lib".into(),
        ));
    } else if cfg!(target_arch = "aarch64") {
        "linux-aarch64"
    } else if cfg!(target_arch = "x86") {
        "linux-x86"
    } else {
        "linux-x86_64"
    };
    Ok(format!("vosk-{os}-{VOSK_VERSION}.zip"))
}

fn lib_present() -> bool {
    ensure_native_lib().is_ok()
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn cache_dir() -> PathBuf {
    home_dir().join(".cache").join("vosk")
}

fn model_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.join("models"));
        dirs.push(parent.to_path_buf());
    }
    let home = home_dir();
    dirs.push(cache_dir());
    dirs.push(home.join(".haratsan").join("models"));
    dirs.push(home.join(".haratsan"));
    dirs.push(home.join(".cache").join("haratsan"));
    dirs.push(PathBuf::from("/usr/share/haratsan"));
    dirs.push(PathBuf::from("/usr/share/vosk"));
    dirs
}

fn looks_like_stt_model(path: &Path) -> bool {
    path.is_dir()
        && !path.join("model.onnx").is_file()
        && (path.join("am").is_dir() || path.join("conf").is_dir())
}

pub fn find_local_model(name: &str) -> Option<PathBuf> {
    model_dirs().into_iter().find_map(|directory| {
        let candidate = directory.join(name);
        looks_like_stt_model(&candidate).then_some(candidate)
    })
}

pub fn ensure_model(model_name: &str) -> Result<PathBuf> {
    ensure_model_with(model_name, |_| {})
}

pub fn ensure_model_with(
    model_name: &str,
    mut progress: impl FnMut(FetchProgress),
) -> Result<PathBuf> {
    if let Some(path) = find_local_model(model_name) {
        return Ok(path);
    }
    if !fetch_model_list()?.iter().any(|m| m.name == model_name) {
        return Err(Error::ModelNotFound(model_name.to_string()));
    }
    let parent = cache_dir();
    download_model(&parent, model_name, &mut progress)?;
    let path = parent.join(model_name);
    if looks_like_stt_model(&path) {
        Ok(path)
    } else {
        Err(Error::ModelNotFound(model_name.to_string()))
    }
}

fn fetch_model_list() -> Result<Vec<ModelListEntry>> {
    let body = ureq::get(MODEL_LIST_URL)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| Error::Http(e.to_string()))?
        .into_string()
        .map_err(|e| Error::Http(e.to_string()))?;
    Ok(serde_json::from_str(&body)?)
}

fn download_model(
    parent: &Path,
    model_name: &str,
    progress: &mut dyn FnMut(FetchProgress),
) -> Result<()> {
    fs::create_dir_all(parent)?;
    let url = format!("{MODEL_PRE_URL}{model_name}.zip");
    let zip_path = parent.join(format!("{model_name}.zip"));
    download_file(&url, &zip_path, 3600, progress).map_err(|e| match e {
        Error::NativeLib(msg) => Error::Http(msg),
        other => other,
    })?;
    progress(FetchProgress::Extract);
    let zip_file = File::open(&zip_path)?;
    let mut archive = zip::ZipArchive::new(zip_file)?;
    archive.extract(parent)?;
    let _ = fs::remove_file(&zip_path);
    Ok(())
}

pub fn ensure_native_lib_installed() -> Result<PathBuf> {
    ensure_native_lib_installed_with(|_| {})
}

pub fn ensure_native_lib_installed_with(
    mut progress: impl FnMut(FetchProgress),
) -> Result<PathBuf> {
    if lib_present() {
        return Ok(native_lib_dir());
    }
    let dir = native_lib_dir();
    fs::create_dir_all(&dir)?;
    let archive = archive_name()?;
    let url =
        format!("https://github.com/alphacep/vosk-api/releases/download/v{VOSK_VERSION}/{archive}");
    let zip_path = dir.join(&archive);
    download_file(&url, &zip_path, 180, &mut progress)?;
    progress(FetchProgress::Extract);
    extract_libs(&zip_path, &dir)?;
    let _ = fs::remove_file(&zip_path);
    ensure_native_lib()?;
    Ok(dir)
}

fn download_file(
    url: &str,
    dest: &Path,
    timeout_secs: u64,
    progress: &mut dyn FnMut(FetchProgress),
) -> Result<()> {
    let response = ureq::get(url)
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .call()
        .map_err(|e| Error::NativeLib(e.to_string()))?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    progress(FetchProgress::Bytes {
        downloaded: 0,
        total,
    });
    let mut reader = response.into_reader();
    let mut file = File::create(dest)?;
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let mut last_report = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        downloaded += n as u64;
        if downloaded.saturating_sub(last_report) >= 256 * 1024 {
            progress(FetchProgress::Bytes { downloaded, total });
            last_report = downloaded;
        }
    }
    progress(FetchProgress::Bytes { downloaded, total });
    Ok(())
}

fn extract_libs(zip_path: &Path, dest: &Path) -> Result<()> {
    let zip_file = File::open(zip_path)?;
    let mut archive =
        zip::ZipArchive::new(zip_file).map_err(|e| Error::NativeLib(e.to_string()))?;
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| Error::NativeLib(e.to_string()))?;
        let name = file
            .enclosed_name()
            .and_then(|p| p.file_name().map(|n| n.to_os_string()));
        let Some(name) = name else {
            continue;
        };
        let name = name.to_string_lossy();
        if !(name.contains("vosk")
            && (name.ends_with(".so")
                || name.ends_with(".dll")
                || name.ends_with(".dylib")
                || name.contains(".so.")))
        {
            continue;
        }
        let out = dest.join(name.as_ref());
        let mut target = File::create(&out)?;
        std::io::copy(&mut file, &mut target)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(())
}
