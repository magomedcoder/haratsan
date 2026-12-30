use crate::models::{
    preferred_stt_model, preferred_stt_model_name, preferred_tts_model_name, resolve_tts_model,
};

pub struct PrepareReport {
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum PrepareProgress {
    Stage {
        item: String,
    },
    Download {
        item: String,
        downloaded: u64,
        total: Option<u64>,
    },
    Extract {
        item: String,
    },
}

pub fn runtime_ready() -> bool {
    let stt = haratsan_stt::ensure_native_lib().is_ok() && preferred_stt_model().is_some();
    let tts_runtime =
        preferred_tts_model_name().is_none() || haratsan_tts::ensure_runtime_lib().is_ok();
    let tts = preferred_tts_model_name().is_none() || resolve_tts_model().is_some();
    stt && tts_runtime && tts
}

fn map_stt(item: &str, tick: haratsan_stt::FetchProgress) -> PrepareProgress {
    match tick {
        haratsan_stt::FetchProgress::Bytes { downloaded, total } => PrepareProgress::Download {
            item: item.to_string(),
            downloaded,
            total,
        },
        haratsan_stt::FetchProgress::Extract => PrepareProgress::Extract {
            item: item.to_string(),
        },
    }
}

fn map_tts(item: &str, tick: haratsan_tts::FetchProgress) -> PrepareProgress {
    match tick {
        haratsan_tts::FetchProgress::Bytes { downloaded, total } => PrepareProgress::Download {
            item: item.to_string(),
            downloaded,
            total,
        },
        haratsan_tts::FetchProgress::Extract => PrepareProgress::Extract {
            item: item.to_string(),
        },
    }
}

pub fn prepare_runtime(progress: impl Fn(PrepareProgress)) -> PrepareReport {
    let mut notes = Vec::new();

    if haratsan_stt::ensure_native_lib().is_err() {
        progress(PrepareProgress::Stage {
            item: "libvosk".into(),
        });
        match haratsan_stt::ensure_native_lib_installed_with(|tick| {
            progress(map_stt("libvosk", tick));
        }) {
            Ok(path) => notes.push(format!("libvosk: {}", path.display())),
            Err(err) => notes.push(format!("libvosk: {err}")),
        }
    }

    if preferred_stt_model().is_none() {
        let name = preferred_stt_model_name();
        progress(PrepareProgress::Stage {
            item: name.to_string(),
        });
        match haratsan_stt::ensure_model_with(name, |tick| {
            progress(map_stt(name, tick));
        }) {
            Ok(path) => notes.push(format!("stt: {}", path.display())),
            Err(err) => notes.push(format!("stt: {err}")),
        }
    }

    if preferred_tts_model_name().is_some() && haratsan_tts::ensure_runtime_lib().is_err() {
        progress(PrepareProgress::Stage {
            item: "libonnxruntime".into(),
        });
        match haratsan_tts::ensure_runtime_lib_installed_with(|tick| {
            progress(map_tts("libonnxruntime", tick));
        }) {
            Ok(path) => notes.push(format!("libonnxruntime: {}", path.display())),
            Err(err) => notes.push(format!("libonnxruntime: {err}")),
        }
    }

    if resolve_tts_model().is_none()
        && let Some(name) = preferred_tts_model_name()
    {
        progress(PrepareProgress::Stage {
            item: name.to_string(),
        });
        match haratsan_tts::ensure_model_with(name, |tick| {
            progress(map_tts(name, tick));
        }) {
            Ok(path) => notes.push(format!("tts: {}", path.display())),
            Err(err) => notes.push(format!("tts: {err}")),
        }
    }

    PrepareReport { notes }
}
