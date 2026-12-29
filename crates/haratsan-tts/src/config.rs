use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub(crate) enum PhonemeId {
    Single(i64),
    Multi(Vec<i64>),
}

impl PhonemeId {
    pub(crate) fn as_slice(&self) -> &[i64] {
        match self {
            Self::Single(v) => std::slice::from_ref(v),
            Self::Multi(v) => v.as_slice(),
        }
    }

    pub(crate) fn first(&self) -> i64 {
        match self {
            Self::Single(v) => *v,
            Self::Multi(v) => v.first().copied().unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub(crate) struct InferenceConfig {
    #[serde(default = "default_noise")]
    pub(crate) noise_level: f32,
    #[serde(default = "default_speech_rate")]
    pub(crate) speech_rate: f32,
    #[serde(default = "default_duration_noise")]
    pub(crate) duration_noise_level: f32,
    #[serde(default = "default_scale")]
    pub(crate) scale: f32,
}

fn default_noise() -> f32 {
    0.8
}
fn default_speech_rate() -> f32 {
    1.0
}
fn default_duration_noise() -> f32 {
    0.8
}
fn default_scale() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ModelConfig {
    #[serde(default)]
    pub(crate) model_type: Option<String>,
    #[serde(default)]
    pub(crate) no_blank: i64,
    #[serde(default)]
    pub(crate) inference: InferenceConfig,
    pub(crate) phoneme_id_map: HashMap<String, PhonemeId>,
}

impl ModelConfig {
    pub(crate) fn load(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::MissingFile(path.to_path_buf())
            } else {
                Error::Io(e)
            }
        })?;
        Ok(serde_json::from_reader(file)?)
    }

    pub(crate) fn phoneme_id(&self, phoneme: &str) -> Result<&PhonemeId> {
        self.phoneme_id_map
            .get(phoneme)
            .ok_or_else(|| Error::UnknownPhoneme {
                phoneme: phoneme.to_string(),
            })
    }
}
