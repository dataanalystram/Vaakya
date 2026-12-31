//! English loanwords inside Indic speech, spelled the English way in Roman
//! captions (code-mixed "Hinglish / Teluglish / Tanglish" style):
//! `वीडियो` / `వీడియో` / `வீடியோ` → `video`, not `vidiyo` / `veediyo`.
//!
//! How it matches. Every Brahmic block shares the ISCII layout, so a word in
//! any of the nine scripts is first mapped into Devanagari code points and
//! then "loosened" (nukta, vowel length of i/u, short/long e/o, final virama,
//! nasal+virama vs anusvara, Malayalam chillu, `ाइ`↔`ै`, `्या`↔`ै`…). The
//! lexicon (written in Devanagari, Hindi-style spellings, plus a few
//! script-specific spellings) is loosened the same way and looked up exactly
//! on the loose key. Tamil has no voiced/aspirated letters, so for Tamil both
//! sides are additionally folded to the unvoiced unaspirated consonant.
//! Dravidian enunciative endings (`బస్సు`, `ಬಸ್ಸು`) are tried with the final
//! `u` and the doubled consonant removed. A few inflection suffixes per
//! language are split off (`వీడియోలో` → `videolo`, `वीडियोज़` → `videos`).
//!
//! Words that are also everyday native words are left out on purpose (Hindi
//! `बस` "just/enough", `पास` "near", `सर` "head"), so the lexicon trades
//! recall for precision. Written for this project by the build agent (not
//! native-speaker validated); no third-party word list is bundled.

use super::{Lang, Script};
use std::collections::HashMap;
use std::sync::OnceLock;

/// English word → Devanagari spellings (Hindi-style; Telugu, Kannada,
/// Malayalam, Bengali… spellings are reached through the loose key).
const LEXICON: &[(&str, &[&str])] = &[
    // creator / social
    ("video", &["वीडियो", "विडियो", "वीडियोस"]),
    ("videos", &["वीडियोज़", "वीडियोज"]),
    ("channel", &["चैनल", "चानल", "चेनल", "छानेल", "चानेल"]),
    ("subscribe", &["सब्सक्राइब", "सबस्क्राइब", "सब्स्क्राइब"]),
    ("subscribers", &["सब्सक्राइबर्स", "सबस्क्राइबर्स"]),
    ("subscriber", &["सब्सक्राइबर"]),
    ("like", &["लाइक"]),
    ("likes", &["लाइक्स"]),
    ("share", &["शेयर"]),
    ("comment", &["कमेंट", "कॉमेंट", "कामेंट"]),
    ("comments", &["कमेंट्स", "कॉमेंट्स"]),
    ("link", &["लिंक"]),
    ("description", &["डिस्क्रिप्शन"]),
    ("icon", &["आइकन", "आइकॉन"]),
    ("button", &["बटन", "बटन्"]),
    ("notification", &["नोटिफिकेशन"]),
    ("views", &["व्यूज़", "व्यूज", "व्यूस"]),
    ("followers", &["फॉलोवर्स", "फालोवर्स", "फॉलोअर्स"]),
    ("follow", &["फॉलो", "फालो"]),
    ("reel", &["रील"]),
    ("reels", &["रील्स"]),
    ("vlog", &["व्लॉग", "व्लोग"]),
    ("blog", &["ब्लॉग", "ब्लोग"]),
    ("content", &["कंटेंट", "कॉन्टेंट"]),
    ("creator", &["क्रिएटर"]),
    ("post", &["पोस्ट"]),
    ("story", &["स्टोरी"]),
    ("live", &["लाइव"]),
    ("online", &["ऑनलाइन", "आनलाइन", "ओनलाइन"]),
    ("offline", &["ऑफलाइन", "आफलाइन"]),
    ("internet", &["इंटरनेट"]),
    ("app", &["ऐप", "एप", "ऍप", "याप"]),
    ("download", &["डाउनलोड"]),
    ("upload", &["अपलोड"]),
    ("update", &["अपडेट"]),
    ("tips", &["टिप्स"]),
    ("tricks", &["ट्रिक्स"]),
    ("trick", &["ट्रिक"]),
    ("hack", &["हैक"]),
    ("review", &["रिव्यू", "रिव्यु"]),
    ("unboxing", &["अनबॉक्सिंग"]),
    ("trending", &["ट्रेंडिंग"]),
    ("viral", &["वायरल"]),
    // devices / tech
    ("phone", &["फोन", "फ़ोन"]),
    ("mobile", &["मोबाइल"]),
    ("camera", &["कैमरा", "केमरा", "कॅमेरा", "कमेरा"]),
    ("photo", &["फोटो", "फ़ोटो"]),
    ("photos", &["फोटोज़", "फोटोस"]),
    ("laptop", &["लैपटॉप", "लैपटाप", "लेपटॉप"]),
    ("computer", &["कंप्यूटर", "कम्प्यूटर"]),
    ("battery", &["बैटरी", "बेटरी"]),
    ("charger", &["चार्जर"]),
    ("charging", &["चार्जिंग"]),
    ("screen", &["स्क्रीन"]),
    ("settings", &["सेटिंग्स", "सेटिंग्ज़"]),
    ("setting", &["सेटिंग"]),
    ("software", &["सॉफ्टवेयर", "साफ्टवेयर"]),
    ("data", &["डेटा", "डाटा"]),
    ("wifi", &["वाईफाई", "वाइफाइ", "वायफाय"]),
    ("model", &["मॉडल", "माडल"]),
    ("feature", &["फीचर"]),
    ("features", &["फीचर्स"]),
    ("design", &["डिज़ाइन", "डिजाइन"]),
    ("tv", &["टीवी"]),
    ("message", &["मैसेज", "मेसेज"]),
    ("recharge", &["रिचार्ज"]),
    ("password", &["पासवर्ड"]),
    // everyday English in Indian speech
    ("okay", &["ओके"]),
    ("sorry", &["सॉरी"]),
    ("thanks", &["थैंक्स", "थेंक्स"]),
    ("thank", &["थैंक", "थेंक"]),
    ("please", &["प्लीज़", "प्लीज"]),
    ("hello", &["हेलो", "हैलो", "हलो"]),
    ("bye", &["बाय"]),
    ("guys", &["गाइज़", "गाइज", "गायज"]),
    ("friends", &["फ्रेंड्स"]),
    ("friend", &["फ्रेंड"]),
    ("family", &["फैमिली", "फॅमिली", "फेमिली"]),
    ("actually", &["एक्चुअली", "ऐक्चुअली"]),
    ("basically", &["बेसिकली"]),
    ("literally", &["लिटरली"]),
    ("simple", &["सिंपल", "सिम्पल"]),
    ("super", &["सुपर"]),
    ("best", &["बेस्ट"]),
    ("different", &["डिफरेंट"]),
    ("important", &["इंपॉर्टेंट", "इम्पोर्टेंट"]),
    ("problem", &["प्रॉब्लम", "प्राब्लम", "प्रोब्लम", "प्रॉब्लेम"]),
    ("tension", &["टेंशन"]),
    ("idea", &["आइडिया", "आयडिया"]),
    ("plan", &["प्लान"]),
    ("start", &["स्टार्ट"]),
    ("finish", &["फिनिश"]),
    ("time", &["टाइम"]),
    ("chance", &["चांस"]),
    ("level", &["लेवल"]),
    ("point", &["पॉइंट", "पाइंट", "पॉइन्ट"]),
    ("number", &["नंबर", "नम्बर"]),
    ("list", &["लिस्ट"]),
    ("type", &["टाइप"]),
    ("free", &["फ्री"]),
    ("first", &["फर्स्ट"]),
    ("second", &["सेकंड", "सेकेंड"]),
    ("next", &["नेक्स्ट"]),
    ("last", &["लास्ट"]),
    ("same", &["सेम"]),
    ("weekend", &["वीकेंड"]),
    ("morning", &["मॉर्निंग"]),
    ("birthday", &["बर्थडे"]),
    ("party", &["पार्टी"]),
    ("gift", &["गिफ्ट"]),
    ("surprise", &["सरप्राइज़", "सरप्राइज"]),
    // work / study
    ("office", &["ऑफिस", "आफिस"]),
    ("college", &["कॉलेज", "कालेज"]),
    ("school", &["स्कूल"]),
    ("class", &["क्लास"]),
    ("exam", &["एग्ज़ाम", "एग्जाम"]),
    ("result", &["रिज़ल्ट", "रिजल्ट"]),
    ("job", &["जॉब", "जाब"]),
    ("salary", &["सैलरी", "सेलरी"]),
    ("interview", &["इंटरव्यू"]),
    ("company", &["कंपनी", "कम्पनी"]),
    ("manager", &["मैनेजर", "मेनेजर"]),
    ("meeting", &["मीटिंग"]),
    ("project", &["प्रोजेक्ट"]),
    ("engineer", &["इंजीनियर"]),
    ("doctor", &["डॉक्टर", "डाक्टर"]),
    ("hospital", &["हॉस्पिटल", "हास्पिटल"]),
    ("police", &["पुलिस"]),
    // money / shopping
    ("bank", &["बैंक", "बेंक"]),
    ("account", &["अकाउंट", "एकाउंट"]),
    ("card", &["कार्ड"]),
    ("cash", &["कैश", "केश"]),
    ("payment", &["पेमेंट"]),
    ("offer", &["ऑफर", "आफर"]),
    ("discount", &["डिस्काउंट"]),
    ("price", &["प्राइस"]),
    ("shopping", &["शॉपिंग", "शापिंग"]),
    ("order", &["ऑर्डर", "आर्डर"]),
    ("delivery", &["डिलीवरी", "डेलिवरी"]),
    ("product", &["प्रोडक्ट"]),
    ("quality", &["क्वालिटी"]),
    ("brand", &["ब्रांड"]),
    ("budget", &["बजट"]),
    // travel / city
    ("ticket", &["टिकट", "टिकेट"]),
    ("train", &["ट्रेन"]),
    ("car", &["कार"]),
    ("bike", &["बाइक"]),
    ("road", &["रोड"]),
    ("traffic", &["ट्रैफिक", "ट्रैफ़िक"]),
    ("hotel", &["होटल"]),
    ("room", &["रूम"]),
    ("flight", &["फ्लाइट"]),
    ("trip", &["ट्रिप"]),
    // food / lifestyle
    ("coffee", &["कॉफी"]),
    ("cake", &["केक"]),
    ("pizza", &["पिज़्ज़ा", "पिज्जा", "पिज़ा"]),
    ("chocolate", &["चॉकलेट", "चाकलेट"]),
    ("recipe", &["रेसिपी", "रेसिपि"]),
    ("kitchen", &["किचन"]),
    ("gym", &["जिम"]),
    ("workout", &["वर्कआउट"]),
    ("diet", &["डाइट"]),
    ("weight", &["वेट"]),
    ("dress", &["ड्रेस"]),
    ("shirt", &["शर्ट"]),
    ("style", &["स्टाइल"]),
    ("fashion", &["फैशन"]),
    ("makeup", &["मेकअप"]),
    ("skin", &["स्किन"]),
    ("hair", &["हेयर"]),
    ("cream", &["क्रीम"]),
    ("movie", &["मूवी"]),
    ("song", &["सॉन्ग", "सांग"]),
    ("music", &["म्यूज़िक", "म्यूजिक"]),
    ("cricket", &["क्रिकेट"]),
    ("match", &["मैच", "मेच"]),
    ("team", &["टीम"]),
    ("game", &["गेम"]),
    ("fan", &["फैन"]),
    ("fans", &["फैंस", "फैन्स"]),
];

/// Native spellings that the Devanagari → loose mapping does not reach
/// (written directly in the target script).
const EXTRA: &[(Lang, &str, &str)] = &[
    (Lang::Te, "ఓకే", "okay"),
    (Lang::Te, "బస్", "bus"),
    (Lang::Te, "బస్సు", "bus"),
    (Lang::Ta, "பஸ்", "bus"),
    (Lang::Ta, "பஸ்ஸு", "bus"),
    (Lang::Kn, "ಬಸ್", "bus"),
    (Lang::Ml, "ബസ്", "bus"),
    (Lang::Te, "సార్", "sir"),
    (Lang::Ta, "சார்", "sir"),
    (Lang::Kn, "ಸಾರ್", "sir"),
    (Lang::Ml, "സാർ", "sir"),
    (Lang::Ta, "போன்", "phone"),
    (Lang::Ta, "வீடியோ", "video"),
    (Lang::Ta, "சேனல்", "channel"),
    (Lang::Ta, "லைக்", "like"),
    (Lang::Ta, "ஷேர்", "share"),
    (Lang::Ta, "கமெண்ட்", "comment"),
    (Lang::Ta, "பேங்க்", "bank"),
    (Lang::Ta, "ஆப்", "app"),
    (Lang::Te, "ఆప్", "app"),
    (Lang::Bn, "ভিডিও", "video"),
];

/// Inflection endings split off after a loanword stem: (native ending in the
/// language's script, Roman text to append). Longest first.
fn suffixes(lang: Lang) -> &'static [(&'static str, &'static str)] {
    match lang {
        Lang::Hi | Lang::Ne => &[("ज़", "s"), ("ज", "s"), ("्स", "s"), ("ों", "on"), ("ओं", "on")],
        Lang::Mr => &[
            ("ज़", "s"),
            ("ज", "s"),
            ("्स", "s"),
            ("मध्ये", "madhye"),
            ("ला", "la"),
            ("ची", "chi"),
            ("चा", "cha"),
            ("चे", "che"),
        ],
        Lang::Te => &[
            ("లలో", "lalo"),
            ("లను", "lanu"),
            ("లకు", "laku"),
            ("లో", "lo"),
            ("ని", "ni"),
            ("ను", "nu"),
            ("కి", "ki"),
            ("కు", "ku"),
            ("తో", "tho"),
            ("లు", "lu"),
            ("గా", "ga"),
        ],
        Lang::Ta => &[
            ("வை", "vai"),
            ("வில்", "vil"),
            ("வுக்கு", "vukku"),
            ("க்கு", "kku"),
            ("ல", "la"),
            ("ஐ", "ai"),
            ("யை", "yai"),
            ("கள்", "kal"),
        ],
        Lang::Kn => &[
            ("ನಲ್ಲಿ", "nalli"),
            ("ಗೆ", "ge"),
            ("ನ್ನು", "nnu"),
            ("ಗಳು", "galu"),
        ],
        Lang::Ml => &[("യിൽ", "yil"), ("ിൽ", "il"), ("കൾ", "kal"), ("ക്ക്", "kku")],
        Lang::Bn => &[("তে", "te"), ("টা", "ta"), ("গুলো", "gulo"), ("র", "r")],
        _ => &[],
    }
}

/// Maps any Brahmic letter to the Devanagari code point at the same offset.
fn to_deva(c: char) -> char {
    match Script::of_char(c).block_base() {
        Some(b) if b != 0x0900 => char::from_u32(0x0900 + (c as u32 - b)).unwrap_or(c),
        _ => c,
    }
}

const VIRAMA: char = '\u{094D}';

fn is_nasal(c: char) -> bool {
    matches!(c, 'ङ' | 'ञ' | 'ण' | 'न' | 'म')
}

/// The loose matching key of a word (in any Brahmic script).
pub(crate) fn loose(word: &str, tamil_fold: bool) -> String {
    let mut v: Vec<char> = Vec::with_capacity(word.len());
    for c in word.chars() {
        // Malayalam chillu letters → consonant + virama, already loosened
        // (ण→न, ळ→ल) because they skip the per-letter mapping below.
        let expanded: &[char] = match c {
            '\u{0D7A}' => &['न', VIRAMA],
            '\u{0D7B}' => &['न', VIRAMA],
            '\u{0D7C}' => &['र', VIRAMA],
            '\u{0D7D}' => &['ल', VIRAMA],
            '\u{0D7E}' => &['ल', VIRAMA],
            _ => &[],
        };
        if !expanded.is_empty() {
            v.extend_from_slice(expanded);
            continue;
        }
        let d = to_deva(c);
        let d = match d {
            '\u{200C}' | '\u{200D}' | '\u{093C}' => continue, // ZWNJ, ZWJ, nukta
            '\u{0958}' => 'क',
            '\u{0959}' => 'ख',
            '\u{095A}' => 'ग',
            '\u{095B}' => 'ज',
            '\u{095C}' => 'ड',
            '\u{095D}' => 'ढ',
            '\u{095E}' => 'फ',
            '\u{095F}' => 'य',
            'ी' => 'ि',
            'ू' => 'ु',
            'ई' => 'इ',
            'ऊ' => 'उ',
            'ॆ' => 'े',
            'ॊ' => 'ो',
            'ऎ' => 'ए',
            'ऒ' => 'ओ',
            'ॅ' => 'े',
            'ॉ' => 'ो',
            'ऍ' => 'ए',
            'ऑ' => 'ओ',
            'ँ' => 'ं',
            'ण' => 'न',
            'ऩ' => 'न',
            'ष' => 'श',
            'ऱ' => 'र',
            'ळ' | 'ऴ' => 'ल',
            x => x,
        };
        let d = if tamil_fold {
            match d {
                'ख' | 'ग' | 'घ' => 'क',
                'छ' => 'च',
                'झ' => 'ज',
                'ठ' | 'ड' | 'ढ' => 'ट',
                'थ' | 'द' | 'ध' => 'त',
                'फ' | 'ब' | 'भ' => 'प',
                x => x,
            }
        } else {
            d
        };
        v.push(d);
    }
    // nasal + virama before a consonant → anusvara
    let mut w: Vec<char> = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if is_nasal(v[i]) && v.get(i + 1) == Some(&VIRAMA) && i + 2 < v.len() {
            w.push('ं');
            i += 2;
            continue;
        }
        w.push(v[i]);
        i += 1;
    }
    let mut s: String = w.into_iter().collect();
    // ai / au written as aa+i / aa+u (Hindi) vs the vowel sign (Telugu,
    // Kannada…); English "a" as "ya-aa" (Telugu బ్యాంక్) vs "ai" (बैंक).
    for (a, b) in [
        ("ायि", "ै"),
        ("ाइ", "ै"),
        ("ाउ", "ौ"),
        ("्या", "ै"),
        ("ाय", "ै"),
        ("ै", "े"),
        ("ौ", "ो"),
        ("ऐ", "ए"),
        ("औ", "ओ"),
    ] {
        s = s.replace(a, b);
    }
    // Explicit virama vs inherent-vowel spellings of consonant clusters
    // (सब्स्क्राइब vs सब्सक्राइब, Tamil pulli everywhere): drop every virama.
    s.retain(|c| c != VIRAMA);
    s
}

struct Tables {
    /// loose key → English, per "fold" flavour (plain, tamil).
    plain: HashMap<String, &'static str>,
    tamil: HashMap<String, &'static str>,
    /// script-specific spellings: (lang, loose key) → English.
    extra: HashMap<(Lang, String), &'static str>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut plain = HashMap::new();
        let mut tamil = HashMap::new();
        for (en, spellings) in LEXICON {
            for sp in *spellings {
                plain.entry(loose(sp, false)).or_insert(*en);
                tamil.entry(loose(sp, true)).or_insert(*en);
            }
        }
        let extra = EXTRA
            .iter()
            .map(|(l, sp, en)| ((*l, loose(sp, *l == Lang::Ta)), *en))
            .collect();
        Tables {
            plain,
            tamil,
            extra,
        }
    })
}

fn dravidian(lang: Lang) -> bool {
    matches!(lang, Lang::Te | Lang::Ta | Lang::Kn | Lang::Ml)
}

fn lookup_stem(word: &str, lang: Lang) -> Option<&'static str> {
    let t = tables();
    let ta = lang == Lang::Ta;
    let key = loose(word, ta);
    if key.chars().count() < 2 {
        return None;
    }
    let map = if ta { &t.tamil } else { &t.plain };
    let hit = |k: &str| {
        t.extra
            .get(&(lang, k.to_string()))
            .or_else(|| map.get(k))
            .copied()
    };
    if let Some(e) = hit(&key) {
        return Some(e);
    }
    if dravidian(lang) && key.ends_with('ु') {
        // enunciative final u: బస్సు → बससु → बसस → बस
        let k: Vec<char> = key.chars().take(key.chars().count() - 1).collect();
        let n = k.len();
        if n >= 2 && k[n - 1] == k[n - 2] {
            let k2: String = k[..n - 1].iter().collect();
            if let Some(e) = hit(&k2) {
                return Some(e);
            }
        }
        let k1: String = k.iter().collect();
        if let Some(e) = hit(&k1) {
            return Some(e);
        }
    }
    None
}

/// Words that would match a loanword but are common native words.
fn is_native_homograph(word: &str, lang: Lang) -> bool {
    match lang {
        Lang::Hi | Lang::Mr | Lang::Ne => {
            matches!(
                word,
                "बस" | "पास"
                    | "सर"
                    | "कम"
                    | "काफी"
                    | "काफ़ी"
                    | "शेर"
                    | "ब्याज"
                    | "ब्याज़"
            )
        }
        _ => false,
    }
}

/// Code-mixed lexicon mined from human tags in IndicVoices train transcripts (ai4bharat/IndicVoices, CC BY 4.0):
/// native spelling -> English spelling, with the share of the word's occurrences annotators tagged as English.
/// Built by scripts/cm_build_lexicon.py; evaluated on the held-out IndicVoices valid split (reports/CODEMIX_EVAL.md).
static MINED_HI: &str = include_str!("mined/hi.tsv");
static MINED_TE: &str = include_str!("mined/te.tsv");
/// Frequent words annotators (almost) never tagged as English: they veto loose matches of the hand lexicon.
static NATIVE_HI: &str = include_str!("mined/hi_native.txt");
static NATIVE_TE: &str = include_str!("mined/te_native.txt");

fn is_frequent_native(word: &str, lang: Lang) -> bool {
    static HI: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    static TE: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    let (cell, src) = match lang {
        Lang::Hi => (&HI, NATIVE_HI),
        Lang::Te => (&TE, NATIVE_TE),
        _ => return false,
    };
    let set = cell.get_or_init(|| src.lines().filter(|l| !l.starts_with('#')).collect());
    let key: String = word
        .chars()
        .filter(|c| !matches!(c, '\u{200c}' | '\u{200d}'))
        .collect();
    set.contains(key.as_str())
}

fn mined_table(lang: Lang) -> Option<&'static HashMap<&'static str, (&'static str, f32)>> {
    static HI: OnceLock<HashMap<&'static str, (&'static str, f32)>> = OnceLock::new();
    static TE: OnceLock<HashMap<&'static str, (&'static str, f32)>> = OnceLock::new();
    let (cell, src) = match lang {
        Lang::Hi => (&HI, MINED_HI),
        Lang::Te => (&TE, MINED_TE),
        _ => return None,
    };
    Some(cell.get_or_init(|| {
        src.lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let mut f = l.split('\t');
                let (w, e, t) = (f.next()?, f.next()?, f.next()?.parse().ok()?);
                Some((w, (e, t)))
            })
            .collect()
    }))
}

/// Mined English spelling for `word` (exact native spelling, zero-width joiners ignored).
fn mined(word: &str, lang: Lang) -> Option<(String, f32)> {
    let t = mined_table(lang)?;
    let key: String = word
        .chars()
        .filter(|c| !matches!(c, '\u{200c}' | '\u{200d}'))
        .collect();
    let (e, share) = t.get(key.as_str())?;
    // spelled-out letters (सी टी वी, ఏ బి సి) read best as capitals: C T V
    let e = if e.len() == 1 {
        e.to_ascii_uppercase()
    } else {
        e.to_string()
    };
    Some((e, *share))
}

/// Names and global terms spoken in the native script (Greenland ↔ గ్రీన్‌లాండ్, Chromecast ↔ క్రోమ్‌కాస్ట్),
/// from Wikipedia interlanguage links (Wikidata, CC0), filtered by scripts/names_build.py: phonetic match
/// with Vaakya's own romanization (>= 0.85), page in >= 40 Wikipedias, IndicVoices native-word vetoes.
static NAMES_HI: &str = include_str!("mined/names_hi.tsv");
static NAMES_TE: &str = include_str!("mined/names_te.tsv");

fn names(word: &str, lang: Lang) -> Option<&'static str> {
    static HI: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static TE: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let (cell, src) = match lang {
        Lang::Hi => (&HI, NAMES_HI),
        Lang::Te => (&TE, NAMES_TE),
        _ => return None,
    };
    let t = cell.get_or_init(|| {
        src.lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once('\t'))
            .collect()
    });
    let key: String = word
        .chars()
        .filter(|c| !matches!(c, '\u{200c}' | '\u{200d}'))
        .collect();
    t.get(key.as_str()).copied()
}

/// Number of name entries for a language (0 when none ship).
#[cfg(test)]
pub(crate) fn names_size(lang: Lang) -> usize {
    names("", lang);
    match lang {
        Lang::Hi => NAMES_HI.lines().filter(|l| !l.starts_with('#')).count(),
        Lang::Te => NAMES_TE.lines().filter(|l| !l.starts_with('#')).count(),
        _ => 0,
    }
}

/// Number of mined code-mixed entries for a language (0 when none ship).
pub fn mined_lexicon_size(lang: Lang) -> usize {
    mined_table(lang).map_or(0, |t| t.len())
}

/// English spelling for a native-script word that is an English loanword
/// (with an optional inflection ending romanized by `romanize_suffix`), or
/// None. `word` must be a single word in the language's native script.
pub(crate) fn english_for(
    word: &str,
    lang: Lang,
    romanize_suffix: impl Fn(&str) -> String,
) -> Option<String> {
    if matches!(lang, Lang::Ur | Lang::Sd) {
        return None;
    }
    // Mined data wins, except over a hand-listed native homograph unless annotators tagged it English >= 90 % of
    // the time (सर is "sir" 96 % of the time in IndicVoices; बस "just" never reaches the mined list).
    if let Some((e, share)) = mined(word, lang) {
        if share >= 0.9 || !is_native_homograph(word, lang) {
            return Some(e);
        }
    }
    if is_native_homograph(word, lang) || is_frequent_native(word, lang) {
        return None;
    }
    if let Some(e) = lookup_stem(word, lang) {
        return Some(e.to_string());
    }
    if let Some(e) = names(word, lang) {
        return Some(e.to_string());
    }
    for (suf, roman) in suffixes(lang) {
        if let Some(stem) = word.strip_suffix(suf) {
            if stem.chars().count() < 3
                || is_native_homograph(stem, lang)
                || is_frequent_native(stem, lang)
            {
                continue;
            }
            let e = lookup_stem(stem, lang)
                .map(str::to_string)
                .or_else(|| {
                    mined(stem, lang)
                        .filter(|(e, s)| *s >= 0.8 && e.len() > 1)
                        .map(|(e, _)| e)
                })
                .or_else(|| names(stem, lang).map(str::to_string));
            if let Some(e) = e {
                let tail = if roman.is_empty() {
                    romanize_suffix(suf)
                } else {
                    roman.to_string()
                };
                // "videos" + "s" → "videos"
                if tail == "s" && e.ends_with('s') {
                    return Some(e.to_string());
                }
                return Some(format!("{e}{tail}"));
            }
        }
    }
    None
}

/// Number of English words in the lexicon (for reporting).
pub fn english_lexicon_size() -> usize {
    LEXICON.len()
}

#[cfg(test)]
mod tests {
    use super::super::{romanize, Lang, RomanOptions};

    fn r(t: &str, l: Lang) -> String {
        romanize(t, l, &RomanOptions::default())
    }

    #[test]
    fn english_loanwords_come_out_in_english_spelling() {
        assert_eq!(r("वीडियो", Lang::Hi), "video");
        assert_eq!(r("फ़ोन", Lang::Hi), "phone");
        assert_eq!(
            r("चैनल को सब्सक्राइब करो", Lang::Hi),
            "channel ko subscribe karo"
        );
        assert_eq!(r("వీడియో", Lang::Te), "video");
        assert_eq!(r("ఫోన్", Lang::Te), "phone");
        assert_eq!(r("సబ్‌స్క్రైబ్", Lang::Te), "subscribe");
        assert_eq!(r("ఛానెల్", Lang::Te), "channel");
        assert_eq!(r("లైక్", Lang::Te), "like");
        assert_eq!(r("బ్యాంక్", Lang::Te), "bank");
        assert_eq!(r("వీడియో", Lang::Te), "video");
        assert_eq!(r("வீடியோ", Lang::Ta), "video");
        assert_eq!(r("போன்", Lang::Ta), "phone");
        assert_eq!(r("கமெண்ட்", Lang::Ta), "comment");
        assert_eq!(r("ಫೋನ್", Lang::Kn), "phone");
        assert_eq!(r("ഫോൺ", Lang::Ml), "phone");
        assert_eq!(r("ফোন", Lang::Bn), "phone");
        assert_eq!(r("मोबाइल", Lang::Mr), "mobile");
    }

    #[test]
    fn inflected_and_enunciative_forms() {
        assert_eq!(r("వీడియోలో", Lang::Te), "videolo");
        assert_eq!(r("బస్సు", Lang::Te), "bus");
        assert_eq!(r("वीडियोज़", Lang::Hi), "videos");
        assert_eq!(r("வீடியோவை", Lang::Ta), "videovai");
        assert_eq!(r("ಫೋನ್ಗೆ", Lang::Kn), "phonege");
    }

    #[test]
    fn global_names_keep_their_english_spelling() {
        assert_eq!(r("గ్రీన్‌లాండ్", Lang::Te), "Greenland");
        assert_eq!(r("ग्रीनलैंड", Lang::Hi), "Greenland");
        assert!(super::names_size(Lang::Hi) > 1000 && super::names_size(Lang::Te) > 1000);
        // native words with a film/song article are not in the table
        assert_eq!(super::names("अंजाम", Lang::Hi), None);
        assert_eq!(super::names("आई", Lang::Hi), None);
    }

    #[test]
    fn native_homographs_and_native_words_are_untouched() {
        let off = RomanOptions {
            english_loanwords: false,
            ..Default::default()
        };
        // बस = "just/enough", पास = "near", सारी = "all": never English. (सर is "sir" in 96 % of its IndicVoices
        // occurrences, so the mined lexicon now spells it "sir"; see mined_tests.)
        for w in ["बस", "पास", "सारी", "काफी", "फूल", "क्या", "नमस्ते", "ब्याज़"]
        {
            assert_eq!(r(w, Lang::Hi), romanize(w, Lang::Hi, &off), "{w}");
        }
        // లేక "or" / లేవు "are not" loosely look like "like" / "live"; the frequent-native veto keeps them native
        for w in ["నేను", "ఏం", "చేస్తున్నావ్", "లేక", "లేవు", "ఎన్ని"]
        {
            assert_eq!(r(w, Lang::Te), romanize(w, Lang::Te, &off), "{w}");
        }
        for w in ["நான்", "வீட்டுக்கு", "போறேன்"] {
            assert_eq!(r(w, Lang::Ta), romanize(w, Lang::Ta, &off), "{w}");
        }
    }

    #[test]
    fn can_be_switched_off() {
        let off = RomanOptions {
            english_loanwords: false,
            ..Default::default()
        };
        assert_ne!(romanize("వీడియో", Lang::Te, &off), "video");
        assert!(super::english_lexicon_size() > 150);
    }
}

#[cfg(test)]
mod mined_tests {
    use super::super::{romanize, Lang, RomanOptions};

    fn r(s: &str, l: Lang) -> String {
        romanize(s, l, &RomanOptions::default())
    }

    #[test]
    fn mined_code_mixed_words_spell_english() {
        assert!(super::mined_lexicon_size(Lang::Hi) > 5000);
        assert!(super::mined_lexicon_size(Lang::Te) > 5000);
        assert_eq!(r("सर", Lang::Hi), "sir");
        assert_eq!(r("मैम", Lang::Hi), "ma'am");
        assert_eq!(r("मोबाइल", Lang::Hi), "mobile");
        assert_eq!(r("మేడం", Lang::Te), "madam");
        assert_eq!(r("వన్", Lang::Te), "one");
        assert_eq!(r("సార్", Lang::Te), "sir");
    }

    #[test]
    fn native_words_stay_native() {
        assert_ne!(r("बस", Lang::Hi), "bus");
        assert_ne!(r("पास", Lang::Hi), "pass");
        assert_eq!(r("నేను", Lang::Te), r("నేను", Lang::Te)); // smoke: no panic on plain Telugu
        assert!(!r("नमस्ते दोस्तों", Lang::Hi).contains("sir"));
    }
}
