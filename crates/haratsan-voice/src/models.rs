use haratsan_core::i18n;
use std::path::PathBuf;

fn user_home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn models_dir() -> PathBuf {
    user_home().join(".cache").join("vosk")
}

pub fn preferred_stt_model_name() -> &'static str {
    if i18n::locale().as_str().starts_with("ru") {
        "vosk-model-ru-0.42"
    } else {
        "vosk-model-en-us-0.22"
    }
}

pub fn preferred_stt_model() -> Option<PathBuf> {
    haratsan_stt::find_local_model(preferred_stt_model_name())
}

pub fn resolve_stt_model() -> Option<PathBuf> {
    preferred_stt_model()
}

pub fn preferred_tts_model_name() -> Option<&'static str> {
    if i18n::locale().as_str().starts_with("ru") {
        Some("vosk-model-tts-ru-0.9-multi")
    } else {
        None
    }
}

pub fn resolve_tts_model() -> Option<PathBuf> {
    preferred_tts_model_name().and_then(haratsan_tts::find_local_model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_preferred_stt_under_vosk_cache() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let model = models_dir().join(preferred_stt_model_name());
            std::fs::create_dir_all(model.join("am")).unwrap();
            let found = resolve_stt_model();
            assert_eq!(found.as_deref(), Some(model.as_path()));
        });
    }

    #[test]
    fn ignores_small_stt_model() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let small = models_dir().join("vosk-model-small-ru-0.22");
            std::fs::create_dir_all(small.join("am")).unwrap();
            assert!(resolve_stt_model().is_none());
            let accurate = models_dir().join(preferred_stt_model_name());
            std::fs::create_dir_all(accurate.join("am")).unwrap();
            let found = resolve_stt_model();
            assert_eq!(found.as_deref(), Some(accurate.as_path()));
        });
    }
}
