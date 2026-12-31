use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;

use crate::error::{Error, Result};

const HF_MODELS: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models";
pub const ASR_FILE: &str = "en-ru-uk.tzf";
pub const VAD_FILE: &str = "silero_vad.onnx";
const ASR_GZ: &str = "en-ru-uk.tzf.gz";
const VAD_GZ: &str = "silero_vad.onnx.gz";

#[derive(Debug, Clone, Copy)]
pub enum FetchProgress {
    Bytes { downloaded: u64, total: Option<u64> },
    Extract,
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn stt_dir() -> PathBuf {
    home_dir().join(".haratsan").join("stt")
}

pub fn asr_path() -> PathBuf {
    stt_dir().join(ASR_FILE)
}

pub(crate) fn vad_path() -> PathBuf {
    stt_dir().join(VAD_FILE)
}

fn file_ready(path: &Path) -> bool {
    fs::metadata(path)
        .map(|meta| meta.is_file() && meta.len() > 0)
        .unwrap_or(false)
}

pub fn runtime_ready() -> bool {
    asr_ready() && vad_ready()
}

pub fn asr_ready() -> bool {
    file_ready(&asr_path())
}

pub fn vad_ready() -> bool {
    file_ready(&vad_path())
}

pub fn ensure_asr_with(mut progress: impl FnMut(FetchProgress)) -> Result<PathBuf> {
    fs::create_dir_all(stt_dir())?;
    if !asr_ready() {
        fetch_gz(ASR_GZ, &asr_path(), &mut progress)?;
    }
    if asr_ready() {
        Ok(asr_path())
    } else {
        Err(Error::ModelNotFound(ASR_FILE.into()))
    }
}

pub fn ensure_vad_with(mut progress: impl FnMut(FetchProgress)) -> Result<PathBuf> {
    fs::create_dir_all(stt_dir())?;
    if !vad_ready() {
        fetch_gz(VAD_GZ, &vad_path(), &mut progress)?;
    }
    if vad_ready() {
        Ok(vad_path())
    } else {
        Err(Error::ModelNotFound(VAD_FILE.into()))
    }
}

fn fetch_gz(name: &str, dest: &Path, progress: &mut dyn FnMut(FetchProgress)) -> Result<()> {
    let url = format!("{HF_MODELS}/{name}");
    let gz_path = stt_dir().join(name);
    download_file(&url, &gz_path, 3600, progress)?;
    progress(FetchProgress::Extract);
    gunzip(&gz_path, dest)?;
    let _ = fs::remove_file(&gz_path);
    if file_ready(dest) {
        Ok(())
    } else {
        Err(Error::ModelLoad(dest.to_path_buf()))
    }
}

fn gunzip(src: &Path, dest: &Path) -> Result<()> {
    let input = File::open(src)?;
    let mut decoder = GzDecoder::new(input);
    let tmp = dest.with_extension("tmp");
    let mut out = File::create(&tmp)?;
    std::io::copy(&mut decoder, &mut out)?;
    out.flush()?;
    fs::rename(&tmp, dest)?;
    Ok(())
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
        .map_err(|e| Error::Http(e.to_string()))?;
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
