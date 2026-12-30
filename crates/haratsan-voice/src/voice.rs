use crate::devices::{load_input_device, load_output_device};
use crate::models::{resolve_stt_model, resolve_tts_model};
use crate::speech::plain_speech;
use haratsan_stt::{ListenEvent, Listener};
use haratsan_tts::{Speaker, SynthOptions};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VoiceState {
    #[default]
    Idle,
    Listen,
    Think,
    Speak,
}

impl VoiceState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Listen => "listen",
            Self::Think => "think",
            Self::Speak => "speak",
        }
    }
}

#[derive(Debug, Clone)]
pub enum VoiceEvent {
    Partial(String),
    Heard(String),
    Status { state: VoiceState, detail: String },
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct VoiceSnapshot {
    pub state: VoiceState,
    pub partial: String,
    pub listening: bool,
    pub error: String,
}

enum Cmd {
    Speak(String),
    Stop,
}

pub struct VoiceHandle {
    cmd: Sender<Cmd>,
    events: Receiver<VoiceEvent>,
    snapshot: Arc<Mutex<VoiceSnapshot>>,
    thread: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
}

impl VoiceHandle {
    pub fn start() -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let snapshot = Arc::new(Mutex::new(VoiceSnapshot {
            state: VoiceState::Listen,
            ..VoiceSnapshot::default()
        }));
        let snap_t = snapshot.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let thread = thread::Builder::new()
            .name("haratsan-voice".into())
            .spawn(move || run_loop(cmd_rx, ev_tx, snap_t, stop_t))
            .ok();
        Self {
            cmd: cmd_tx,
            events: ev_rx,
            snapshot,
            thread,
            stop,
        }
    }

    pub fn speak(&self, text: impl Into<String>) {
        let spoken = plain_speech(&text.into());
        if spoken.trim().is_empty() {
            return;
        }
        let _ = self.cmd.send(Cmd::Speak(spoken));
    }

    pub fn snapshot(&self) -> VoiceSnapshot {
        self.snapshot.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn poll(&self) -> Vec<VoiceEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.cmd.send(Cmd::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for VoiceHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn set_state(
    snapshot: &Mutex<VoiceSnapshot>,
    tx: &Sender<VoiceEvent>,
    state: VoiceState,
    detail: impl Into<String>,
) {
    let detail = detail.into();
    if let Ok(mut snap) = snapshot.lock() {
        snap.state = state;
        if state != VoiceState::Listen {
            snap.partial.clear();
        }
    }
    let _ = tx.send(VoiceEvent::Status { state, detail });
}

fn run_loop(
    cmd_rx: Receiver<Cmd>,
    tx: Sender<VoiceEvent>,
    snapshot: Arc<Mutex<VoiceSnapshot>>,
    stop: Arc<AtomicBool>,
) {
    let input_device = load_input_device();
    let output_device = load_output_device();

    let stt_model = resolve_stt_model();
    let tts_model = resolve_tts_model();

    let listener = match &stt_model {
        Some(path) => match Listener::start(path, nonempty(&input_device)) {
            Ok(listener) => Some(listener),
            Err(err) => {
                fail_start(&snapshot, &tx, err.to_string());
                None
            }
        },
        None => {
            fail_start(&snapshot, &tx, "нет модели STT".into());
            None
        }
    };
    if listener.is_none() {
        return;
    }
    if let Ok(mut snap) = snapshot.lock() {
        snap.listening = true;
        snap.error.clear();
    }

    let speaker = match &tts_model {
        Some(path) => {
            let opts = SynthOptions {
                speaker_id: 2,
                ..SynthOptions::default()
            };
            match Speaker::start(path, nonempty(&output_device), opts) {
                Ok(speaker) => Some(speaker),
                Err(err) => {
                    let _ = tx.send(VoiceEvent::Error(format!("TTS недоступен: {err}")));
                    None
                }
            }
        }
        None => {
            let _ = tx.send(VoiceEvent::Error("нет модели TTS".into()));
            None
        }
    };

    set_state(&snapshot, &tx, VoiceState::Listen, "listen");

    while !stop.load(Ordering::Relaxed) {
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                Cmd::Speak(text) => {
                    speak(speaker.as_ref(), &snapshot, &tx, &text);
                }
                Cmd::Stop => {
                    stop.store(true, Ordering::Relaxed);
                }
            }
        }

        if let Some(speaker) = &speaker {
            for err in speaker.poll_errors() {
                let _ = tx.send(VoiceEvent::Error(err));
            }
        }

        let speaking = speaker.as_ref().is_some_and(|s| s.is_speaking());
        let state = snapshot
            .lock()
            .map(|snap| snap.state)
            .unwrap_or(VoiceState::Idle);
        if speaking && state != VoiceState::Speak {
            set_state(&snapshot, &tx, VoiceState::Speak, "speak");
        } else if !speaking && state == VoiceState::Speak {
            set_state(&snapshot, &tx, VoiceState::Listen, "listen");
        }

        let events = listener.as_ref().map(|l| l.poll()).unwrap_or_default();
        for event in events {
            if speaking {
                continue;
            }
            match event {
                ListenEvent::Partial(text) => {
                    if let Ok(mut snap) = snapshot.lock() {
                        snap.partial = text.clone();
                        snap.state = VoiceState::Listen;
                    }
                    let _ = tx.send(VoiceEvent::Partial(text));
                }
                ListenEvent::Final(text) => {
                    if let Ok(mut snap) = snapshot.lock() {
                        snap.partial.clear();
                    }
                    let _ = tx.send(VoiceEvent::Heard(text));
                }
                ListenEvent::Error(err) => {
                    if let Ok(mut snap) = snapshot.lock() {
                        snap.error = err.clone();
                    }
                    let _ = tx.send(VoiceEvent::Error(err));
                }
            }
        }
        thread::sleep(Duration::from_millis(30));
    }

    drop(listener);
    if let Some(speaker) = speaker {
        speaker.stop();
        drop(speaker);
    }
    set_state(&snapshot, &tx, VoiceState::Idle, "idle");
}

fn fail_start(snapshot: &Mutex<VoiceSnapshot>, tx: &Sender<VoiceEvent>, msg: String) {
    if let Ok(mut snap) = snapshot.lock() {
        snap.error = msg.clone();
        snap.state = VoiceState::Idle;
        snap.listening = false;
    }
    let _ = tx.send(VoiceEvent::Error(msg));
}

fn speak(
    speaker: Option<&Speaker>,
    snapshot: &Mutex<VoiceSnapshot>,
    tx: &Sender<VoiceEvent>,
    text: &str,
) {
    if let Some(speaker) = speaker {
        set_state(snapshot, tx, VoiceState::Speak, text);
        speaker.enqueue(text.to_string());
    } else {
        set_state(snapshot, tx, VoiceState::Listen, "listen");
    }
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() { None } else { Some(value) }
}

pub fn doctor_lines() -> Vec<(String, bool, String)> {
    let mut checks = Vec::new();
    match haratsan_stt::ensure_native_lib() {
        Ok(()) => checks.push(("stt.lib".into(), true, "libvosk".into())),
        Err(err) => checks.push(("stt.lib".into(), false, err.to_string())),
    }
    match haratsan_tts::ensure_runtime_lib() {
        Ok(()) => checks.push(("tts.runtime".into(), true, "libonnxruntime".into())),
        Err(err) => checks.push(("tts.runtime".into(), false, err.to_string())),
    }
    match haratsan_stt::default_input_device_name() {
        Ok(name) => checks.push(("stt.mic".into(), true, name)),
        Err(err) => checks.push(("stt.mic".into(), false, err.to_string())),
    }
    match haratsan_tts::default_output_device_name() {
        Ok(name) => checks.push(("tts.output".into(), true, name)),
        Err(err) => checks.push(("tts.output".into(), false, err.to_string())),
    }
    match resolve_stt_model() {
        Some(path) => checks.push(("stt.model".into(), true, path.display().to_string())),
        None => checks.push((
            "stt.model".into(),
            false,
            format!("нет модели в {}", crate::models::models_dir().display()),
        )),
    }
    match resolve_tts_model() {
        Some(path) => checks.push(("tts.model".into(), true, path.display().to_string())),
        None => checks.push(("tts.model".into(), false, "нет модели TTS".into())),
    }
    checks
}
