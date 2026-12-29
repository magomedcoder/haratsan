use std::path::Path;
use std::ptr::NonNull;

use crate::error::{Error, Result};
use crate::path::path_to_cstring;
use crate::sys::{VoskModel, vosk_model_free, vosk_model_new};

/// Акустическая / языковая модель для распознавания.
pub(crate) struct Model(pub(crate) NonNull<VoskModel>);

impl Model {
    /// Загрузить модель из `model_path`.
    pub(crate) fn new(model_path: impl AsRef<Path>) -> Result<Self> {
        crate::sys::ensure_native_lib()?;
        let path = model_path.as_ref();
        let path_c = path_to_cstring(path)?;
        let model_ptr = unsafe { vosk_model_new(path_c.as_ptr()) };
        NonNull::new(model_ptr)
            .map(Self)
            .ok_or_else(|| Error::ModelLoad(path.to_path_buf()))
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { vosk_model_free(self.0.as_ptr()) }
    }
}

unsafe impl Send for Model {}
unsafe impl Sync for Model {}
