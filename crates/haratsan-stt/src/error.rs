use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("не удалось загрузить модель из {0}")]
    ModelLoad(PathBuf),

    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),

    #[error("ошибка HTTP: {0}")]
    Http(String),

    #[error("модель не найдена: {0}")]
    ModelNotFound(String),

    #[error("ошибка распознавания: {0}")]
    Recognize(String),

    #[error("нет микрофона")]
    NoMicrophone,

    #[error("нет прав на микрофон: {0}")]
    MicPermission(String),

    #[error("устройство ввода недоступно: {0}")]
    MicUnavailable(String),
}

pub type Result<T> = std::result::Result<T, Error>;
