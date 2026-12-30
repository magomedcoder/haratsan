#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod bert;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod config;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod dictionary;
mod download;
mod error;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod g2p;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod model;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod normalize;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod playback;
#[cfg(all(target_os = "linux", target_env = "musl"))]
#[path = "playback_musl.rs"]
mod playback;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod runtime;
#[cfg(all(target_os = "linux", target_env = "musl"))]
#[path = "runtime_musl.rs"]
mod runtime;
mod synth;

pub use download::{FetchProgress, ensure_model_with, find_local_model};
pub use error::{Error, Result};
pub use playback::{Speaker, default_output_device_name, list_output_devices};
pub use runtime::{ensure_runtime_lib, ensure_runtime_lib_installed_with, runtime_lib_path};
pub use synth::SynthOptions;
