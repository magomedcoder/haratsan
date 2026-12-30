#[cfg(not(all(target_os = "linux", target_env = "musl")))]
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),

    #[error("ошибка JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("ошибка ONNX Runtime: {0}")]
    Ort(#[from] ort::Error),

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("ошибка токенизатора: {0}")]
    Tokenizer(String),

    #[error("ошибка HTTP: {0}")]
    Http(String),

    #[error("ONNX Runtime недоступен: {0}")]
    RuntimeLib(String),

    #[error("ошибка zip: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("модель не найдена: {0}")]
    ModelNotFound(String),

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("отсутствует файл модели: {0}")]
    MissingFile(PathBuf),

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("неизвестная фонема `{phoneme}` в phoneme_id_map")]
    UnknownPhoneme { phoneme: String },

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("нужны BERT-эмбеддинги, но токенизатор или модель отсутствуют")]
    BertRequired,

    #[cfg(not(all(target_os = "linux", target_env = "musl")))]
    #[error("некорректная конфигурация модели: {0}")]
    InvalidConfig(String),

    #[error("нет устройства вывода звука")]
    NoOutput,

    #[error("устройство вывода недоступно: {0}")]
    OutputUnavailable(String),
}

pub type Result<T> = std::result::Result<T, Error>;
