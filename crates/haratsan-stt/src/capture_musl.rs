use std::sync::mpsc::Receiver;

use crate::error::{Error, Result};

const NO_AUDIO: &str = "Linux musl-сборка без ALSA: микрофон недоступен";

#[derive(Debug, Clone)]
pub enum ListenEvent {
    Partial(String),
    Final(String),
    Error(String),
}

pub fn default_input_device_name() -> Result<String> {
    Err(Error::MicUnavailable(NO_AUDIO.into()))
}

pub fn list_input_devices() -> Result<Vec<String>> {
    Err(Error::MicUnavailable(NO_AUDIO.into()))
}

pub struct Listener {
    events: Receiver<ListenEvent>,
}

impl Listener {
    pub fn start(_model_path: impl AsRef<std::path::Path>, _device: Option<&str>) -> Result<Self> {
        Err(Error::MicUnavailable(NO_AUDIO.into()))
    }

    pub fn poll(&self) -> Vec<ListenEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            out.push(ev);
        }
        out
    }
}
