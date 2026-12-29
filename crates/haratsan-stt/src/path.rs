use std::ffi::CString;
use std::path::Path;

use crate::error::{Error, Result};

pub(crate) fn path_to_cstring(path: impl AsRef<Path>) -> Result<CString> {
    let path = path.as_ref();
    let text = path
        .to_str()
        .ok_or_else(|| Error::InvalidPath(path.to_path_buf()))?;
    CString::new(text).map_err(|_| Error::InvalidPath(path.to_path_buf()))
}
