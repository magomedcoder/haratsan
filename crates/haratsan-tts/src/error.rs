use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),

    #[error("ошибка JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("ошибка ONNX Runtime: {0}")]
    Ort(#[from] ort::Error),

    #[error("ошибка токенизатора: {0}")]
    Tokenizer(String),

    #[error("ошибка HTTP: {0}")]
    Http(String),

    #[error("ошибка zip: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("модель не найдена: {0}")]
    ModelNotFound(String),

    #[error("отсутствует файл модели: {0}")]
    MissingFile(PathBuf),

    #[error("неизвестная фонема `{phoneme}` в phoneme_id_map")]
    UnknownPhoneme { phoneme: String },

    #[error("нужны BERT-эмбеддинги, но токенизатор или модель отсутствуют")]
    BertRequired,

    #[error("некорректная конфигурация модели: {0}")]
    InvalidConfig(String),

    #[error("нет устройства вывода звука")]
    NoOutput,

    #[error("устройство вывода недоступно: {0}")]
    OutputUnavailable(String),
}

pub type Result<T> = std::result::Result<T, Error>;
