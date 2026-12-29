use std::sync::mpsc::Receiver;

use crate::error::{Error, Result};
use crate::synth::SynthOptions;

const NO_AUDIO: &str = "Linux musl-сборка без ALSA: вывод звука недоступен";

pub fn default_output_device_name() -> Result<String> {
    Err(Error::OutputUnavailable(NO_AUDIO.into()))
}

pub fn list_output_devices() -> Result<Vec<String>> {
    Err(Error::OutputUnavailable(NO_AUDIO.into()))
}

pub struct Speaker {
    errors: Receiver<String>,
}

impl Speaker {
    pub fn start(
        _model_path: impl AsRef<std::path::Path>,
        _device: Option<&str>,
        _opts: SynthOptions,
    ) -> Result<Self> {
        Err(Error::OutputUnavailable(NO_AUDIO.into()))
    }

    pub fn enqueue(&self, _text: impl Into<String>) {}

    pub fn stop(&self) {}

    pub fn is_speaking(&self) -> bool {
        false
    }

    pub fn poll_errors(&self) -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(err) = self.errors.try_recv() {
            out.push(err);
        }
        out
    }
}
