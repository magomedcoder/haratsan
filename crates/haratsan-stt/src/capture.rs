use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};
use tinyasr::{Event, Models, Options, SAMPLE_RATE, Session, Word};

use crate::download::{asr_path, runtime_ready, vad_path};
use crate::error::{Error, Result};

#[derive(Debug, Clone)]
pub enum ListenEvent {
    Partial(String),
    Final(String),
    Error(String),
}

pub fn default_input_device_name() -> Result<String> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or(Error::NoMicrophone)?;
    device.name().map_err(|e| map_input_error(&e.to_string()))
}

pub fn list_input_devices() -> Result<Vec<String>> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| map_input_error(&e.to_string()))?;
    let mut names = Vec::new();
    for device in devices {
        if let Ok(name) = device.name() {
            names.push(name);
        }
    }
    Ok(names)
}

pub struct Listener {
    stop: Arc<AtomicBool>,
    events: Receiver<ListenEvent>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    pub fn start(lang: &str, device: Option<&str>) -> Result<Self> {
        if !runtime_ready() {
            return Err(Error::ModelNotFound(asr_path().display().to_string()));
        }
        let lang = lang.to_string();
        let device_name = device.map(str::to_string);
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let thread = thread::Builder::new()
            .name("haratsan-stt".into())
            .spawn(move || {
                if let Err(err) = run_capture(&lang, device_name.as_deref(), &stop_t, tx.clone()) {
                    let _ = tx.send(ListenEvent::Error(err.to_string()));
                }
            })
            .map_err(Error::Io)?;
        Ok(Self {
            stop,
            events: rx,
            thread: Some(thread),
        })
    }

    pub fn poll(&self) -> Vec<ListenEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            out.push(ev);
        }
        out
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run_capture(
    lang: &str,
    device_name: Option<&str>,
    stop: &AtomicBool,
    tx: Sender<ListenEvent>,
) -> Result<()> {
    let models = Models::load_file(asr_path(), vad_path())
        .map_err(|err| Error::Recognize(format!("{}: {err}", asr_path().display())))?;
    let mut session = Session::new(&models, lang, Options::default()).map_err(Error::Recognize)?;
    let device = pick_input_device(device_name)?;
    let config = device
        .default_input_config()
        .map_err(|e| map_input_error(&e.to_string()))?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let (audio_tx, audio_rx) = mpsc::channel::<Vec<f32>>();
    let err_tx = tx.clone();
    let err_fn = move |err: cpal::StreamError| {
        let _ = err_tx.send(ListenEvent::Error(
            map_input_error(&err.to_string()).to_string(),
        ));
    };
    let io = CaptureIo {
        channels,
        sample_rate,
        audio_tx,
    };
    let stream = match config.sample_format() {
        SampleFormat::I16 => build_stream::<i16>(&device, &config.clone().into(), io, err_fn),
        SampleFormat::F32 => build_stream::<f32>(&device, &config.clone().into(), io, err_fn),
        SampleFormat::I32 => build_stream::<i32>(&device, &config.into(), io, err_fn),
        other => {
            return Err(Error::MicUnavailable(format!(
                "неподдерживаемый формат сэмплов {other}"
            )));
        }
    }?;

    stream.play().map_err(|e| map_input_error(&e.to_string()))?;

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match audio_rx.recv_timeout(Duration::from_millis(30)) {
            Ok(chunk) => emit_events(&tx, session.push(&chunk)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(stream);
    while let Ok(chunk) = audio_rx.try_recv() {
        emit_events(&tx, session.push(&chunk));
    }
    emit_events(&tx, session.finish());
    Ok(())
}

struct CaptureIo {
    channels: u16,
    sample_rate: u32,
    audio_tx: Sender<Vec<f32>>,
}

fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    io: CaptureIo,
    err_fn: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<cpal::Stream>
where
    T: cpal::Sample + cpal::SizedSample + Send + 'static,
    f32: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                let mut samples: Vec<f32> = data.iter().map(|v| v.to_sample::<f32>()).collect();
                if io.channels > 1 {
                    stereo_to_mono(&mut samples, io.channels);
                }
                if io.sample_rate != SAMPLE_RATE {
                    samples = resample_f32(&samples, io.sample_rate, SAMPLE_RATE);
                }
                if !samples.is_empty() {
                    let _ = io.audio_tx.send(samples);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| map_input_error(&e.to_string()))
}

fn emit_events(tx: &Sender<ListenEvent>, events: Vec<Event>) {
    for event in events {
        match event {
            Event::Commit(words) => {
                let text = join_words(&words);
                if !text.is_empty() {
                    let _ = tx.send(ListenEvent::Final(text));
                }
            }
            Event::Replace(words) => {
                let text = join_words(&words);
                if !text.is_empty() {
                    let _ = tx.send(ListenEvent::Final(text));
                }
            }
            Event::Partial { open, tail } => {
                let mut words = open;
                words.extend(tail);
                let _ = tx.send(ListenEvent::Partial(join_words(&words)));
            }
            Event::Eou { .. } => {}
        }
    }
}

fn join_words(words: &[Word]) -> String {
    let mut out = String::new();
    for word in words {
        if word.text.is_empty() {
            continue;
        }
        if !out.is_empty() && !word.join {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out
}

fn pick_input_device(name: Option<&str>) -> Result<Device> {
    let host = cpal::default_host();
    if let Some(want) = name.map(str::trim).filter(|s| !s.is_empty()) {
        let devices = host
            .input_devices()
            .map_err(|e| map_input_error(&e.to_string()))?;
        for device in devices {
            if device.name().ok().as_deref() == Some(want) {
                return Ok(device);
            }
        }
        return Err(Error::MicUnavailable(format!(
            "устройство не найдено: {want}"
        )));
    }
    host.default_input_device().ok_or(Error::NoMicrophone)
}

fn stereo_to_mono(input: &mut Vec<f32>, channels: u16) {
    let ch = channels as usize;
    if ch <= 1 {
        return;
    }
    let frames = input.len() / ch;
    for i in 0..frames {
        let mut acc = 0.0f32;
        for c in 0..ch {
            acc += input[i * ch + c];
        }
        input[i] = acc / ch as f32;
    }
    input.truncate(frames);
}

fn resample_f32(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if input.is_empty() || from == 0 || from == to {
        return input.to_vec();
    }
    let out_len = ((input.len() as u64) * u64::from(to) / u64::from(from)).max(1) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = (i as u64) * u64::from(from) / u64::from(to);
        let idx = (src as usize).min(input.len() - 1);
        out.push(input[idx]);
    }
    out
}

fn map_input_error(msg: &str) -> Error {
    let lower = msg.to_ascii_lowercase();
    if lower.contains("permission")
        || lower.contains("access denied")
        || lower.contains("not permitted")
    {
        Error::MicPermission(msg.to_string())
    } else if lower.contains("busy") || lower.contains("unavailable") || lower.contains("in use") {
        Error::MicUnavailable(msg.to_string())
    } else if lower.contains("no default") || lower.contains("not found") {
        Error::NoMicrophone
    } else {
        Error::MicUnavailable(msg.to_string())
    }
}
