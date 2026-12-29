use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};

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

fn model_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.join("models"));
        dirs.push(parent.to_path_buf());
    }
    if let Some(home) = dirs::home_dir() {
        dirs.push(cache_dir());
        dirs.push(home.join(".haratsan").join("models"));
        dirs.push(home.join(".haratsan"));
        #[cfg(windows)]
        if let Some(local) = dirs::data_local_dir() {
            dirs.push(local.join("haratsan"));
            dirs.push(local.join("vosk"));
        }
        dirs.push(home.join(".cache").join("haratsan"));
    }
    dirs.push(PathBuf::from("/usr/share/haratsan"));
    dirs.push(PathBuf::from("/usr/share/vosk"));
    dirs
}

fn looks_like_tts_model(path: &Path) -> bool {
    path.is_dir() && path.join("model.onnx").is_file()
}

pub fn find_local_model(name: &str) -> Option<PathBuf> {
    model_dirs().into_iter().find_map(|directory| {
        let candidate = directory.join(name);
        looks_like_tts_model(&candidate).then_some(candidate)
    })
}

pub fn find_local_lang(lang: &str) -> Option<PathBuf> {
    find_local_by_lang(lang).or_else(|| {
        if lang.starts_with("ru") {
            find_local_model("vosk-model-tts-ru-0.9-multi")
        } else {
            None
        }
    })
}

fn cache_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".cache")
        .join("vosk")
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
    if looks_like_tts_model(&path) {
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

fn find_local_by_lang(lang: &str) -> Option<PathBuf> {
    let needle = format!("-{lang}");
    for directory in model_dirs() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if looks_like_tts_model(&path)
                && name.contains("tts")
                && name.to_ascii_lowercase().contains(&needle)
            {
                return Some(path);
            }
        }
    }
    None
}

fn download_model(
    parent: &Path,
    model_name: &str,
    progress: &mut dyn FnMut(FetchProgress),
) -> Result<()> {
    fs::create_dir_all(parent)?;
    let url = format!("{MODEL_PRE_URL}{model_name}.zip");
    let zip_path = parent.join(format!("{model_name}.zip"));

    let response = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(600))
        .call()
        .map_err(|e| Error::Http(e.to_string()))?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    progress(FetchProgress::Bytes {
        downloaded: 0,
        total,
    });

    let mut reader = response.into_reader();
    let mut file = File::create(&zip_path)?;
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

    progress(FetchProgress::Extract);
    let zip_file = File::open(&zip_path)?;
    let mut archive = zip::ZipArchive::new(zip_file)?;
    archive.extract(parent)?;
    let _ = fs::remove_file(&zip_path);
    Ok(())
}
