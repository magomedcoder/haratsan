pub(crate) const SAMPLE_RATE: u32 = 22_050;

pub(crate) fn audio_float_to_int16(audio: &[f32], max_wav_value: f32) -> Vec<i16> {
    audio
        .iter()
        .map(|&s| {
            let v = (s * max_wav_value).clamp(-max_wav_value, max_wav_value);
            v as i16
        })
        .collect()
}
