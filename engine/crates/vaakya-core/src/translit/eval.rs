//! Gold-set evaluation for colloquial romanization (used by the CLI and a
//! regression test). Gold file: TSV `lang<TAB>native<TAB>expected`, `#` comments.

use super::{romanize, Lang, RomanOptions};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone, Serialize)]
pub struct LangScore {
    pub sentences: usize,
    pub sentences_exact: usize,
    pub words: usize,
    pub words_exact: usize,
    /// Word accuracy with the common-word lexicon switched off (rules only).
    pub words_exact_rules_only: usize,
    pub misses: Vec<(String, String, String)>,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct EvalReport {
    pub per_lang: BTreeMap<String, LangScore>,
    pub words: usize,
    pub words_exact: usize,
    pub words_exact_rules_only: usize,
    pub sentences: usize,
    pub sentences_exact: usize,
}

impl EvalReport {
    pub fn word_accuracy(&self) -> f64 {
        self.words_exact as f64 / self.words.max(1) as f64
    }
}

fn clean(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect()
}

pub fn evaluate(gold_tsv: &str) -> EvalReport {
    let mut r = EvalReport::default();
    let with_lex = RomanOptions::default();
    let no_lex = RomanOptions {
        lexicon: false,
        ..Default::default()
    };
    for line in gold_tsv.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }
        let Some(lang) = Lang::from_code(cols[0]) else {
            continue;
        };
        let got = clean(&romanize(cols[1], lang, &with_lex));
        let got_rules = clean(&romanize(cols[1], lang, &no_lex));
        let exp = clean(cols[2]);
        let s = r.per_lang.entry(cols[0].to_string()).or_default();
        s.sentences += 1;
        if got == exp {
            s.sentences_exact += 1;
        }
        let (gw, rw, ew): (Vec<&str>, Vec<&str>, Vec<&str>) = (
            got.split_whitespace().collect(),
            got_rules.split_whitespace().collect(),
            exp.split_whitespace().collect(),
        );
        for (k, e) in ew.iter().enumerate() {
            s.words += 1;
            if gw.get(k) == Some(e) {
                s.words_exact += 1;
            } else {
                let native = cols[1].split_whitespace().nth(k).unwrap_or("").to_string();
                s.misses
                    .push((native, gw.get(k).unwrap_or(&"").to_string(), e.to_string()));
            }
            if rw.get(k) == Some(e) {
                s.words_exact_rules_only += 1;
            }
        }
    }
    for s in r.per_lang.values() {
        r.words += s.words;
        r.words_exact += s.words_exact;
        r.words_exact_rules_only += s.words_exact_rules_only;
        r.sentences += s.sentences;
        r.sentences_exact += s.sentences_exact;
    }
    r
}
