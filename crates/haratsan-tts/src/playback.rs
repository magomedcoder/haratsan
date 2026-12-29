use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use cpal::SampleFormat;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::error::{Error, Result};
use crate::model::Model;
use crate::synth::{SAMPLE_RATE, Synth, SynthOptions};

enum SpeakCmd {
    Push(String),
    Stop,
    Shutdown,
}

pub fn default_output_device_name() -> Result<String> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or(Error::NoOutput)?;
    device
        .name()
        .map_err(|e| Error::OutputUnavailable(e.to_string()))
}

pub fn list_output_devices() -> Result<Vec<String>> {
    let host = cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|e| Error::OutputUnavailable(e.to_string()))?;
    let mut names = Vec::new();
    for device in devices {
        if let Ok(name) = device.name() {
            names.push(name);
        }
    }
    Ok(names)
}

pub struct Speaker {
    tx: Sender<SpeakCmd>,
    speaking: Arc<AtomicBool>,
    errors: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

impl Speaker {
    pub fn start(
        model_path: impl AsRef<std::path::Path>,
        device: Option<&str>,
        opts: SynthOptions,
    ) -> Result<Self> {
        let model_path = model_path.as_ref().to_path_buf();
        if !model_path.join("model.onnx").is_file() {
            return Err(Error::MissingFile(model_path.join("model.onnx")));
        }
        let device_name = device.map(str::to_string);
        let (tx, rx) = mpsc::channel();
        let (err_tx, err_rx) = mpsc::channel();
        let speaking = Arc::new(AtomicBool::new(false));
        let speaking_t = speaking.clone();
        let thread = thread::Builder::new()
            .name("haratsan-tts".into())
            .spawn(move || {
                if let Err(err) = run_speaker(
                    &model_path,
                    device_name.as_deref(),
                    opts,
                    rx,
                    speaking_t,
                    err_tx.clone(),
                ) {
                    let _ = err_tx.send(err.to_string());
                }
            })
            .map_err(Error::Io)?;
        Ok(Self {
            tx,
            speaking,
            errors: err_rx,
            thread: Some(thread),
        })
    }

    pub fn enqueue(&self, text: impl Into<String>) {
        let text = text.into();
        if !text.trim().is_empty() {
            self.speaking.store(true, Ordering::Relaxed);
            let _ = self.tx.send(SpeakCmd::Push(text));
        }
    }

    pub fn stop(&self) {
        let _ = self.tx.send(SpeakCmd::Stop);
    }

    pub fn is_speaking(&self) -> bool {
        self.speaking.load(Ordering::Relaxed)
    }

    pub fn poll_errors(&self) -> Vec<String> {
        let mut out = Vec::new();
        while let Ok(err) = self.errors.try_recv() {
            out.push(err);
        }
        out
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let _ = self.tx.send(SpeakCmd::Shutdown);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run_speaker(
    model_path: &std::path::Path,
    device_name: Option<&str>,
    opts: SynthOptions,
    rx: Receiver<SpeakCmd>,
    speaking: Arc<AtomicBool>,
    err_tx: Sender<String>,
) -> Result<()> {
    let mut model = Model::from_path(model_path)?;
    let mut queue: VecDeque<String> = VecDeque::new();
    loop {
        match rx.recv_timeout(std::time::Duration::from_millis(40)) {
            Ok(SpeakCmd::Push(text)) => queue.push_back(text),
            Ok(SpeakCmd::Stop) => {
                queue.clear();
                speaking.store(false, Ordering::Relaxed);
            }
            Ok(SpeakCmd::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                SpeakCmd::Push(text) => queue.push_back(text),
                SpeakCmd::Stop => {
                    queue.clear();
                    speaking.store(false, Ordering::Relaxed);
                }
                SpeakCmd::Shutdown => return Ok(()),
            }
        }
        let Some(text) = queue.pop_front() else {
            speaking.store(false, Ordering::Relaxed);
            continue;
        };
        speaking.store(true, Ordering::Relaxed);
        let pcm = {
            let mut synth = Synth::new(&mut model);
            match synth.synth_audio(&text, opts.clone()) {
                Ok(pcm) => pcm,
                Err(err) => {
                    let _ = err_tx.send(err.to_string());
                    speaking.store(false, Ordering::Relaxed);
                    continue;
                }
            }
        };
        if let Err(err) = play_pcm(&pcm, device_name, &rx, &mut queue, &speaking, &err_tx) {
            let _ = err_tx.send(err.to_string());
        }
        speaking.store(false, Ordering::Relaxed);
    }
    Ok(())
}

fn play_pcm(
    pcm: &[i16],
    device_name: Option<&str>,
    rx: &Receiver<SpeakCmd>,
    queue: &mut VecDeque<String>,
    speaking: &AtomicBool,
    err_tx: &Sender<String>,
) -> Result<()> {
    let host = cpal::default_host();
    let device = pick_output_device(&host, device_name)?;
    let config = device
        .default_output_config()
        .map_err(|e| Error::OutputUnavailable(e.to_string()))?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    let samples = if sample_rate == SAMPLE_RATE {
        pcm.to_vec()
    } else {
        resample_i16(pcm, SAMPLE_RATE, sample_rate)
    };
    let data = Arc::new(samples);
    let cursor = Arc::new(Mutex::new(0usize));
    let done = Arc::new(AtomicBool::new(false));
    let stop_play = Arc::new(AtomicBool::new(false));

    let data_cb = data.clone();
    let cursor_cb = cursor.clone();
    let done_cb = done.clone();
    let stop_cb = stop_play.clone();
    let err_tx_i16 = err_tx.clone();
    let err_tx_f32 = err_tx.clone();

    let stream = match config.sample_format() {
        SampleFormat::I16 => device.build_output_stream(
            &config.clone().into(),
            move |out: &mut [i16], _| {
                fill_output(out, channels, &data_cb, &cursor_cb, &done_cb, &stop_cb)
            },
            move |err| {
                let _ = err_tx_i16.send(err.to_string());
            },
            None,
        ),
        SampleFormat::F32 => device.build_output_stream(
            &config.clone().into(),
            move |out: &mut [f32], _| {
                fill_output_f32(out, channels, &data_cb, &cursor_cb, &done_cb, &stop_cb)
            },
            move |err| {
                let _ = err_tx_f32.send(err.to_string());
            },
            None,
        ),
        other => {
            return Err(Error::OutputUnavailable(format!(
                "неподдерживаемый формат {other}"
            )));
        }
    }
    .map_err(|e| Error::OutputUnavailable(e.to_string()))?;

    stream
        .play()
        .map_err(|e| Error::OutputUnavailable(e.to_string()))?;

    while !done.load(Ordering::Relaxed) {
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                SpeakCmd::Push(text) => queue.push_back(text),
                SpeakCmd::Stop | SpeakCmd::Shutdown => {
                    queue.clear();
                    stop_play.store(true, Ordering::Relaxed);
                    speaking.store(false, Ordering::Relaxed);
                    drop(stream);
                    return Ok(());
                }
            }
        }
        thread::sleep(std::time::Duration::from_millis(15));
    }
    drop(stream);
    Ok(())
}

fn fill_output(
    out: &mut [i16],
    channels: usize,
    data: &[i16],
    cursor: &Mutex<usize>,
    done: &AtomicBool,
    stop: &AtomicBool,
) {
    let mut idx = cursor.lock().unwrap_or_else(|e| e.into_inner());
    for frame in out.chunks_mut(channels.max(1)) {
        let sample = if stop.load(Ordering::Relaxed) || *idx >= data.len() {
            0
        } else {
            let s = data[*idx];
            *idx += 1;
            s
        };
        for ch in frame {
            *ch = sample;
        }
    }
    if *idx >= data.len() || stop.load(Ordering::Relaxed) {
        done.store(true, Ordering::Relaxed);
    }
}

fn fill_output_f32(
    out: &mut [f32],
    channels: usize,
    data: &[i16],
    cursor: &Mutex<usize>,
    done: &AtomicBool,
    stop: &AtomicBool,
) {
    let mut idx = cursor.lock().unwrap_or_else(|e| e.into_inner());
    for frame in out.chunks_mut(channels.max(1)) {
        let sample = if stop.load(Ordering::Relaxed) || *idx >= data.len() {
            0.0
        } else {
            let s = data[*idx] as f32 / 32768.0;
            *idx += 1;
            s
        };
        for ch in frame {
            *ch = sample;
        }
    }
    if *idx >= data.len() || stop.load(Ordering::Relaxed) {
        done.store(true, Ordering::Relaxed);
    }
}

fn pick_output_device(host: &cpal::Host, name: Option<&str>) -> Result<cpal::Device> {
    if let Some(want) = name.map(str::trim).filter(|s| !s.is_empty()) {
        let devices = host
            .output_devices()
            .map_err(|e| Error::OutputUnavailable(e.to_string()))?;
        for device in devices {
            if device.name().ok().as_deref() == Some(want) {
                return Ok(device);
            }
        }
        return Err(Error::OutputUnavailable(format!(
            "устройство не найдено: {want}"
        )));
    }
    host.default_output_device().ok_or(Error::NoOutput)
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
