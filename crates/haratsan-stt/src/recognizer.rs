use std::ffi::CStr;
use std::os::raw::c_int;
use std::ptr::NonNull;

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::model::Model;
use crate::sys::*;

#[derive(Deserialize)]
struct TextResult {
    #[serde(default)]
    text: String,
    #[serde(default)]
    partial: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodingState {
    Finalized,
    Running,
    Failed,
}

impl DecodingState {
    pub(crate) fn from_c_int(value: c_int) -> Self {
        match value {
            1 => Self::Finalized,
            0 => Self::Running,
            _ => Self::Failed,
        }
    }
}

pub(crate) struct Recognizer(NonNull<VoskRecognizer>);

impl Recognizer {
    pub(crate) fn new(model: &Model, sample_rate: f32) -> Result<Self> {
        let ptr = unsafe { vosk_recognizer_new(model.0.as_ptr(), sample_rate) };
        NonNull::new(ptr).map(Self).ok_or(Error::Recognizer)
    }

    pub(crate) fn accept_waveform(&mut self, data: &[i16]) -> Result<DecodingState> {
        let len = i32::try_from(data.len()).map_err(|_| Error::BufferTooLong(data.len()))?;
        let state =
            unsafe { vosk_recognizer_accept_waveform_s(self.0.as_ptr(), data.as_ptr(), len) };
        Ok(DecodingState::from_c_int(state))
    }

    pub(crate) fn result_text(&mut self) -> String {
        json_field(unsafe { vosk_recognizer_result(self.0.as_ptr()) }, false)
    }

    pub(crate) fn partial_text(&mut self) -> String {
        json_field(
            unsafe { vosk_recognizer_partial_result(self.0.as_ptr()) },
            true,
        )
    }

    pub(crate) fn final_text(&mut self) -> String {
        json_field(
            unsafe { vosk_recognizer_final_result(self.0.as_ptr()) },
            false,
        )
    }
}

fn json_field(ptr: *const std::os::raw::c_char, partial: bool) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let raw = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("");
    let parsed: TextResult = serde_json::from_str(raw).unwrap_or(TextResult {
        text: String::new(),
        partial: String::new(),
    });
    if partial { parsed.partial } else { parsed.text }
}

unsafe impl Send for Recognizer {}
unsafe impl Sync for Recognizer {}

impl Drop for Recognizer {
    fn drop(&mut self) {
        unsafe { vosk_recognizer_free(self.0.as_ptr()) }
    }
}
