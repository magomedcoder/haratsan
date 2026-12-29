use anyhow::{Context, Result};
use haratsan_core::config::haratsan_home;
use haratsan_core::i18n::{self, Msg};
use std::path::PathBuf;

fn sidecar(name: &str) -> PathBuf {
    haratsan_home().join(name)
}

fn read_sidecar(name: &str) -> String {
    std::fs::read_to_string(sidecar(name))
        .ok()
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

fn read_device(name: &str, legacy: &str) -> String {
    if sidecar(name).is_file() {
        read_sidecar(name)
    } else {
        read_sidecar(legacy)
    }
}

fn persist_sidecar(name: &str, value: &str) -> Result<PathBuf> {
    let home = haratsan_home();
    std::fs::create_dir_all(&home).with_context(|| i18n::io_ctx(Msg::IoCreate, &home))?;
    let path = sidecar(name);
    let tmp = home.join(format!("{name}.tmp"));
    std::fs::write(&tmp, format!("{}\n", value.trim()))
        .with_context(|| i18n::io_ctx(Msg::IoWrite, &tmp))?;
    std::fs::rename(&tmp, &path).with_context(|| i18n::io_ctx(Msg::IoWrite, &path))?;
    Ok(path)
}

pub fn load_input_device() -> String {
    read_device("voice-input", "assistant-input")
}

pub fn load_output_device() -> String {
    read_device("voice-output", "assistant-output")
}

pub fn persist_input_device(name: &str) -> Result<PathBuf> {
    persist_sidecar("voice-input", name)
}

pub fn persist_output_device(name: &str) -> Result<PathBuf> {
    persist_sidecar("voice-output", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_device_choice() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            persist_input_device("mic-a").unwrap();
            persist_output_device("spk-b").unwrap();
            assert_eq!(load_input_device(), "mic-a");
            assert_eq!(load_output_device(), "spk-b");
            persist_input_device("").unwrap();
            assert!(load_input_device().is_empty());
        });
    }
}
