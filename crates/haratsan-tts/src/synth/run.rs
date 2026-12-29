use ndarray::{Array2, Array3};
use ort::value::Tensor;

use crate::bert::get_word_bert;
use crate::error::{Error, Result};
use crate::model::Model;
use crate::normalize::verbalize;

use super::audio::audio_float_to_int16;
use super::g2p_paths::{g2p, g2p_multistream, g2p_multistream_scales, g2p_noblank, g2p_noembed};

#[derive(Debug, Clone, Default)]
pub struct SynthOptions {
    pub speaker_id: i64,
    pub noise_level: Option<f32>,
    pub speech_rate: Option<f32>,
    pub duration_noise_level: Option<f32>,
    pub scale: Option<f32>,
}

enum PreparedInput {
    Flat {
        ids: Vec<i64>,
        lengths: i64,
        bert: Option<Array3<f32>>,
        phone_duration_extra: Option<Array2<f32>>,
    },
    Multi {
        ids: Array3<i64>,
        lengths: i64,
        bert: Array3<f32>,
        phone_duration_extra: Option<Array2<f32>>,
    },
}

fn word_bert(model: &mut Model, text: &str, nopunc: bool) -> Result<Array2<f32>> {
    let (encoder, session) = model.bert.as_mut().ok_or(Error::BertRequired)?;
    get_word_bert(session, encoder, text, nopunc)
}

fn prepare(model: &mut Model, text: &str) -> Result<PreparedInput> {
    let text = verbalize(&text.trim().replace('—', "-"));
    let model_type = model.config.model_type.clone();
    let has_bert = model.bert.is_some();
    let no_blank = model.config.no_blank;

    if has_bert && model_type.as_deref() == Some("multistream_v3") {
        let bert = word_bert(model, &text.to_lowercase(), true)?;
        let (phoneme_ids, bert_embs, phone_duration_extra) =
            g2p_multistream_scales(&text, &bert, &model.dic, &model.config)?;
        return Ok(multi_from_parts(
            phoneme_ids,
            bert_embs,
            Some(phone_duration_extra),
        ));
    }

    if has_bert && model_type.as_deref() == Some("multistream_v2") {
        let bert = word_bert(model, &text, true)?;
        let (phoneme_ids, bert_embs) =
            g2p_multistream(&text, Some(&bert), &model.dic, &model.config, true)?;
        return Ok(multi_from_parts(phoneme_ids, bert_embs, None));
    }

    if !has_bert && model_type.as_deref() == Some("multistream_v2") {
        let (phoneme_ids, _) = g2p_multistream(&text, None, &model.dic, &model.config, true)?;
        let t = phoneme_ids.len();
        let mut ids = Array3::<i64>::zeros((1, 5, t));
        for (i, row) in phoneme_ids.iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                ids[[0, c, i]] = v;
            }
        }
        let bert_arr = Array3::<f32>::zeros((1, 768, t));
        return Ok(PreparedInput::Multi {
            ids,
            lengths: t as i64,
            bert: bert_arr,
            phone_duration_extra: None,
        });
    }

    if has_bert && model_type.as_deref() == Some("multistream_v1") {
        let bert = word_bert(model, &text, true)?;
        let (phoneme_ids, bert_embs) =
            g2p_multistream(&text, Some(&bert), &model.dic, &model.config, false)?;
        return Ok(multi_from_parts(phoneme_ids, bert_embs, None));
    }

    if has_bert && no_blank != 0 {
        let bert = word_bert(model, &text, false)?;
        let (phoneme_ids, bert_embs) = g2p_noblank(&text, &bert, &model.dic, &model.config)?;
        return Ok(flat_from_parts(phoneme_ids, Some(bert_embs)));
    }

    if has_bert {
        let bert = word_bert(model, &text, false)?;
        let (phoneme_ids, bert_embs) = g2p(&text, &bert, &model.dic, &model.config)?;
        return Ok(flat_from_parts(phoneme_ids, Some(bert_embs)));
    }

    let phoneme_ids = g2p_noembed(&text, &model.dic, &model.config)?;
    Ok(flat_from_parts(phoneme_ids, None))
}

fn multi_from_parts(
    phoneme_ids: Vec<[i64; 5]>,
    bert_embs: Vec<Vec<f32>>,
    phone_duration_extra: Option<Vec<f32>>,
) -> PreparedInput {
    let t = phoneme_ids.len();
    let mut ids = Array3::<i64>::zeros((1, 5, t));
    for (i, row) in phoneme_ids.iter().enumerate() {
        for (c, &v) in row.iter().enumerate() {
            ids[[0, c, i]] = v;
        }
    }
    let hidden = bert_embs.first().map(|e| e.len()).unwrap_or(768);
    let mut bert_arr = Array3::<f32>::zeros((1, hidden, t));
    for (i, emb) in bert_embs.iter().enumerate() {
        for (h, &v) in emb.iter().enumerate() {
            bert_arr[[0, h, i]] = v;
        }
    }
    let dur = phone_duration_extra.map(|extra| {
        let mut arr = Array2::<f32>::zeros((1, t));
        for (i, &v) in extra.iter().enumerate() {
            arr[[0, i]] = v;
        }
        arr
    });
    PreparedInput::Multi {
        ids,
        lengths: t as i64,
        bert: bert_arr,
        phone_duration_extra: dur,
    }
}

fn flat_from_parts(phoneme_ids: Vec<i64>, bert_embs: Option<Vec<Vec<f32>>>) -> PreparedInput {
    let lengths = phoneme_ids.len() as i64;
    let bert = bert_embs.map(|embs| {
        let t = embs.len();
        let hidden = embs.first().map(|e| e.len()).unwrap_or(0);
        let mut arr = Array3::<f32>::zeros((1, hidden, t));
        for (i, emb) in embs.iter().enumerate() {
            for (h, &v) in emb.iter().enumerate() {
                arr[[0, h, i]] = v;
            }
        }
        arr
    });
    PreparedInput::Flat {
        ids: phoneme_ids,
        lengths,
        bert,
        phone_duration_extra: None,
    }
}

pub(crate) fn synth_audio(model: &mut Model, text: &str, opts: &SynthOptions) -> Result<Vec<i16>> {
    let noise_level = opts
        .noise_level
        .unwrap_or(model.config.inference.noise_level);
    let speech_rate = opts
        .speech_rate
        .unwrap_or(model.config.inference.speech_rate);
    let duration_noise_level = opts
        .duration_noise_level
        .unwrap_or(model.config.inference.duration_noise_level);
    let scale = opts.scale.unwrap_or(model.config.inference.scale);

    let prepared = prepare(model, text)?;
    let scales = vec![noise_level, 1.0 / speech_rate, duration_noise_level];
    let sid = vec![opts.speaker_id];

    let audio = match prepared {
        PreparedInput::Flat {
            ids,
            lengths,
            bert,
            phone_duration_extra,
        } => {
            let t = ids.len();
            run_onnx(
                model,
                Tensor::from_array(([1usize, t], ids))?,
                Tensor::from_array(([1usize], vec![lengths]))?,
                Tensor::from_array(([3usize], scales))?,
                Tensor::from_array(([1usize], sid))?,
                bert,
                phone_duration_extra,
            )?
        }
        PreparedInput::Multi {
            ids,
            lengths,
            bert,
            phone_duration_extra,
        } => {
            let shape = ids.dim();
            let data: Vec<i64> = ids.iter().copied().collect();
            run_onnx(
                model,
                Tensor::from_array(([shape.0, shape.1, shape.2], data))?,
                Tensor::from_array(([1usize], vec![lengths]))?,
                Tensor::from_array(([3usize], scales))?,
                Tensor::from_array(([1usize], sid))?,
                Some(bert),
                phone_duration_extra,
            )?
        }
    };

    let audio: Vec<f32> = audio.into_iter().map(|s| s * scale).collect();
    Ok(audio_float_to_int16(&audio, 32767.0))
}

fn run_onnx(
    model: &mut Model,
    input: Tensor<i64>,
    input_lengths: Tensor<i64>,
    scales: Tensor<f32>,
    sid: Tensor<i64>,
    bert: Option<Array3<f32>>,
    phone_duration_extra: Option<Array2<f32>>,
) -> Result<Vec<f32>> {
    let outputs = if let Some(bert_arr) = bert {
        let shape = bert_arr.dim();
        let data: Vec<f32> = bert_arr.iter().copied().collect();
        let bert_t = Tensor::from_array(([shape.0, shape.1, shape.2], data))?;
        if let Some(dur) = phone_duration_extra {
            let dshape = dur.dim();
            let ddata: Vec<f32> = dur.iter().copied().collect();
            let dur_t = Tensor::from_array(([dshape.0, dshape.1], ddata))?;
            model.onnx.run(ort::inputs![
                "input" => input,
                "input_lengths" => input_lengths,
                "scales" => scales,
                "sid" => sid,
                "bert" => bert_t,
                "phone_duration_extra" => dur_t,
            ])?
        } else {
            model.onnx.run(ort::inputs![
                "input" => input,
                "input_lengths" => input_lengths,
                "scales" => scales,
                "sid" => sid,
                "bert" => bert_t,
            ])?
        }
    } else {
        model.onnx.run(ort::inputs![
            "input" => input,
            "input_lengths" => input_lengths,
            "scales" => scales,
            "sid" => sid,
        ])?
    };

    let (_shape, data) = outputs[0].try_extract_tensor::<f32>()?;
    Ok(data.to_vec())
}
