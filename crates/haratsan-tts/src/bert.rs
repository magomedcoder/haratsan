use std::path::Path;
use std::sync::OnceLock;

use ndarray::Array2;
use ort::session::Session;
use ort::value::Tensor;
use regex::Regex;
use tokenizers::models::wordpiece::WordPiece;
use tokenizers::normalizers::BertNormalizer;
use tokenizers::pre_tokenizers::bert::BertPreTokenizer;
use tokenizers::processors::bert::BertProcessing;
use tokenizers::tokenizer::Tokenizer;

use crate::error::{Error, Result};

pub(crate) struct BertEncoder {
    tokenizer: Tokenizer,
}

impl BertEncoder {
    pub(crate) fn from_vocab(vocab_path: &Path) -> Result<Self> {
        let path = vocab_path.to_str().ok_or_else(|| {
            Error::Tokenizer("путь к словарю не является корректным UTF-8".into())
        })?;
        let wp = WordPiece::from_file(path)
            .unk_token("[UNK]".into())
            .build()
            .map_err(|e| Error::Tokenizer(e.to_string()))?;

        let mut tokenizer = Tokenizer::new(wp);
        tokenizer.with_normalizer(Some(BertNormalizer::new(true, true, None, true)));
        tokenizer.with_pre_tokenizer(Some(BertPreTokenizer));
        let cls_id = tokenizer.token_to_id("[CLS]").unwrap_or(101);
        let sep_id = tokenizer.token_to_id("[SEP]").unwrap_or(102);
        tokenizer.with_post_processor(Some(BertProcessing::new(
            ("[SEP]".into(), sep_id),
            ("[CLS]".into(), cls_id),
        )));

        Ok(Self { tokenizer })
    }
}

fn punct_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"^[-,.?!;:"]$"#).expect("regex"))
}

pub(crate) fn get_word_bert(
    session: &mut Session,
    encoder: &BertEncoder,
    text: &str,
    nopunc: bool,
) -> Result<Array2<f32>> {
    let cleaned = text.replace(['+', '_'], "");
    let encoding = encoder
        .tokenizer
        .encode(cleaned, true)
        .map_err(|e| Error::Tokenizer(e.to_string()))?;

    let ids: Vec<i64> = encoding.get_ids().iter().map(|&x| i64::from(x)).collect();
    let mask: Vec<i64> = encoding
        .get_attention_mask()
        .iter()
        .map(|&x| i64::from(x))
        .collect();
    let type_ids: Vec<i64> = encoding
        .get_type_ids()
        .iter()
        .map(|&x| i64::from(x))
        .collect();
    let tokens = encoding.get_tokens();
    let seq_len = ids.len();

    let outputs = session.run(ort::inputs![
        "input_ids" => Tensor::from_array(([1, seq_len], ids))?,
        "attention_mask" => Tensor::from_array(([1, seq_len], mask))?,
        "token_type_ids" => Tensor::from_array(([1, seq_len], type_ids))?,
    ])?;

    let (shape, data) = outputs[0].try_extract_tensor::<f32>()?;
    let (rows, hidden) = match shape.len() {
        3 => (shape[1] as usize, shape[2] as usize),
        2 => (shape[0] as usize, shape[1] as usize),
        _ => {
            return Err(Error::InvalidConfig(format!(
                "неожиданная форма выхода BERT: {shape:?}"
            )));
        }
    };
    let flat = if shape.len() == 3 {
        data[..rows * hidden].to_vec()
    } else {
        data.to_vec()
    };
    let nrows = if flat.len() == seq_len * hidden {
        seq_len
    } else {
        rows
    };
    let bert = Array2::from_shape_vec((nrows, hidden), {
        if flat.len() == nrows * hidden {
            flat
        } else {
            data[..nrows * hidden].to_vec()
        }
    })
    .map_err(|e| Error::InvalidConfig(e.to_string()))?;

    let selected: Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.starts_with('#') && !(nopunc && punct_re().is_match(t)))
        .map(|(i, _)| i)
        .collect();

    let mut out = Array2::<f32>::zeros((selected.len(), bert.ncols()));
    for (row, idx) in selected.into_iter().enumerate() {
        let idx = idx.min(bert.nrows() - 1);
        out.row_mut(row).assign(&bert.row(idx));
    }
    Ok(out)
}
