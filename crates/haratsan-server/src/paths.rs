use crate::proto::DaemonInfo;
use anyhow::{Context, Result};
use haratsan_core::config::haratsan_home;
use std::fs;
use std::path::PathBuf;

pub fn daemon_json_path() -> PathBuf {
    haratsan_home().join("daemon.json")
}

pub fn daemon_sock_path() -> PathBuf {
    haratsan_home().join("daemon.sock")
}

pub fn daemon_log_path() -> PathBuf {
    haratsan_home().join("logs").join("daemon.log")
}

pub fn read_info() -> Result<DaemonInfo> {
    let path = daemon_json_path();
    let text = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

pub fn write_info(info: &DaemonInfo) -> Result<()> {
    let home = haratsan_home();
    fs::create_dir_all(&home)?;
    fs::create_dir_all(home.join("logs"))?;
    let path = daemon_json_path();
    fs::write(&path, serde_json::to_string_pretty(info)?)?;
    Ok(())
}

pub fn clear_info() {
    let _ = fs::remove_file(daemon_json_path());
    #[cfg(unix)]
    {
        let _ = fs::remove_file(daemon_sock_path());
    }
}
