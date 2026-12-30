use crate::{Asr, AsrError, AsrOptions};
use std::path::Path;
use std::sync::Once;
use vaakya_core::{audio, Transcript, Word};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

static QUIET: Once = Once::new();

/// Local whisper.cpp (ggml model file, CPU by default).
pub struct WhisperAsr {
    ctx: WhisperContext,
    model_name: String,
}

impl WhisperAsr {
    pub fn load(model: &Path) -> Result<Self, AsrError> {
        QUIET.call_once(whisper_rs::install_logging_hooks);
        let p = model
            .to_str()
            .ok_or_else(|| AsrError::Model("non-utf8 path".into()))?;
        if !model.exists() {
            return Err(AsrError::Model(format!("missing model file {p}")));
        }
        let ctx = WhisperContext::new_with_params(p, WhisperContextParameters::default())
            .map_err(|e| AsrError::Model(e.to_string()))?;
        Ok(Self {
            ctx,
            model_name: model
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_default(),
        })
    }
}

fn is_special(t: &str) -> bool {
    let t = t.trim();
    t.is_empty() || (t.starts_with("[_") && t.ends_with(']')) || t.starts_with("<|")
}

impl Asr for WhisperAsr {
    fn name(&self) -> &str {
        &self.model_name
    }

    fn detect_language(&self, pcm: &[f32], threads: i32) -> Option<String> {
        let mut state = self.ctx.create_state().ok()?;
        let n = threads.max(1) as usize;
        // first 30 s are enough for Whisper's language head
        let head = &pcm[..pcm.len().min(16_000 * 30)];
        state.pcm_to_mel(head, n).ok()?;
        let (id, _) = state.lang_detect(0, n).ok()?;
        whisper_rs::get_lang_str(id).map(str::to_string)
    }

    fn transcribe(&self, pcm: &[f32], o: &AsrOptions) -> Result<Transcript, AsrError> {
        let mut state = self
            .ctx
            .create_state()
            .map_err(|e| AsrError::Inference(e.to_string()))?;
        let mut fp = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        fp.set_n_threads(o.threads.max(1));
        fp.set_translate(o.translate);
        fp.set_language(Some(o.language.as_deref().unwrap_or("auto")));
        fp.set_token_timestamps(true);
        fp.set_max_len(1);
        fp.set_split_on_word(true);
        fp.set_print_progress(false);
        fp.set_print_realtime(false);
        fp.set_print_special(false);
        fp.set_print_timestamps(false);
        if let Some(pr) = &o.prompt {
            fp.set_initial_prompt(pr);
        }
        state
            .full(fp, pcm)
            .map_err(|e| AsrError::Inference(e.to_string()))?;

        let lang = whisper_rs::get_lang_str(state.full_lang_id_from_state())
            .unwrap_or("unknown")
            .to_string();
        let mut words = vec![];
        for i in 0..state.full_n_segments() {
            let Some(seg) = state.get_segment(i) else {
                continue;
            };
            let text = seg
                .to_str_lossy()
                .map(|c| c.to_string())
                .unwrap_or_default();
            if is_special(&text) {
                continue;
            }
            let mut probs = vec![];
            for k in 0..seg.n_tokens() {
                if let Some(tok) = seg.get_token(k) {
                    let tt = tok
                        .to_str_lossy()
                        .map(|c| c.to_string())
                        .unwrap_or_default();
                    if !is_special(&tt) {
                        probs.push(tok.token_probability());
                    }
                }
            }
            let prob = if probs.is_empty() {
                1.0
            } else {
                probs.iter().sum::<f32>() / probs.len() as f32
            };
            words.push(Word {
                text: text.trim().to_string(),
                start: seg.start_timestamp() as f64 / 100.0,
                end: seg.end_timestamp() as f64 / 100.0,
                prob,
            });
        }
        Ok(Transcript {
            language: if o.translate { "en".into() } else { lang },
            words,
            duration: audio::duration_secs(pcm),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_model_is_an_error() {
        assert!(matches!(
            WhisperAsr::load(Path::new("/nope/ggml.bin")),
            Err(AsrError::Model(_))
        ));
    }
}
