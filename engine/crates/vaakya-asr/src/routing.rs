//! Language routing: Indic languages go to the Indic backend (IndicConformer),
//! everything else (English, auto-detected non-Indic, translate) to the general
//! backend (Whisper). A script guard sends the job back to the general backend
//! if the Indic backend ever answers in the wrong script or fails.
//!
//! Roman mode (`AsrOptions::roman`): for languages listed in `roman_langs`
//! a backend that writes Roman script directly (the Hinglish Whisper
//! fine-tune for Hindi) is tried first; its output must be Latin, otherwise
//! the native route runs and the caller transliterates. The per-language
//! choice comes from measurement (reports/ASR_INDIC_SUMMARY.md).

use crate::{Asr, AsrError, AsrOptions};
use vaakya_core::translit::{detect_script, Lang, Script};
use vaakya_core::Transcript;

/// Which backend served (or would serve) a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Indic,
    General,
    /// Indic backend tried, output rejected/failed, general backend used.
    GeneralFallback,
    /// Direct Roman-script backend (Roman mode).
    Roman,
}

/// Languages for which the measured best Roman output is a direct Roman
/// backend rather than native ASR + our transliterator. Empty by measurement
/// (reports/ASR_INDIC_SUMMARY.md, 2026-12-24): on FLEURS hi test (12 clips,
/// real speech) IndicConformer + transliterator scored Roman-loose WER 0.082
/// vs 0.31 for the Hinglish Whisper fine-tune (Apex), and ran ~40× faster;
/// Apex won only the synthetic (espeak) Hindi clip. Apex stays available as
/// an opt-in route, see [`OPT_IN_ROMAN_LANGS`].
pub const DEFAULT_ROMAN_LANGS: &[&str] = &[];

/// Languages that have a direct Roman-output model the user may opt into
/// (Hindi: Oriserve Hindi2Hinglish Apex, which spells English loanwords the
/// English way). Not the default; see [`DEFAULT_ROMAN_LANGS`].
pub const OPT_IN_ROMAN_LANGS: &[&str] = &["hi"];

/// True when `text` is in the native script of `lang` (or has no letters).
pub fn script_ok(text: &str, lang: Lang) -> bool {
    match detect_script(text) {
        Script::Other => true,
        s => s == lang.script(),
    }
}

/// Splits long audio into chunks of at most `max_s` seconds, cutting at the
/// quietest 100 ms window inside the last `search_s` seconds of each chunk so
/// that words are rarely split. Returns `(start, end)` sample ranges.
pub fn chunk_bounds(pcm: &[f32], sr: usize, max_s: f64, search_s: f64) -> Vec<(usize, usize)> {
    let max = (max_s * sr as f64) as usize;
    let search = ((search_s * sr as f64) as usize).min(max / 2);
    let win = sr / 10;
    let mut out = vec![];
    let mut s = 0;
    while s < pcm.len() {
        if pcm.len() - s <= max {
            out.push((s, pcm.len()));
            break;
        }
        let lo = s + max - search;
        let hi = s + max - win;
        let mut best = (f32::INFINITY, hi);
        let mut p = lo;
        while p <= hi {
            let e: f32 = pcm[p..p + win].iter().map(|x| x * x).sum();
            if e < best.0 {
                best = (e, p + win / 2);
            }
            p += win / 2;
        }
        out.push((s, best.1));
        s = best.1;
    }
    out
}

pub struct RoutedAsr {
    pub indic: Option<Box<dyn Asr>>,
    pub general: Box<dyn Asr>,
    /// Backend that writes Roman script directly (Roman mode only).
    pub roman: Option<Box<dyn Asr>>,
    /// Languages for which `roman` is preferred in Roman mode.
    pub roman_langs: Vec<String>,
}

impl RoutedAsr {
    pub fn new(indic: Option<Box<dyn Asr>>, general: Box<dyn Asr>) -> Self {
        Self {
            indic,
            general,
            roman: None,
            roman_langs: vec![],
        }
    }

    /// Adds a direct-Roman backend for `langs` (e.g. Hinglish Whisper for "hi").
    pub fn with_roman(mut self, roman: Box<dyn Asr>, langs: &[&str]) -> Self {
        self.roman = Some(roman);
        self.roman_langs = langs.iter().map(|s| s.to_string()).collect();
        self
    }

    fn roman_for(&self, lang: Option<&str>, o: &AsrOptions) -> bool {
        o.roman
            && !o.translate
            && self.roman.is_some()
            && lang.is_some_and(|l| self.roman_langs.iter().any(|r| r == l))
    }

    /// The backend a request for `lang` goes to first.
    pub fn route_for(&self, lang: Option<&str>, translate: bool) -> Route {
        match (lang.and_then(Lang::from_code), &self.indic) {
            (Some(_), Some(_)) if !translate => Route::Indic,
            _ => Route::General,
        }
    }

    /// Transcribes and reports which route served the result.
    pub fn transcribe_routed(
        &self,
        pcm: &[f32],
        o: &AsrOptions,
    ) -> Result<(Transcript, Route), AsrError> {
        let lang = match &o.language {
            Some(l) => Some(l.clone()),
            None if !o.translate && self.indic.is_some() => self
                .indic
                .as_ref()
                .and_then(|i| i.detect_language(pcm, o.threads))
                .or_else(|| self.general.detect_language(pcm, o.threads)),
            None => None,
        };
        if self.roman_for(lang.as_deref(), o) {
            if let Some(r) = &self.roman {
                let mut o2 = o.clone();
                o2.language = lang.clone();
                if let Ok(tr) = r.transcribe(pcm, &o2) {
                    if matches!(detect_script(&tr.text()), Script::Latn | Script::Other) {
                        return Ok((tr, Route::Roman));
                    }
                }
            }
        }
        if self.route_for(lang.as_deref(), o.translate) == Route::Indic {
            let l = lang.as_deref().and_then(Lang::from_code);
            let mut o2 = o.clone();
            o2.language = lang.clone();
            if let (Some(indic), Some(l)) = (&self.indic, l) {
                match indic.transcribe(pcm, &o2) {
                    Ok(tr) if script_ok(&tr.text(), l) => return Ok((tr, Route::Indic)),
                    _ => {
                        let tr = self.general.transcribe(pcm, &o2)?;
                        return Ok((tr, Route::GeneralFallback));
                    }
                }
            }
        }
        Ok((self.general.transcribe(pcm, o)?, Route::General))
    }
}

impl Asr for RoutedAsr {
    fn name(&self) -> &str {
        "routed"
    }
    fn transcribe(&self, pcm: &[f32], o: &AsrOptions) -> Result<Transcript, AsrError> {
        self.transcribe_routed(pcm, o).map(|(t, _)| t)
    }
    fn detect_language(&self, pcm: &[f32], threads: i32) -> Option<String> {
        self.general.detect_language(pcm, threads)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FakeAsr;
    use vaakya_core::Word;

    fn fake(text: &str, lang: &str) -> Box<dyn Asr> {
        Box::new(FakeAsr {
            words: vec![Word {
                text: text.into(),
                start: 0.0,
                end: 0.5,
                prob: 1.0,
            }],
            language: lang.into(),
        })
    }

    struct Detecting(Box<dyn Asr>, &'static str);
    impl Asr for Detecting {
        fn name(&self) -> &str {
            "det"
        }
        fn transcribe(&self, p: &[f32], o: &AsrOptions) -> Result<Transcript, AsrError> {
            self.0.transcribe(p, o)
        }
        fn detect_language(&self, _p: &[f32], _t: i32) -> Option<String> {
            Some(self.1.into())
        }
    }

    fn opts(l: Option<&str>) -> AsrOptions {
        AsrOptions {
            language: l.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn indic_language_goes_to_indic_backend() {
        let r = RoutedAsr::new(Some(fake("नमस्ते", "hi")), fake("hello", "en"));
        let (t, route) = r
            .transcribe_routed(&[0.0; 1600], &opts(Some("hi")))
            .unwrap();
        assert_eq!(route, Route::Indic);
        assert_eq!(t.text(), "नमस्ते");
        let (t, route) = r
            .transcribe_routed(&[0.0; 1600], &opts(Some("en")))
            .unwrap();
        assert_eq!(route, Route::General);
        assert_eq!(t.text(), "hello");
    }

    #[test]
    fn wrong_script_falls_back_to_general() {
        let r = RoutedAsr::new(Some(fake("namaste", "hi")), fake("नमस्ते", "hi"));
        let (t, route) = r
            .transcribe_routed(&[0.0; 1600], &opts(Some("hi")))
            .unwrap();
        assert_eq!(route, Route::GeneralFallback);
        assert_eq!(t.text(), "नमस्ते");
    }

    #[test]
    fn no_indic_backend_means_general() {
        let r = RoutedAsr::new(None, fake("नमस्ते", "hi"));
        assert_eq!(r.route_for(Some("hi"), false), Route::General);
        let (_, route) = r
            .transcribe_routed(&[0.0; 1600], &opts(Some("hi")))
            .unwrap();
        assert_eq!(route, Route::General);
    }

    #[test]
    fn auto_detect_routes_detected_indic_language() {
        let r = RoutedAsr::new(
            Some(fake("வணக்கம்", "ta")),
            Box::new(Detecting(fake("hello", "en"), "ta")),
        );
        let (t, route) = r.transcribe_routed(&[0.0; 1600], &opts(None)).unwrap();
        assert_eq!(route, Route::Indic);
        assert_eq!(t.text(), "வணக்கம்");
        // translate always goes to the general backend
        let mut o = opts(Some("ta"));
        o.translate = true;
        assert_eq!(
            r.transcribe_routed(&[0.0; 1600], &o).unwrap().1,
            Route::General
        );
    }

    #[test]
    fn roman_mode_prefers_direct_roman_backend_for_listed_languages() {
        let r = RoutedAsr::new(Some(fake("नमस्ते", "hi")), fake("hello", "en"))
            .with_roman(fake("namaste", "hi"), OPT_IN_ROMAN_LANGS);
        let mut o = opts(Some("hi"));
        o.roman = true;
        let (t, route) = r.transcribe_routed(&[0.0; 1600], &o).unwrap();
        assert_eq!((t.text().as_str(), route), ("namaste", Route::Roman));
        // native mode ignores the Roman backend
        let (t, route) = r
            .transcribe_routed(&[0.0; 1600], &opts(Some("hi")))
            .unwrap();
        assert_eq!((t.text().as_str(), route), ("नमस्ते", Route::Indic));
        // a language without a Roman backend never takes the Roman route
        let mut o = opts(Some("ta"));
        o.roman = true;
        assert_ne!(
            r.transcribe_routed(&[0.0; 1600], &o).unwrap().1,
            Route::Roman
        );
    }

    #[test]
    fn default_roman_langs_take_native_route() {
        // measured default: no direct-Roman model by default (native ASR + transliterator)
        let r = RoutedAsr::new(Some(fake("नमस्ते", "hi")), fake("hello", "en"))
            .with_roman(fake("namaste", "hi"), DEFAULT_ROMAN_LANGS);
        let mut o = opts(Some("hi"));
        o.roman = true;
        assert_eq!(
            r.transcribe_routed(&[0.0; 1600], &o).unwrap().1,
            Route::Indic
        );
    }

    #[test]
    fn roman_backend_answering_in_native_script_falls_back_to_native_route() {
        let r = RoutedAsr::new(Some(fake("नमस्ते", "hi")), fake("hello", "en"))
            .with_roman(fake("नमस्ते", "hi"), &["hi"]);
        let mut o = opts(Some("hi"));
        o.roman = true;
        assert_eq!(
            r.transcribe_routed(&[0.0; 1600], &o).unwrap().1,
            Route::Indic
        );
    }

    #[test]
    fn script_guard_basics() {
        assert!(script_ok("नमस्ते दोस्तों", Lang::Hi));
        assert!(!script_ok("namaste", Lang::Hi));
        assert!(script_ok("السلام", Lang::Ur));
        assert!(script_ok("", Lang::Ta));
    }

    #[test]
    fn chunks_cover_audio_and_respect_max() {
        let sr = 16_000;
        let mut pcm: Vec<f32> = (0..sr * 70)
            .map(|i| ((i % 50) as f32 / 50.0) - 0.5)
            .collect();
        // silence at 25.0–25.3 s should be chosen as the first cut
        for x in &mut pcm[sr * 25..sr * 25 + sr * 3 / 10] {
            *x = 0.0;
        }
        let c = chunk_bounds(&pcm, sr, 30.0, 10.0);
        assert_eq!(c.first().unwrap().0, 0);
        assert_eq!(c.last().unwrap().1, pcm.len());
        for w in c.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
        for (s, e) in &c {
            assert!(e - s <= sr * 30);
        }
        let cut = c[0].1 as f64 / sr as f64;
        assert!((25.0..25.3).contains(&cut), "cut at {cut}");
        assert_eq!(
            chunk_bounds(&pcm[..sr * 5], sr, 30.0, 10.0),
            vec![(0, sr * 5)]
        );
    }
}
