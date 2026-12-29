mod devices;
mod models;
mod prepare;
mod speech;
mod status;
mod voice;

pub use devices::{
    load_input_device, load_output_device, persist_input_device, persist_output_device,
};
pub use models::{models_dir, resolve_stt_model, resolve_tts_model};
pub use prepare::{PrepareProgress, PrepareReport, prepare_runtime, runtime_ready};
pub use speech::plain_speech;
pub use status::{StatusView, status_report};
pub use voice::{VoiceEvent, VoiceHandle, VoiceSnapshot, VoiceState, doctor_lines};

#[cfg(test)]
pub(crate) fn with_test_home<T>(home: &std::path::Path, f: impl FnOnce() -> T) -> T {
    use haratsan_core::config::override_haratsan_home;
    use std::sync::{Mutex, OnceLock};
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let _guard = LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    struct Reset {
        home: Option<std::ffi::OsString>,
        userprofile: Option<std::ffi::OsString>,
    }
    impl Drop for Reset {
        fn drop(&mut self) {
            override_haratsan_home(None);
            unsafe {
                match &self.home {
                    Some(value) => std::env::set_var("HOME", value),
                    None => std::env::remove_var("HOME"),
                }
                match &self.userprofile {
                    Some(value) => std::env::set_var("USERPROFILE", value),
                    None => std::env::remove_var("USERPROFILE"),
                }
            }
        }
    }
    override_haratsan_home(Some(home));
    let _reset = Reset {
        home: std::env::var_os("HOME"),
        userprofile: std::env::var_os("USERPROFILE"),
    };
    unsafe {
        std::env::set_var("HOME", home);
        std::env::set_var("USERPROFILE", home);
    }
    f()
}
