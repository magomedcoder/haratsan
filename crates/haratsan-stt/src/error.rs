use std::path::PathBuf;

use serde_json::Error as JsonError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("некорректный путь к модели: {0}")]
    InvalidPath(PathBuf),

    #[error("не удалось загрузить модель из {0}")]
    ModelLoad(PathBuf),

    #[error("не удалось создать распознаватель")]
    Recognizer,

    #[error("аудиобуфер слишком длинный ({0} сэмплов)")]
    BufferTooLong(usize),

    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),

    #[error("нативная библиотека распознавания недоступна: {0}")]
    NativeLib(String),

    #[error("ошибка HTTP: {0}")]
    Http(String),

    #[error("ошибка zip: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("ошибка JSON: {0}")]
    Json(#[from] JsonError),

    #[error("модель не найдена: {0}")]
    ModelNotFound(String),

    #[error("нет микрофона")]
    NoMicrophone,

    #[error("нет прав на микрофон: {0}")]
    MicPermission(String),

    #[error("устройство ввода недоступно: {0}")]
    MicUnavailable(String),
}

pub type Result<T> = std::result::Result<T, Error>;
