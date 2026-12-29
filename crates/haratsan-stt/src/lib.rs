#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod capture;
#[cfg(all(target_os = "linux", target_env = "musl"))]
#[path = "capture_musl.rs"]
mod capture;
mod download;
mod error;
mod log;
mod model;
mod path;
mod recognizer;
mod sys;

pub use capture::{ListenEvent, Listener, default_input_device_name, list_input_devices};
pub use download::{
    FetchProgress, ensure_model_with, ensure_native_lib_installed_with, find_local_model,
};
pub use error::{Error, Result};
pub use sys::ensure_native_lib;
