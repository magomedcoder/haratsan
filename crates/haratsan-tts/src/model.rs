use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::session::Session;

use crate::bert::BertEncoder;
use crate::config::ModelConfig;
use crate::dictionary::load_dictionary;
use crate::error::{Error, Result};

pub(crate) struct Model {
    pub(crate) config: ModelConfig,
    pub(crate) dic: HashMap<String, String>,
    pub(crate) onnx: Session,
    pub(crate) bert: Option<(BertEncoder, Session)>,
}

impl Model {
    pub(crate) fn from_path(model_path: impl AsRef<Path>) -> Result<Self> {
        Self::load(model_path.as_ref().to_path_buf())
    }

    fn load(model_path: PathBuf) -> Result<Self> {
        crate::runtime::ensure_runtime_lib()?;
        let runtime = crate::runtime::runtime_lib_path()?;
        let env = ort::init_from(&runtime)
            .map_err(|e| Error::RuntimeLib(e.to_string()))?
            .with_name("haratsan-tts")
            .build()?;

        let onnx_path = model_path.join("model.onnx");
        if !onnx_path.exists() {
            return Err(Error::MissingFile(onnx_path));
        }
        let onnx = Session::builder(&env)?.commit_from_file(&onnx_path)?;
        let dic = load_dictionary(&model_path.join("dictionary"))?;
        let config = ModelConfig::load(&model_path.join("config.json"))?;

        let vocab = model_path.join("bert").join("vocab.txt");
        let bert_onnx = model_path.join("bert").join("model.onnx");
        let bert = if vocab.exists() && bert_onnx.exists() {
            Some((
                BertEncoder::from_vocab(&vocab)?,
                Session::builder(&env)?.commit_from_file(&bert_onnx)?,
            ))
        } else {
            None
        };

        Ok(Self {
            config,
            dic,
            onnx,
            bert,
        })
    }
}
