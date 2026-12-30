use crate::models::{preferred_stt_model, preferred_stt_model_name};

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
    haratsan_stt::ensure_native_lib().is_ok() && preferred_stt_model().is_some()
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

    PrepareReport { notes }
}
