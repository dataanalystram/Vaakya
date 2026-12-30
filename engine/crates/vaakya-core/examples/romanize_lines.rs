//! romanize_lines <lang> [--no-loanwords]  : stdin lines (native script) -> stdout lines (Roman, colloquial).
use std::io::{BufRead, Write};
use vaakya_core::translit::{romanize, RomanOptions};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lang = vaakya_core::translit::Lang::from_code(&a[1]).expect("lang");
    let mut opts = RomanOptions::default();
    if a.iter().any(|x| x == "--no-loanwords") {
        opts.english_loanwords = false;
    }
    let out = std::io::stdout();
    let mut o = out.lock();
    for l in std::io::stdin().lock().lines() {
        writeln!(o, "{}", romanize(&l.unwrap(), lang, &opts)).unwrap();
    }
}
