use haratsan_core::config::haratsan_home;
use haratsan_core::i18n;
use std::path::{Path, PathBuf};

fn user_home() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn models_dir() -> PathBuf {
    user_home().join(".cache").join("vosk")
}

fn looks_like_stt_model(path: &Path) -> bool {
    path.is_dir()
        && !path.join("model.onnx").is_file()
        && (path.join("am").is_dir() || path.join("conf").is_dir())
}

fn looks_like_tts_model(path: &Path) -> bool {
    path.is_dir() && path.join("model.onnx").is_file()
}

fn search_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        roots.push(parent.join("models"));
        roots.push(parent.to_path_buf());
    }
    let user = user_home();
    roots.push(models_dir());
    let home = haratsan_home();
    roots.push(home.join("models"));
    roots.push(home);
    roots.push(user.join(".cache").join("haratsan"));
    roots.push(PathBuf::from("/usr/share/haratsan"));
    roots.push(PathBuf::from("/usr/share/vosk"));
    roots
}

fn scan_named(roots: &[PathBuf], pred: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    for root in roots {
        if pred(root) {
            return Some(root.clone());
        }
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if pred(&path) {
                return Some(path);
            }
        }
    }
    None
}

fn lang_tag() -> String {
    i18n::locale().as_str().to_string()
}

pub fn preferred_stt_model_name() -> &'static str {
    if i18n::locale().as_str().starts_with("ru") {
        "vosk-model-ru-0.42"
    } else {
        "vosk-model-en-us-0.22"
    }
}

pub fn preferred_stt_model() -> Option<PathBuf> {
    let name = preferred_stt_model_name();
    search_roots().into_iter().find_map(|directory| {
        let candidate = directory.join(name);
        looks_like_stt_model(&candidate).then_some(candidate)
    })
}

pub fn resolve_stt_model() -> Option<PathBuf> {
    if let Some(path) = preferred_stt_model() {
        return Some(path);
    }
    let lang = lang_tag();
    let roots = search_roots();
    scan_named(&roots, |path| {
        looks_like_stt_model(path)
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.to_ascii_lowercase().contains(&lang) || lang == "en" && n.contains("en"))
                .unwrap_or(false)
    })
    .or_else(|| scan_named(&roots, looks_like_stt_model))
}

pub fn resolve_tts_model() -> Option<PathBuf> {
    if let Some(path) = haratsan_tts::find_local_model("vosk-model-tts-ru-0.9-multi") {
        return Some(path);
    }
    let lang = if lang_tag().starts_with("ru") {
        "ru"
    } else {
        "en-us"
    };
    haratsan_tts::find_local_lang(lang)
        .or_else(|| scan_named(&search_roots(), looks_like_tts_model))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_stt_under_vosk_cache() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let model = models_dir().join("vosk-model-small-ru");
            std::fs::create_dir_all(model.join("am")).unwrap();
            let found = resolve_stt_model();
            assert_eq!(found.as_deref(), Some(model.as_path()));
        });
    }

    #[test]
    fn prefers_accurate_stt_over_small() {
        let home = tempfile::tempdir().unwrap();
        crate::with_test_home(home.path(), || {
            let small = models_dir().join("vosk-model-small-ru-0.22");
            let accurate = models_dir().join(preferred_stt_model_name());
            std::fs::create_dir_all(small.join("am")).unwrap();
            std::fs::create_dir_all(accurate.join("am")).unwrap();
            let found = resolve_stt_model();
            assert_eq!(found.as_deref(), Some(accurate.as_path()));
        });
    }
}
