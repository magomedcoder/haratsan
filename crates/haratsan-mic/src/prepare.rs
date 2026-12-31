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
    haratsan_stt::runtime_ready()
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

    if !haratsan_stt::asr_ready() {
        let name = haratsan_stt::ASR_FILE;
        progress(PrepareProgress::Stage {
            item: name.to_string(),
        });
        match haratsan_stt::ensure_asr_with(|tick| {
            progress(map_stt(name, tick));
        }) {
            Ok(path) => notes.push(format!("stt: {}", path.display())),
            Err(err) => notes.push(format!("stt: {err}")),
        }
    }

    if !haratsan_stt::vad_ready() {
        let name = haratsan_stt::VAD_FILE;
        progress(PrepareProgress::Stage {
            item: name.to_string(),
        });
        match haratsan_stt::ensure_vad_with(|tick| {
            progress(map_stt(name, tick));
        }) {
            Ok(path) => notes.push(format!("vad: {}", path.display())),
            Err(err) => notes.push(format!("vad: {err}")),
        }
    }

    PrepareReport { notes }
}
