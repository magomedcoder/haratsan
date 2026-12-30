use crate::devices::load_input_device;
use crate::mic::MicSnapshot;
use crate::models::preferred_stt_model;
use haratsan_core::i18n::{self, Msg};

pub struct StatusView<'a> {
    pub enabled: bool,
    pub preparing: bool,
    pub snapshot: Option<&'a MicSnapshot>,
}

fn yn(ok: bool) -> &'static str {
    if ok {
        i18n::t(Msg::StateOn)
    } else {
        i18n::t(Msg::StateOff)
    }
}

fn device_label(saved: String, fallback: Result<String, String>) -> String {
    if !saved.trim().is_empty() {
        return saved;
    }
    fallback.unwrap_or_else(|_| i18n::t(Msg::MicDeviceDefault).into())
}

pub fn status_report(view: StatusView<'_>) -> String {
    let mut lines = vec![i18n::t(Msg::MicStatusTitle).to_string()];
    let mode = if view.preparing {
        i18n::t(Msg::MicPreparing).replace("{item}", "...")
    } else if view.enabled {
        i18n::t(Msg::MicBadgeOn).to_string()
    } else {
        i18n::t(Msg::MicBadgeOff).to_string()
    };
    lines.push(format!("{}: {mode}", i18n::t(Msg::MicStatusMode)));

    if let Some(snap) = view.snapshot {
        lines.push(format!(
            "{}: {}",
            i18n::t(Msg::MicStatusState),
            snap.state.as_str()
        ));
        lines.push(format!(
            "{}: {}",
            i18n::t(Msg::MicStatusListen),
            yn(snap.listening)
        ));
        if !snap.error.trim().is_empty() {
            lines.push(format!("{}: {}", i18n::t(Msg::MicStatusError), snap.error));
        }
    } else {
        lines.push(format!("{}: {}", i18n::t(Msg::MicStatusListen), yn(false)));
    }

    let mic = device_label(
        load_input_device(),
        haratsan_stt::default_input_device_name().map_err(|e| e.to_string()),
    );
    lines.push(format!("{}: {mic}", i18n::t(Msg::MicStatusMic)));

    match haratsan_stt::ensure_native_lib() {
        Ok(()) => lines.push(format!(
            "{}: {} libvosk",
            i18n::t(Msg::MicStatusLib),
            i18n::t(Msg::DoctorOk)
        )),
        Err(err) => lines.push(format!(
            "{}: {} {err}",
            i18n::t(Msg::MicStatusLib),
            i18n::t(Msg::DoctorFail)
        )),
    }
    match preferred_stt_model() {
        Some(path) => lines.push(format!(
            "{}: {} {}",
            i18n::t(Msg::MicStatusStt),
            i18n::t(Msg::DoctorOk),
            path.display()
        )),
        None => lines.push(format!(
            "{}: {} {}",
            i18n::t(Msg::MicStatusStt),
            i18n::t(Msg::DoctorFail),
            crate::models::models_dir().display()
        )),
    }
    lines.join("\n")
}
