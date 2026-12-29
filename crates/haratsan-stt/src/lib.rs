#![deny(missing_docs)]

mod capture;
mod download;
mod error;
mod log;
mod models;
mod path;
mod recognition;
mod sys;

pub use capture::{ListenEvent, Listener, default_input_device_name, list_input_devices};
pub use download::{
    FetchProgress, ensure_model, ensure_model_with, ensure_native_lib_installed,
    ensure_native_lib_installed_with, find_local_model,
};
pub use error::{Error, Result};
pub use sys::ensure_native_lib;
