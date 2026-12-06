use haratsan_core::i18n::{self, Msg};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

pub(crate) static CANCEL: AtomicBool = AtomicBool::new(false);

pub(crate) fn mirror_cancel(flag: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            if CANCEL.load(Ordering::SeqCst) {
                flag.store(true, Ordering::SeqCst);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });
}

pub(crate) fn install_ctrlc() {
    let _ = ctrlc::set_handler(|| {
        CANCEL.store(true, Ordering::SeqCst);
        eprintln!("{}", i18n::t(Msg::CancelHint));
    });
}

pub(crate) fn init_tracing(debug: bool, for_tui: bool) {
    let default = if debug { "debug" } else { "info" };
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse_lossy(std::env::var("RUST_LOG").unwrap_or_else(|_| default.into()));
    if for_tui {
        if let Some(path) = tui_log_path() {
            if let Ok(file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
            {
                let _ = tracing_subscriber::fmt()
                    .with_env_filter(filter)
                    .with_writer(std::sync::Mutex::new(file))
                    .with_ansi(false)
                    .try_init();
                return;
            }
        }
    }
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
}

pub(crate) fn tui_log_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("HARATSAN_TUI_LOG") {
        let path = PathBuf::from(p);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        return Some(path);
    }
    let dir = haratsan_core::config::haratsan_home().join("logs");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join("tui.log"))
}
