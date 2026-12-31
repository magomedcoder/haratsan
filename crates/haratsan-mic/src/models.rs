use haratsan_core::i18n;
use std::path::PathBuf;

pub(crate) fn models_dir() -> PathBuf {
    haratsan_stt::stt_dir()
}

pub(crate) fn preferred_stt_lang() -> &'static str {
    if i18n::locale().as_str().starts_with("ru") {
        "ru"
    } else {
        "en"
    }
}

pub(crate) fn preferred_stt_model() -> Option<PathBuf> {
    haratsan_stt::runtime_ready().then(haratsan_stt::asr_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_stt_under_haratsan_home() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let dir = models_dir();
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(haratsan_stt::ASR_FILE), b"tzf").unwrap();
            std::fs::write(dir.join(haratsan_stt::VAD_FILE), b"onnx").unwrap();
            let found = preferred_stt_model();
            assert_eq!(
                found.as_deref(),
                Some(dir.join(haratsan_stt::ASR_FILE).as_path())
            );
        });
    }

    #[test]
    fn ignores_incomplete_stt_files() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let dir = models_dir();
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(haratsan_stt::ASR_FILE), b"tzf").unwrap();
            assert!(preferred_stt_model().is_none());
            std::fs::write(dir.join(haratsan_stt::VAD_FILE), b"onnx").unwrap();
            let found = preferred_stt_model();
            assert_eq!(
                found.as_deref(),
                Some(dir.join(haratsan_stt::ASR_FILE).as_path())
            );
        });
    }
}
