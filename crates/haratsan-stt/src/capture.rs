use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};

use crate::error::{Error, Result};
use crate::log::silence_native_log;
use crate::models::Model;
use crate::recognition::{DecodingState, Recognizer};
use crate::sys::ensure_native_lib;

const TARGET_RATE: u32 = 16_000;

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
    pub fn start(model_path: impl AsRef<std::path::Path>, device: Option<&str>) -> Result<Self> {
        ensure_native_lib()?;
        silence_native_log();
        let model_path = model_path.as_ref().to_path_buf();
        if !model_path.is_dir() {
            return Err(Error::ModelLoad(model_path));
        }
        let device_name = device.map(str::to_string);
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let thread = thread::Builder::new()
            .name("haratsan-stt".into())
            .spawn(move || {
                if let Err(err) =
                    run_capture(&model_path, device_name.as_deref(), &stop_t, tx.clone())
                {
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
    model_path: &std::path::Path,
    device_name: Option<&str>,
    stop: &AtomicBool,
    tx: Sender<ListenEvent>,
) -> Result<()> {
    silence_native_log();
    let model = Model::new(model_path)?;
    let device = pick_input_device(device_name)?;
    let config = device
        .default_input_config()
        .map_err(|e| map_input_error(&e.to_string()))?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let recognizer = Recognizer::new(&model, TARGET_RATE as f32)?;
    let recognizer = Arc::new(Mutex::new(recognizer));
    let scratch = Arc::new(Mutex::new(Vec::<i16>::new()));

    let rec = recognizer.clone();
    let buf = scratch.clone();
    let tx_cb = tx.clone();

    let err_tx = tx.clone();
    let err_fn = move |err: cpal::StreamError| {
        let _ = err_tx.send(ListenEvent::Error(
            map_input_error(&err.to_string()).to_string(),
        ));
    };

    let io = CaptureIo {
        channels,
        sample_rate,
        recognizer: rec,
        scratch: buf,
        tx: tx_cb,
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

    while !stop.load(Ordering::Relaxed) {
        thread::sleep(std::time::Duration::from_millis(30));
    }
    drop(stream);
    if let Ok(mut rec) = recognizer.lock() {
        let text = rec.final_text();
        if !text.is_empty() {
            let _ = tx.send(ListenEvent::Final(text));
        }
    }
    Ok(())
}

struct CaptureIo {
    channels: u16,
    sample_rate: u32,
    recognizer: Arc<Mutex<Recognizer>>,
    scratch: Arc<Mutex<Vec<i16>>>,
    tx: Sender<ListenEvent>,
}

fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    io: CaptureIo,
    err_fn: impl FnMut(cpal::StreamError) + Send + 'static,
) -> Result<cpal::Stream>
where
    T: cpal::Sample + cpal::SizedSample + Send + 'static,
    i16: cpal::FromSample<T>,
{
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                let mut scratch = match io.scratch.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                scratch.clear();
                scratch.extend(data.iter().map(|v| v.to_sample::<i16>()));
                if io.channels > 1 {
                    stereo_to_mono(&mut scratch, io.channels);
                }
                if io.sample_rate != TARGET_RATE {
                    let resampled = resample_i16(&scratch, io.sample_rate, TARGET_RATE);
                    scratch.clear();
                    scratch.extend(resampled);
                }
                let mut recognizer = match io.recognizer.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                match recognizer.accept_waveform(&scratch) {
                    Ok(DecodingState::Running) => {
                        let partial = recognizer.partial_text();
                        if !partial.is_empty() {
                            let _ = io.tx.send(ListenEvent::Partial(partial));
                        }
                    }
                    Ok(DecodingState::Finalized) => {
                        let text = recognizer.result_text();
                        if !text.is_empty() {
                            let _ = io.tx.send(ListenEvent::Final(text));
                        }
                    }
                    Ok(DecodingState::Failed) => {
                        let _ = io
                            .tx
                            .send(ListenEvent::Error("ошибка распознавания".into()));
                    }
                    Err(err) => {
                        let _ = io.tx.send(ListenEvent::Error(err.to_string()));
                    }
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| map_input_error(&e.to_string()))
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

fn stereo_to_mono(input: &mut Vec<i16>, channels: u16) {
    let ch = channels as usize;
    if ch <= 1 {
        return;
    }
    let frames = input.len() / ch;
    for i in 0..frames {
        let mut acc = 0i32;
        for c in 0..ch {
            acc += i32::from(input[i * ch + c]);
        }
        input[i] = (acc / ch as i32) as i16;
    }
    input.truncate(frames);
}

fn resample_i16(input: &[i16], from: u32, to: u32) -> Vec<i16> {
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
