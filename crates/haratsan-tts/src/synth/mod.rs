mod options;
pub use options::SynthOptions;

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod audio;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod g2p_paths;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
mod run;

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
pub(crate) use audio::SAMPLE_RATE;

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
use crate::error::Result;
#[cfg(not(all(target_os = "linux", target_env = "musl")))]
use crate::model::Model;

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
use run::synth_audio;

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
pub(crate) struct Synth<'a> {
    model: &'a mut Model,
}

#[cfg(not(all(target_os = "linux", target_env = "musl")))]
impl<'a> Synth<'a> {
    pub(crate) fn new(model: &'a mut Model) -> Self {
        Self { model }
    }

    pub(crate) fn synth_audio(&mut self, text: &str, opts: SynthOptions) -> Result<Vec<i16>> {
        synth_audio(self.model, text, &opts)
    }
}

#[cfg(all(test, not(all(target_os = "linux", target_env = "musl"))))]
mod tests {
    use crate::download::find_local_model;
    use crate::model::Model;

    use super::{Synth, SynthOptions};

    #[test]
    #[ignore = "нужна локальная TTS-модель vosk-model-tts-ru-0.9-multi"]
    fn synth_smoke() {
        let path = find_local_model("vosk-model-tts-ru-0.9-multi").expect("модель");
        let mut model = Model::from_path(path).expect("загрузка");
        let mut synth = Synth::new(&mut model);
        let audio = synth
            .synth_audio(
                "Привет",
                SynthOptions {
                    speaker_id: 0,
                    noise_level: Some(0.0),
                    duration_noise_level: Some(0.0),
                    ..Default::default()
                },
            )
            .expect("синтез");
        assert!(!audio.is_empty());
        let dated = synth
            .synth_audio(
                "Сейчас четверг, 24 декабря 2026, 02:18.",
                SynthOptions {
                    speaker_id: 0,
                    noise_level: Some(0.0),
                    duration_noise_level: Some(0.0),
                    ..Default::default()
                },
            )
            .expect("синтез с цифрами");
        assert!(!dated.is_empty());
    }
}
