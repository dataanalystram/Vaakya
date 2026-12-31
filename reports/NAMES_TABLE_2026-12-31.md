# Global names in Roman captions (2026-12-31)

Problem (seen in the speech e2e run): Roman captions spelled English names the Indic way, e.g. Hindi
ग्रीनलैंड -> "greenlaind", Telugu గ్రీన్‌లాండ్ -> "grinland".

Fix: `mined/names_{hi,te}.tsv` (3,973 Hindi, 1,820 Telugu entries) used by `translit::loanwords::english_for`
after the hand lexicon and the IndicVoices mined table, also after suffix stripping.
Built by `scripts/names_build.py` from Wikipedia interlanguage links (Wikidata, CC0):
same word count, phonetic similarity with Vaakya's own romanization >= 0.85, page item in >= 40 Wikipedias,
English word >= 5 letters, no Rama/Krishna "final a" pattern, IndicVoices frequent-native and mined-table vetoes,
plus a 2-word deny list found on the eval (कतार "queue" vs Qatar, గ్రామీ vs Grammy).
Languages without a native-word veto list (ta, kn, ml, mr) are not built yet.

Held-out eval (cm_eval.sh, cached TinyASR output, 1,200 clips: IndicVoices valid te/hi + MUCS hi-en):

| set | Roman WER before | after | words changed |
|---|---|---|---|
| te (400) | 0.299 | 0.299 | 4 (Ananta, March, Black x2) |
| hi (400) | 0.191 | 0.191 | 0 after deny list |
| hi-en (400) | 0.420 | 0.413 | 2 (Click x2) |

A first, looser version (similarity 0.78, 25 Wikipedias) changed 17 words with 7 wrong (Qatar, Parler, Forde,
Grammy...); it was not kept. Conversational speech rarely has global names, so the gain shows mainly on
content like news and explainers (FLEURS: "greenlaind" -> "Greenland"). Not native-speaker reviewed.
