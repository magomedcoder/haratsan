use haratsan_core::i18n::{self, Msg};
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
    if for_tui {
        let filter = EnvFilter::builder()
            .with_default_directive(LevelFilter::ERROR.into())
            .parse_lossy("error");
        if let Ok(log) = haratsan_core::tty::ErrorLog::open() {
            let _ = tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_writer(std::sync::Mutex::new(log))
                .with_ansi(false)
                .try_init();
            return;
        }
    }
    let default = if debug { "debug" } else { "info" };
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse_lossy(std::env::var("RUST_LOG").unwrap_or_else(|_| default.into()));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
}
