use std::collections::HashMap;
use std::sync::OnceLock;

use ndarray::Array2;
use regex::Regex;

use crate::config::{ModelConfig, PhonemeId};
use crate::error::Result;
use crate::g2p::convert;

type MultiPhone = (String, Vec<String>, i64, usize);
type MultiStreamIds = Vec<[i64; 5]>;
type BertRows = Vec<Vec<f32>>;

fn classic_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"([,.?!;:"() ])"#).expect("regex"))
}

fn multi_re(allow_underscore: bool) -> &'static Regex {
    if allow_underscore {
        static RE: OnceLock<Regex> = OnceLock::new();
        RE.get_or_init(|| Regex::new(r#"(\.\.\.|- |[ ,.?!;:"()_])"#).expect("regex"))
    } else {
        static RE: OnceLock<Regex> = OnceLock::new();
        RE.get_or_init(|| Regex::new(r#"(\.\.\.|- |[ ,.?!;:"()])"#).expect("regex"))
    }
}

fn lookup_word(dic: &HashMap<String, String>, word: &str) -> String {
    dic.get(word).cloned().unwrap_or_else(|| convert(word))
}

fn known_phones(config: &ModelConfig, pron: &str) -> Vec<String> {
    pron.split_whitespace()
        .filter(|p| config.phoneme_id_map.contains_key(*p))
        .map(str::to_string)
        .collect()
}

fn map_id(config: &ModelConfig, phoneme: &str) -> Result<i64> {
    Ok(config.phoneme_id(phoneme)?.first())
}

fn map_ids(config: &ModelConfig, phoneme: &str) -> Result<Vec<i64>> {
    Ok(config.phoneme_id(phoneme)?.as_slice().to_vec())
}

fn emb_row(embeddings: &Array2<f32>, idx: usize) -> Vec<f32> {
    embeddings.row(idx.min(embeddings.nrows() - 1)).to_vec()
}

fn classic_phonemes_with_bert(
    text: &str,
    embeddings: &Array2<f32>,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
) -> (Vec<String>, Vec<Vec<f32>>) {
    let pattern = classic_re();
    let mut phonemes = vec!["^".to_string()];
    let mut phone_embeddings = vec![emb_row(embeddings, 0)];
    let mut word_index = 1usize;

    for word in split_keep(pattern, &text.to_lowercase()) {
        if word.is_empty() {
            continue;
        }
        if pattern.is_match(&word) || word == "-" {
            if config.phoneme_id_map.contains_key(&word) {
                phonemes.push(word.clone());
                phone_embeddings.push(emb_row(embeddings, word_index));
            }
        } else {
            for p in known_phones(config, &lookup_word(dic, &word)) {
                phonemes.push(p);
                phone_embeddings.push(emb_row(embeddings, word_index));
            }
        }
        if word != " " {
            word_index += 1;
        }
    }
    phonemes.push("$".to_string());
    phone_embeddings.push(emb_row(embeddings, embeddings.nrows() - 1));
    (phonemes, phone_embeddings)
}

pub(crate) fn g2p(
    text: &str,
    embeddings: &Array2<f32>,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
) -> Result<(Vec<i64>, Vec<Vec<f32>>)> {
    let (phonemes, phone_embeddings) = classic_phonemes_with_bert(text, embeddings, dic, config);

    let mut phoneme_ids = vec![map_id(config, &phonemes[0])?];
    let mut phone_embeddings_is = vec![phone_embeddings[0].clone()];
    for i in 1..phonemes.len() {
        phoneme_ids.push(0);
        phoneme_ids.push(map_id(config, &phonemes[i])?);
        phone_embeddings_is.push(phone_embeddings[i].clone());
        phone_embeddings_is.push(phone_embeddings[i].clone());
    }
    Ok((phoneme_ids, phone_embeddings_is))
}

pub(crate) fn g2p_noblank(
    text: &str,
    embeddings: &Array2<f32>,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
) -> Result<(Vec<i64>, Vec<Vec<f32>>)> {
    let (phonemes, phone_embeddings) = classic_phonemes_with_bert(text, embeddings, dic, config);
    let phoneme_ids = phonemes
        .iter()
        .map(|p| map_id(config, p))
        .collect::<Result<Vec<_>>>()?;
    Ok((phoneme_ids, phone_embeddings))
}

pub(crate) fn g2p_noembed(
    text: &str,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
) -> Result<Vec<i64>> {
    let pattern = classic_re();
    let mut phonemes = vec!["^".to_string()];
    for word in split_keep(pattern, &text.to_lowercase()) {
        if word.is_empty() {
            continue;
        }
        if pattern.is_match(&word) || word == "-" {
            if config.phoneme_id_map.contains_key(&word) {
                phonemes.push(word);
            }
        } else {
            phonemes.extend(known_phones(config, &lookup_word(dic, &word)));
        }
    }
    phonemes.push("$".to_string());

    Ok(match config.phoneme_id(&phonemes[0])? {
        PhonemeId::Multi(_) => {
            let mut ids = map_ids(config, &phonemes[0])?;
            for p in phonemes.iter().skip(1) {
                ids.push(0);
                ids.extend(map_ids(config, p)?);
            }
            ids
        }
        PhonemeId::Single(_) => {
            let mut ids = vec![map_id(config, &phonemes[0])?];
            for p in phonemes.iter().skip(1) {
                ids.push(0);
                ids.push(map_id(config, p)?);
            }
            ids
        }
    })
}

fn add_pos(x: &[String]) -> Vec<String> {
    if x.len() == 1 {
        return vec![format!("{}_S", x[0])];
    }
    x.iter()
        .enumerate()
        .map(|(i, p)| {
            if i == 0 {
                format!("{p}_B")
            } else if i + 1 == x.len() {
                format!("{p}_E")
            } else {
                format!("{p}_I")
            }
        })
        .collect()
}

fn collect_multistream_phones(
    text: &str,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
    word_pos: bool,
    allow_underscore: bool,
) -> Vec<MultiPhone> {
    let pattern = multi_re(allow_underscore);
    let lower = text.replace(" -", "- ").to_lowercase();

    let mut phonemes: Vec<MultiPhone> = vec![("^".into(), vec![], 0, 0)];
    let mut in_quote: i64 = 0;
    let mut cur_punc: Vec<String> = Vec::new();
    let mut bert_word_index = 1usize;

    for word in split_keep(pattern, &lower) {
        if word.is_empty() {
            continue;
        }
        if word == "\"" {
            in_quote = 1 - in_quote;
            continue;
        }
        if word == "- " || word == "-" {
            cur_punc.push("-".into());
            continue;
        }
        if pattern.is_match(&word) && word != " " {
            if config.phoneme_id_map.contains_key(&word) {
                cur_punc.push(word);
            }
            continue;
        }
        if word == " " {
            phonemes.push((
                " ".into(),
                std::mem::take(&mut cur_punc),
                in_quote,
                bert_word_index,
            ));
            continue;
        }

        let mut word_phonemes = known_phones(config, &lookup_word(dic, &word));
        if word_pos {
            word_phonemes = add_pos(&word_phonemes);
        }
        for p in word_phonemes {
            phonemes.push((p, vec![], in_quote, bert_word_index));
        }
        cur_punc.clear();
        bert_word_index += 1;
    }

    phonemes.push((" ".into(), cur_punc, in_quote, bert_word_index));
    phonemes.push(("$".into(), vec![], 0, bert_word_index));
    phonemes
}

fn encode_multistream(
    phonemes: &[MultiPhone],
    bert_embeddings: Option<&Array2<f32>>,
    config: &ModelConfig,
    with_duration: bool,
) -> Result<(MultiStreamIds, BertRows, Vec<f32>)> {
    let mut last_punc = " ".to_string();
    let mut last_sentence_punc = " ".to_string();
    let mut lp_phonemes = Vec::with_capacity(phonemes.len());
    let mut phone_bert_embeddings = Vec::with_capacity(phonemes.len());
    let mut phone_duration_extra = Vec::with_capacity(phonemes.len());

    for p in phonemes.iter().rev() {
        if p.1.iter().any(|x| x == "...") {
            last_sentence_punc = "...".into();
        } else if p.1.iter().any(|x| x == ".") {
            last_sentence_punc = ".".into();
        } else if p.1.iter().any(|x| x == "!") {
            last_sentence_punc = "!".into();
        } else if p.1.iter().any(|x| x == "?") {
            last_sentence_punc = "?".into();
        } else if p.1.iter().any(|x| x == "-") {
            last_sentence_punc = "-".into();
        }

        if !p.1.is_empty() {
            last_punc = p.1[0].clone();
        }
        let cur_punc = if p.1.is_empty() { "_" } else { p.1[0].as_str() };

        lp_phonemes.push([
            map_id(config, &p.0)?,
            map_id(config, cur_punc)?,
            p.2,
            map_id(config, &last_punc)?,
            map_id(config, &last_sentence_punc)?,
        ]);

        if let Some(bert) = bert_embeddings {
            phone_bert_embeddings.push(emb_row(bert, p.3));
        }
        if with_duration {
            phone_duration_extra.push(if p.1.iter().any(|x| x == "_") {
                20.0
            } else {
                0.0
            });
        }
    }

    lp_phonemes.reverse();
    phone_bert_embeddings.reverse();
    phone_duration_extra.reverse();
    Ok((lp_phonemes, phone_bert_embeddings, phone_duration_extra))
}

pub(crate) fn g2p_multistream(
    text: &str,
    bert_embeddings: Option<&Array2<f32>>,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
    word_pos: bool,
) -> Result<(MultiStreamIds, BertRows)> {
    let phones = collect_multistream_phones(text, dic, config, word_pos, false);
    let (ids, bert, _) = encode_multistream(&phones, bert_embeddings, config, false)?;
    Ok((ids, bert))
}

pub(crate) fn g2p_multistream_scales(
    text: &str,
    bert_embeddings: &Array2<f32>,
    dic: &HashMap<String, String>,
    config: &ModelConfig,
) -> Result<(MultiStreamIds, BertRows, Vec<f32>)> {
    let phones = collect_multistream_phones(text, dic, config, true, true);
    encode_multistream(&phones, Some(bert_embeddings), config, true)
}

fn split_keep(pattern: &Regex, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut last = 0;
    for m in pattern.find_iter(text) {
        if m.start() > last {
            out.push(text[last..m.start()].to_string());
        }
        out.push(m.as_str().to_string());
        last = m.end();
    }
    if last < text.len() {
        out.push(text[last..].to_string());
    }
    out
}
