use std::path::PathBuf;

use crate::download::FetchProgress;
use crate::error::{Error, Result};

const NO_RUNTIME: &str = "Linux musl-сборка без ONNX Runtime: синтез недоступен";

pub fn runtime_lib_path() -> Result<PathBuf> {
    Err(Error::RuntimeLib(NO_RUNTIME.into()))
}

pub fn ensure_runtime_lib() -> Result<()> {
    Err(Error::RuntimeLib(NO_RUNTIME.into()))
}

pub fn ensure_runtime_lib_installed_with(_progress: impl FnMut(FetchProgress)) -> Result<PathBuf> {
    Err(Error::RuntimeLib(NO_RUNTIME.into()))
}
