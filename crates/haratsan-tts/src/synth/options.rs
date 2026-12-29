#[derive(Debug, Clone, Default)]
pub struct SynthOptions {
    pub speaker_id: i64,
    pub noise_level: Option<f32>,
    pub speech_rate: Option<f32>,
    pub duration_noise_level: Option<f32>,
    pub scale: Option<f32>,
}
