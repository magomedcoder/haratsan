use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::download::FetchProgress;
use crate::error::{Error, Result};

const ORT_VERSION: &str = "1.31.0";

struct RuntimePackage {
    archive: &'static str,
    sha256: &'static str,
}

pub fn runtime_lib_dir() -> PathBuf {
    home_dir().join(".haratsan").join("lib")
}

pub fn runtime_lib_path() -> Result<PathBuf> {
    find_runtime_lib().ok_or_else(|| {
        Error::RuntimeLib(format!(
            "{} not found in {}",
            preferred_lib_name(),
            runtime_lib_dir().display()
        ))
    })
}

pub fn ensure_runtime_lib() -> Result<()> {
    let path = runtime_lib_path()?;
    unsafe { libloading::Library::new(&path) }
        .map_err(|e| Error::RuntimeLib(format!("{}: {e}", path.display())))?;
    Ok(())
}

pub fn ensure_runtime_lib_installed_with(
    mut progress: impl FnMut(FetchProgress),
) -> Result<PathBuf> {
    if ensure_runtime_lib().is_ok() {
        return runtime_lib_path();
    }
    let package = runtime_package()?;
    let dir = runtime_lib_dir();
    fs::create_dir_all(&dir)?;
    let archive_path = dir.join(package.archive);
    let url = format!(
        "https://github.com/microsoft/onnxruntime/releases/download/v{ORT_VERSION}/{}",
        package.archive
    );
    download_file(&url, &archive_path, 180, &mut progress)?;
    verify_sha256(&archive_path, package.sha256)?;
    progress(FetchProgress::Extract);
    extract_runtime_libs(&archive_path, &dir)?;
    let _ = fs::remove_file(&archive_path);
    ensure_runtime_lib()?;
    runtime_lib_path()
}

fn runtime_package() -> Result<RuntimePackage> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    {
        Ok(RuntimePackage {
            archive: "onnxruntime-linux-x64-1.31.0.tgz",
            sha256: "cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57",
        })
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64", target_env = "gnu"))]
    {
        Ok(RuntimePackage {
            archive: "onnxruntime-linux-aarch64-1.31.0.tgz",
            sha256: "c5b8b3cca31f3d643a3b313b8f42e2d0f16a4fcefd02cda343d97bd5306afaab",
        })
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Ok(RuntimePackage {
            archive: "onnxruntime-osx-arm64-1.31.0.tgz",
            sha256: "1031b36dd3bdaa8d976a6130d9cf2a05e9be320b93ae804f8427b91dc3432afc",
        })
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Ok(RuntimePackage {
            archive: "onnxruntime-win-x64-1.31.0.zip",
            sha256: "3958d8a44984160692c1b4ffd0de3cb48f8c39f9d34bb31e433db06e30b82195",
        })
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
        all(target_os = "linux", target_arch = "aarch64", target_env = "gnu"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
    )))]
    {
        Err(Error::RuntimeLib(format!(
            "официальный ONNX Runtime {ORT_VERSION} недоступен для этой платформы"
        )))
    }
}

fn preferred_lib_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "onnxruntime.dll"
    }
    #[cfg(target_os = "macos")]
    {
        "libonnxruntime.dylib"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        "libonnxruntime.so"
    }
}

fn lib_names() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &["onnxruntime.dll"]
    }
    #[cfg(target_os = "macos")]
    {
        &["libonnxruntime.dylib", "libonnxruntime.1.31.0.dylib"]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &[
            "libonnxruntime.so",
            "libonnxruntime.so.1",
            "libonnxruntime.so.1.31.0",
        ]
    }
}

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(path) = std::env::var("ORT_DYLIB_PATH")
        && !path.is_empty()
        && let Some(parent) = Path::new(&path).parent()
    {
        dirs.push(parent.to_path_buf());
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.to_path_buf());
        dirs.push(parent.join("lib"));
    }
    dirs.push(runtime_lib_dir());
    dirs.push(PathBuf::from("/usr/local/lib"));
    dirs.push(PathBuf::from("/usr/lib"));
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    dirs.push(PathBuf::from("/usr/lib/x86_64-linux-gnu"));
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    dirs.push(PathBuf::from("/usr/lib/aarch64-linux-gnu"));
    dirs
}

fn find_runtime_lib() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("ORT_DYLIB_PATH") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    for dir in search_dirs() {
        for name in lib_names() {
            let path = dir.join(name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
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

fn verify_sha256(path: &Path, expected: &str) -> Result<()> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let got = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if got != expected {
        let _ = fs::remove_file(path);
        return Err(Error::RuntimeLib(format!(
            "SHA-256 {got} не совпал с ожидаемым {expected}"
        )));
    }
    Ok(())
}

fn is_runtime_lib(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.contains("onnxruntime")
        && (name.ends_with(".dll")
            || name.ends_with(".dylib")
            || name.ends_with(".so")
            || name.contains(".so."))
}

fn extract_runtime_libs(archive_path: &Path, dest: &Path) -> Result<()> {
    if archive_path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        extract_zip_libs(archive_path, dest)
    } else {
        extract_tgz_libs(archive_path, dest)
    }
}

fn extract_zip_libs(archive_path: &Path, dest: &Path) -> Result<()> {
    let zip_file = File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(zip_file)?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let Some(name) = file
            .enclosed_name()
            .and_then(|p| p.file_name().map(|n| n.to_os_string()))
        else {
            continue;
        };
        let name = name.to_string_lossy();
        if !is_runtime_lib(&name) {
            continue;
        }
        write_lib_file(&mut file, &dest.join(name.as_ref()))?;
    }
    Ok(())
}

fn extract_tgz_libs(archive_path: &Path, dest: &Path) -> Result<()> {
    let file = File::open(archive_path)?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let Some(name) = path.file_name().map(|n| n.to_os_string()) else {
            continue;
        };
        let name = name.to_string_lossy();
        if !is_runtime_lib(&name) {
            continue;
        }
        let out = dest.join(name.as_ref());
        if entry.header().entry_type().is_symlink() {
            let Some(target) = entry.link_name()? else {
                continue;
            };
            let target_name = target
                .file_name()
                .map(PathBuf::from)
                .unwrap_or_else(|| target.into_owned());
            write_lib_symlink(&target_name, &out)?;
            continue;
        }
        if entry.header().entry_type().is_file() {
            write_lib_file(&mut entry, &out)?;
        }
    }
    Ok(())
}

fn write_lib_file(reader: &mut dyn Read, dest: &Path) -> Result<()> {
    let mut target = File::create(dest)?;
    std::io::copy(reader, &mut target)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dest, fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

fn write_lib_symlink(target: &Path, dest: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        let _ = fs::remove_file(dest);
        std::os::unix::fs::symlink(target, dest)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (target, dest);
        Ok(())
    }
}
