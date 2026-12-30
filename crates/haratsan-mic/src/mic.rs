use crate::devices::load_input_device;
use crate::models::preferred_stt_model;
use haratsan_stt::{ListenEvent, Listener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MicState {
    #[default]
    Idle,
    Listen,
    Think,
}

impl MicState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Listen => "listen",
            Self::Think => "think",
        }
    }
}

#[derive(Debug, Clone)]
pub enum MicEvent {
    Partial(String),
    Heard(String),
    Status { state: MicState },
    Error(String),
}

#[derive(Debug, Clone, Default)]
pub struct MicSnapshot {
    pub state: MicState,
    pub listening: bool,
    pub error: String,
}

pub struct MicHandle {
    events: Receiver<MicEvent>,
    snapshot: Arc<Mutex<MicSnapshot>>,
    thread: Option<JoinHandle<()>>,
    stop: Arc<AtomicBool>,
}

impl MicHandle {
    pub fn start() -> Self {
        let (ev_tx, ev_rx) = mpsc::channel();
        let snapshot = Arc::new(Mutex::new(MicSnapshot {
            state: MicState::Listen,
            ..MicSnapshot::default()
        }));
        let snap_t = snapshot.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let thread = thread::Builder::new()
            .name("haratsan-mic".into())
            .spawn(move || run_loop(ev_tx, snap_t, stop_t))
            .ok();
        Self {
            events: ev_rx,
            snapshot,
            thread,
            stop,
        }
    }

    pub fn snapshot(&self) -> MicSnapshot {
        self.snapshot.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn poll(&self) -> Vec<MicEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for MicHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn set_state(snapshot: &Mutex<MicSnapshot>, tx: &Sender<MicEvent>, state: MicState) {
    if let Ok(mut snap) = snapshot.lock() {
        snap.state = state;
    }
    let _ = tx.send(MicEvent::Status { state });
}

fn run_loop(tx: Sender<MicEvent>, snapshot: Arc<Mutex<MicSnapshot>>, stop: Arc<AtomicBool>) {
    let input_device = load_input_device();

    let listener = match preferred_stt_model() {
        Some(path) => match Listener::start(&path, nonempty(&input_device)) {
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

    set_state(&snapshot, &tx, MicState::Listen);

    while !stop.load(Ordering::Relaxed) {
        let events = listener.as_ref().map(|l| l.poll()).unwrap_or_default();
        for event in events {
            match event {
                ListenEvent::Partial(text) => {
                    if let Ok(mut snap) = snapshot.lock() {
                        snap.state = MicState::Listen;
                    }
                    let _ = tx.send(MicEvent::Partial(text));
                }
                ListenEvent::Final(text) => {
                    let _ = tx.send(MicEvent::Heard(text));
                }
                ListenEvent::Error(err) => {
                    if let Ok(mut snap) = snapshot.lock() {
                        snap.error = err.clone();
                    }
                    let _ = tx.send(MicEvent::Error(err));
                }
            }
        }
        thread::sleep(Duration::from_millis(30));
    }

    drop(listener);
    set_state(&snapshot, &tx, MicState::Idle);
}

fn fail_start(snapshot: &Mutex<MicSnapshot>, tx: &Sender<MicEvent>, msg: String) {
    if let Ok(mut snap) = snapshot.lock() {
        snap.error = msg.clone();
        snap.state = MicState::Idle;
        snap.listening = false;
    }
    let _ = tx.send(MicEvent::Error(msg));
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
    match haratsan_stt::default_input_device_name() {
        Ok(name) => checks.push(("stt.mic".into(), true, name)),
        Err(err) => checks.push(("stt.mic".into(), false, err.to_string())),
    }
    match preferred_stt_model() {
        Some(path) => checks.push(("stt.model".into(), true, path.display().to_string())),
        None => checks.push((
            "stt.model".into(),
            false,
            format!("нет модели в {}", crate::models::models_dir().display()),
        )),
    }
    checks
}
