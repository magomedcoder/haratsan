#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod capture;
#[cfg(all(target_os = "linux", target_env = "musl"))]
#[path = "capture_musl.rs"]
mod capture;
mod download;
mod error;

pub use capture::{ListenEvent, Listener, default_input_device_name, list_input_devices};
pub use download::{
    ASR_FILE, FetchProgress, VAD_FILE, asr_path, asr_ready, ensure_asr_with, ensure_vad_with,
    runtime_ready, stt_dir, vad_ready,
};
pub use error::{Error, Result};
