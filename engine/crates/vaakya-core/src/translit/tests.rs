use super::*;

fn c(text: &str, l: Lang) -> String {
    romanize(text, l, &RomanOptions::default())
}

fn iso(text: &str, l: Lang) -> String {
    romanize(
        text,
        l,
        &RomanOptions {
            style: RomanStyle::Iso,
            ..Default::default()
        },
    )
}

#[test]
fn hinglish_reads_like_people_type() {
    assert_eq!(c("क्या कर रहे हो", Lang::Hi), "kya kar rahe ho");
    assert_eq!(c("अपना काम करो", Lang::Hi), "apna kaam karo");
    assert_eq!(c("समझते", Lang::Hi), "samajhte");
    assert_eq!(c("नमस्ते", Lang::Hi), "namaste");
}

#[test]
fn colloquial_output_is_ascii() {
    let samples = [
        ("ज़िंदगी बदल गई", Lang::Hi),
        ("আমি তোমাকে ভালোবাসি", Lang::Bn),
        ("ਕੀ ਹਾਲ ਹੈ", Lang::Pa),
        ("કેમ છો", Lang::Gu),
        ("ମୁଁ ଭଲ ଅଛି", Lang::Or),
        ("நான் வீட்டுக்கு போறேன்", Lang::Ta),
        ("ఏం చేస్తున్నావ్", Lang::Te),
        ("ನಾನು ಚೆನ್ನಾಗಿದ್ದೀನಿ", Lang::Kn),
        ("എന്റെ പേര്", Lang::Ml),
        ("मला माहित नाही", Lang::Mr),
        ("تم کہاں جا رہے ہو", Lang::Ur),
    ];
    for (t, l) in samples {
        let r = c(t, l);
        assert!(r.is_ascii(), "{l:?}: {r}");
        assert!(!r.is_empty());
        assert!(!r.contains('?'), "{l:?}: unmapped letter in {r}");
    }
}

#[test]
fn iso_layer_has_diacritics() {
    assert_eq!(iso("नमस्ते", Lang::Hi), "namastē");
    assert_eq!(iso("कृष्ण", Lang::Hi), "kr̥ṣṇa");
    assert_eq!(iso("தமிழ்", Lang::Ta), "tamiḻ");
}

#[test]
fn eleven_languages_have_colloquial_rules() {
    for (t, l, want) in [
        ("तुम", Lang::Hi, "tum"),
        ("কেমন", Lang::Bn, "kemon"),
        ("ਬਹੁਤ", Lang::Pa, "bahut"),
        ("કેમ", Lang::Gu, "kem"),
        ("କଣ", Lang::Or, "kana"),
        ("தம்பி", Lang::Ta, "thambi"),
        ("సరే", Lang::Te, "sare"),
        ("ಬನ್ನಿ", Lang::Kn, "banni"),
        ("ചേട്ടാ", Lang::Ml, "chetta"),
        ("चल", Lang::Mr, "chal"),
        ("دیکھو", Lang::Ur, "dekho"),
    ] {
        assert_eq!(c(t, l), want, "{l:?}");
    }
}

#[test]
fn latin_digits_and_punct_pass_through() {
    assert_eq!(c("मैं OK हूँ।", Lang::Hi), "main OK hoon.");
    assert_eq!(c("१२३ video", Lang::Hi), "123 video");
}

#[test]
fn script_detection_and_conversion() {
    assert_eq!(detect_script("नमस्ते दुनिया"), Script::Deva);
    assert_eq!(detect_script("hello"), Script::Latn);
    assert_eq!(detect_script("کیا حال"), Script::Arab);
    assert_eq!(convert_script("कम", Script::Guru), "ਕਮ");
    assert_eq!(convert_script("कम", Script::Telu), "కమ");
}

#[test]
fn long_vowel_option() {
    let single = RomanOptions {
        long_vowels: LongVowels::Single,
        ..Default::default()
    };
    assert_eq!(romanize("काम", Lang::Hi, &single), "kam");
    assert_eq!(c("काम", Lang::Hi), "kaam");
}

#[test]
fn lexicon_can_be_disabled() {
    let o = RomanOptions {
        lexicon: false,
        ..Default::default()
    };
    assert_ne!(romanize("नहीं", Lang::Hi, &o), "nahi");
    assert_eq!(c("नहीं", Lang::Hi), "nahi");
    assert!(lexicon_size(Lang::Hi) > 30);
}

#[test]
fn lang_codes_roundtrip() {
    for l in Lang::ALL {
        assert_eq!(Lang::from_code(l.code()), Some(l));
        assert!(l.roman_label().contains("Roman"));
    }
    assert_eq!(Lang::from_code("en"), None);
}

#[test]
fn gold_set_regression_floor() {
    let gold = include_str!("../../../../testdata/translit_gold.tsv");
    let r = eval::evaluate(gold);
    assert!(r.words > 200);
    // Floor guards regressions; the measured value is reported in ASR_QUALITY.md.
    assert!(
        r.word_accuracy() >= 0.70,
        "word accuracy {:.3}",
        r.word_accuracy()
    );
}
