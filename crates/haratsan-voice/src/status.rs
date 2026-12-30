use crate::devices::{load_input_device, load_output_device};
use crate::models::{resolve_stt_model, resolve_tts_model};
use crate::voice::VoiceSnapshot;
use haratsan_core::i18n::{self, Msg};

pub struct StatusView<'a> {
    pub enabled: bool,
    pub preparing: bool,
    pub snapshot: Option<&'a VoiceSnapshot>,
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
    fallback.unwrap_or_else(|_| i18n::t(Msg::VoiceDeviceDefault).into())
}

pub fn status_report(view: StatusView<'_>) -> String {
    let mut lines = vec![i18n::t(Msg::VoiceStatusTitle).to_string()];
    let mode = if view.preparing {
        i18n::t(Msg::VoicePreparing).replace("{item}", "...")
    } else if view.enabled {
        i18n::t(Msg::VoiceBadgeOn).to_string()
    } else {
        i18n::t(Msg::VoiceBadgeOff).to_string()
    };
    lines.push(format!("{}: {mode}", i18n::t(Msg::VoiceStatusMode)));

    if let Some(snap) = view.snapshot {
        lines.push(format!(
            "{}: {}",
            i18n::t(Msg::VoiceStatusState),
            snap.state.as_str()
        ));
        lines.push(format!(
            "{}: {}",
            i18n::t(Msg::VoiceStatusListen),
            yn(snap.listening)
        ));
        if !snap.error.trim().is_empty() {
            lines.push(format!(
                "{}: {}",
                i18n::t(Msg::VoiceStatusError),
                snap.error
            ));
        }
    } else {
        lines.push(format!(
            "{}: {}",
            i18n::t(Msg::VoiceStatusListen),
            yn(false)
        ));
    }

    let mic = device_label(
        load_input_device(),
        haratsan_stt::default_input_device_name().map_err(|e| e.to_string()),
    );
    let out = device_label(
        load_output_device(),
        haratsan_tts::default_output_device_name().map_err(|e| e.to_string()),
    );
    lines.push(format!("{}: {mic}", i18n::t(Msg::VoiceStatusMic)));
    lines.push(format!("{}: {out}", i18n::t(Msg::VoiceStatusOut)));

    match haratsan_stt::ensure_native_lib() {
        Ok(()) => lines.push(format!(
            "{}: {} libvosk",
            i18n::t(Msg::VoiceStatusLib),
            i18n::t(Msg::DoctorOk)
        )),
        Err(err) => lines.push(format!(
            "{}: {} {err}",
            i18n::t(Msg::VoiceStatusLib),
            i18n::t(Msg::DoctorFail)
        )),
    }
    match haratsan_tts::ensure_runtime_lib() {
        Ok(()) => lines.push(format!(
            "{}: {} libonnxruntime",
            i18n::t(Msg::VoiceStatusOrt),
            i18n::t(Msg::DoctorOk)
        )),
        Err(err) => lines.push(format!(
            "{}: {} {err}",
            i18n::t(Msg::VoiceStatusOrt),
            i18n::t(Msg::DoctorFail)
        )),
    }
    match resolve_stt_model() {
        Some(path) => lines.push(format!(
            "{}: {} {}",
            i18n::t(Msg::VoiceStatusStt),
            i18n::t(Msg::DoctorOk),
            path.display()
        )),
        None => lines.push(format!(
            "{}: {} {}",
            i18n::t(Msg::VoiceStatusStt),
            i18n::t(Msg::DoctorFail),
            crate::models::models_dir().display()
        )),
    }
    match resolve_tts_model() {
        Some(path) => lines.push(format!(
            "{}: {} {}",
            i18n::t(Msg::VoiceStatusTts),
            i18n::t(Msg::DoctorOk),
            path.display()
        )),
        None => lines.push(format!(
            "{}: {}",
            i18n::t(Msg::VoiceStatusTts),
            i18n::t(Msg::DoctorFail)
        )),
    }
    lines.join("\n")
}
