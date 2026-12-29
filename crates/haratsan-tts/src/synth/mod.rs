mod audio;
mod g2p_paths;
mod run;

pub(crate) use audio::SAMPLE_RATE;
pub use run::SynthOptions;

use crate::error::Result;
use crate::model::Model;

use run::synth_audio;

pub(crate) struct Synth<'a> {
    model: &'a mut Model,
}

impl<'a> Synth<'a> {
    pub(crate) fn new(model: &'a mut Model) -> Self {
        Self { model }
    }

    pub(crate) fn synth_audio(&mut self, text: &str, opts: SynthOptions) -> Result<Vec<i16>> {
        synth_audio(self.model, text, &opts)
    }
}

#[cfg(test)]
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
