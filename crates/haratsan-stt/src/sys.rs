#![allow(non_camel_case_types)]
#![allow(clippy::missing_safety_doc)]

use std::os::raw::{c_char, c_int, c_short};
use std::path::PathBuf;
use std::sync::OnceLock;

use libloading::{Library, Symbol};

use crate::error::{Error, Result};

#[repr(C)]
pub(crate) struct VoskModel {
    _unused: [u8; 0],
}

#[repr(C)]
pub(crate) struct VoskRecognizer {
    _unused: [u8; 0],
}

struct VoskLib {
    _lib: Library,
    vosk_model_new: unsafe extern "C" fn(*const c_char) -> *mut VoskModel,
    vosk_model_free: unsafe extern "C" fn(*mut VoskModel),
    vosk_recognizer_new: unsafe extern "C" fn(*mut VoskModel, f32) -> *mut VoskRecognizer,
    vosk_recognizer_accept_waveform_s:
        unsafe extern "C" fn(*mut VoskRecognizer, *const c_short, c_int) -> c_int,
    vosk_recognizer_result: unsafe extern "C" fn(*mut VoskRecognizer) -> *const c_char,
    vosk_recognizer_partial_result: unsafe extern "C" fn(*mut VoskRecognizer) -> *const c_char,
    vosk_recognizer_final_result: unsafe extern "C" fn(*mut VoskRecognizer) -> *const c_char,
    vosk_recognizer_free: unsafe extern "C" fn(*mut VoskRecognizer),
    vosk_set_log_level: unsafe extern "C" fn(c_int),
}

static LIB: OnceLock<VoskLib> = OnceLock::new();

fn lib_names() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &["libvosk.dll", "vosk.dll"]
    }
    #[cfg(target_os = "macos")]
    {
        &["libvosk.dylib", "libvosk.so"]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &["libvosk.so", "libvosk.so.0"]
    }
}

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.to_path_buf());
        dirs.push(parent.join("lib"));
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        dirs.push(PathBuf::from(home).join(".haratsan").join("lib"));
    }
    dirs.push(PathBuf::from("/usr/local/lib"));
    dirs.push(PathBuf::from("/usr/lib"));
    dirs.push(PathBuf::from("/usr/lib/x86_64-linux-gnu"));
    dirs
}

fn load_library() -> std::result::Result<Library, String> {
    let mut last = String::from("libvosk not found");
    for dir in search_dirs() {
        for name in lib_names() {
            let path = dir.join(name);
            if path.is_file() {
                match unsafe { Library::new(&path) } {
                    Ok(lib) => return Ok(lib),
                    Err(e) => last = format!("{}: {e}", path.display()),
                }
            }
        }
    }
    for name in lib_names() {
        match unsafe { Library::new(name) } {
            Ok(lib) => return Ok(lib),
            Err(e) => last = format!("{name}: {e}"),
        }
    }
    Err(last)
}

unsafe fn load_sym<T: Copy>(lib: &Library, name: &[u8]) -> std::result::Result<T, String> {
    let sym: Symbol<T> = unsafe { lib.get(name) }.map_err(|e| {
        format!(
            "{}: {e}",
            String::from_utf8_lossy(name).trim_end_matches('\0')
        )
    })?;
    Ok(*sym)
}

impl VoskLib {
    fn load() -> std::result::Result<Self, String> {
        let lib = load_library()?;
        unsafe {
            Ok(Self {
                vosk_model_new: load_sym(&lib, b"vosk_model_new\0")?,
                vosk_model_free: load_sym(&lib, b"vosk_model_free\0")?,
                vosk_recognizer_new: load_sym(&lib, b"vosk_recognizer_new\0")?,
                vosk_recognizer_accept_waveform_s: load_sym(
                    &lib,
                    b"vosk_recognizer_accept_waveform_s\0",
                )?,
                vosk_recognizer_result: load_sym(&lib, b"vosk_recognizer_result\0")?,
                vosk_recognizer_partial_result: load_sym(
                    &lib,
                    b"vosk_recognizer_partial_result\0",
                )?,
                vosk_recognizer_final_result: load_sym(&lib, b"vosk_recognizer_final_result\0")?,
                vosk_recognizer_free: load_sym(&lib, b"vosk_recognizer_free\0")?,
                vosk_set_log_level: load_sym(&lib, b"vosk_set_log_level\0")?,
                _lib: lib,
            })
        }
    }
}

fn loaded() -> Result<&'static VoskLib> {
    if let Some(lib) = LIB.get() {
        return Ok(lib);
    }
    let lib = VoskLib::load().map_err(Error::NativeLib)?;
    Ok(LIB.get_or_init(|| lib))
}

pub(crate) fn native_lib_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".haratsan").join("lib")
}

pub fn ensure_native_lib() -> Result<()> {
    loaded().map(|_| ())
}

pub(crate) unsafe fn vosk_model_new(model_path: *const c_char) -> *mut VoskModel {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_model_new)(model_path) },
        Err(_) => std::ptr::null_mut(),
    }
}

pub(crate) unsafe fn vosk_model_free(model: *mut VoskModel) {
    if let Ok(lib) = loaded() {
        unsafe { (lib.vosk_model_free)(model) }
    }
}

pub(crate) unsafe fn vosk_recognizer_new(
    model: *mut VoskModel,
    sample_rate: f32,
) -> *mut VoskRecognizer {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_recognizer_new)(model, sample_rate) },
        Err(_) => std::ptr::null_mut(),
    }
}

pub(crate) unsafe fn vosk_recognizer_accept_waveform_s(
    recognizer: *mut VoskRecognizer,
    data: *const c_short,
    length: c_int,
) -> c_int {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_recognizer_accept_waveform_s)(recognizer, data, length) },
        Err(_) => -1,
    }
}

pub(crate) unsafe fn vosk_recognizer_result(recognizer: *mut VoskRecognizer) -> *const c_char {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_recognizer_result)(recognizer) },
        Err(_) => std::ptr::null(),
    }
}

pub(crate) unsafe fn vosk_recognizer_partial_result(
    recognizer: *mut VoskRecognizer,
) -> *const c_char {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_recognizer_partial_result)(recognizer) },
        Err(_) => std::ptr::null(),
    }
}

pub(crate) unsafe fn vosk_recognizer_final_result(
    recognizer: *mut VoskRecognizer,
) -> *const c_char {
    match loaded() {
        Ok(lib) => unsafe { (lib.vosk_recognizer_final_result)(recognizer) },
        Err(_) => std::ptr::null(),
    }
}

pub(crate) unsafe fn vosk_recognizer_free(recognizer: *mut VoskRecognizer) {
    if let Ok(lib) = loaded() {
        unsafe { (lib.vosk_recognizer_free)(recognizer) }
    }
}

pub(crate) unsafe fn vosk_set_log_level(log_level: c_int) {
    if let Ok(lib) = loaded() {
        unsafe { (lib.vosk_set_log_level)(log_level) }
    }
}
