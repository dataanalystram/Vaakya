//! Small hand-written lexicon of very frequent words whose everyday Roman
//! spelling does not follow from rules (e.g. नहीं -> "nahi", not "naheen").
//! Written for this project; no third-party word list is bundled.

use super::Lang;

const HI: &[(&str, &str)] = &[
    ("है", "hai"),
    ("हैं", "hain"),
    ("में", "mein"),
    ("मैं", "main"),
    ("नहीं", "nahi"),
    ("नही", "nahi"),
    ("क्यों", "kyun"),
    ("क्यूँ", "kyun"),
    ("हूँ", "hoon"),
    ("हूं", "hoon"),
    ("यह", "yeh"),
    ("वह", "woh"),
    ("वो", "wo"),
    ("कुछ", "kuch"),
    ("अच्छा", "accha"),
    ("ठीक", "theek"),
    ("और", "aur"),
    ("तो", "toh"),
    ("पहले", "pehle"),
    ("कहाँ", "kahan"),
    ("कहां", "kahan"),
    ("यहाँ", "yahan"),
    ("यहां", "yahan"),
    ("वहाँ", "wahan"),
    ("वहां", "wahan"),
    ("हाँ", "haan"),
    ("हां", "haan"),
    ("वाला", "wala"),
    ("वाली", "wali"),
    ("वाले", "wale"),
    ("ज़्यादा", "zyada"),
    ("ज्यादा", "zyada"),
    ("बहुत", "bahut"),
    ("मुझे", "mujhe"),
    ("तुम्हें", "tumhe"),
    ("उन्हें", "unhe"),
    ("भैया", "bhaiya"),
    ("कैसे", "kaise"),
    ("ऐसे", "aise"),
    ("वैसे", "waise"),
    ("जैसे", "jaise"),
    ("गए", "gaye"),
    ("गई", "gayi"),
    ("आए", "aaye"),
    ("आई", "aayi"),
    ("हम", "hum"),
];

const MR: &[(&str, &str)] = &[
    ("आहे", "aahe"),
    ("आहेत", "aahet"),
    ("नाही", "nahi"),
    ("काय", "kay"),
    ("म्हणजे", "mhanje"),
];

const PA: &[(&str, &str)] = &[("ਹੈ", "hai"), ("ਹਨ", "han"), ("ਨਹੀਂ", "nahi"), ("ਕੀ", "ki")];

const GU: &[(&str, &str)] = &[("છે", "che"), ("નથી", "nathi"), ("શું", "shu")];

const BN: &[(&str, &str)] = &[("কী", "ki"), ("কি", "ki"), ("না", "na"), ("হ্যাঁ", "hya")];

const TE: &[(&str, &str)] = &[("ఏంటి", "enti"), ("ఏం", "em")];

const UR: &[(&str, &str)] = &[
    ("ہے", "hai"),
    ("ہیں", "hain"),
    ("میں", "main"),
    ("نہیں", "nahi"),
    ("کیا", "kya"),
    ("کیوں", "kyun"),
    ("ہوں", "hoon"),
    ("یہ", "yeh"),
    ("وہ", "woh"),
    ("کچھ", "kuch"),
    ("اور", "aur"),
    ("تو", "toh"),
    ("کے", "ke"),
    ("کی", "ki"),
    ("کا", "ka"),
    ("سے", "se"),
    ("کو", "ko"),
    ("پر", "par"),
    ("بھی", "bhi"),
    ("ہم", "hum"),
    ("تم", "tum"),
    ("آپ", "aap"),
    ("ہو", "ho"),
    ("تھا", "tha"),
    ("تھی", "thi"),
    ("بہت", "bahut"),
    ("اچھا", "accha"),
    ("ٹھیک", "theek"),
    ("مجھے", "mujhe"),
    ("ہاں", "haan"),
    ("نے", "ne"),
    ("رہے", "rahe"),
    ("رہا", "raha"),
    ("رہی", "rahi"),
    ("کر", "kar"),
    ("لیکن", "lekin"),
    ("اب", "ab"),
    ("سب", "sab"),
    ("ایک", "ek"),
    ("حال", "haal"),
    ("شکریہ", "shukriya"),
    ("جی", "ji"),
    ("کیسے", "kaise"),
    ("ایسے", "aise"),
    ("ویسے", "waise"),
    ("جیسے", "jaise"),
];

/// Exact-match lookup of a whole word.
pub(crate) fn lookup(lang: Lang, word: &str) -> Option<&'static str> {
    let table: &[(&str, &str)] = match lang {
        Lang::Hi | Lang::Ne => HI,
        Lang::Mr => MR,
        Lang::Pa => PA,
        Lang::Gu => GU,
        Lang::Bn | Lang::As => BN,
        Lang::Te => TE,
        Lang::Ur | Lang::Sd => UR,
        _ => &[],
    };
    table.iter().find(|(k, _)| *k == word).map(|(_, v)| *v)
}

/// Lexicon size per language (for reporting).
pub fn size(lang: Lang) -> usize {
    match lang {
        Lang::Hi | Lang::Ne => HI.len(),
        Lang::Mr => MR.len(),
        Lang::Pa => PA.len(),
        Lang::Gu => GU.len(),
        Lang::Bn | Lang::As => BN.len(),
        Lang::Te => TE.len(),
        Lang::Ur | Lang::Sd => UR.len(),
        _ => 0,
    }
}
