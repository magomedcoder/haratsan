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
mod synth;

pub use download::{FetchProgress, ensure_model_with, find_local_model};
pub use error::{Error, Result};
pub use playback::{Speaker, default_output_device_name, list_output_devices};
pub use synth::SynthOptions;
