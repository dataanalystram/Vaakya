#!/usr/bin/env python3
"""OFFLINE cross-check (not shipped): compare Vaakya's strict ISO layer with the
independent `indic_transliteration` package (MIT) on the gold sentences."""
import json, subprocess, pathlib, unicodedata
import jiwer
from indic_transliteration import sanscript as s

ROOT = pathlib.Path(__file__).resolve().parent.parent
CLI = "/workspace/.cargo-target/vaakya/release/vaakya"
SCHEME = {"hi": "devanagari", "mr": "devanagari", "bn": "bengali", "pa": "gurmukhi", "gu": "gujarati",
          "or": "oriya", "ta": "tamil", "te": "telugu", "kn": "kannada", "ml": "malayalam"}
per, rows = {}, []
for line in (ROOT / "engine/testdata/translit_gold.tsv").read_text().splitlines():
    if not line or line.startswith("#"): continue
    lang, native, _ = line.split("\t")
    if lang not in SCHEME: continue
    ours = subprocess.run([CLI, "romanize", lang, "--iso", native], capture_output=True, text=True).stdout.strip()
    ref = s.transliterate(native, SCHEME[lang], s.ISO)
    n = lambda x: unicodedata.normalize("NFC", x)
    cer = jiwer.cer(n(ref), n(ours))
    per.setdefault(lang, []).append(cer)
    rows.append({"lang": lang, "native": native, "ours": ours, "indic_transliteration": ref, "cer": round(cer, 3)})
summary = {l: round(sum(v) / len(v), 4) for l, v in per.items()}
allv = [c for v in per.values() for c in v]
out = {"mean_cer_by_lang": summary, "mean_cer_all": round(sum(allv) / len(allv), 4), "n": len(allv), "rows": rows}
(ROOT / "reports/data/iso_crosscheck.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
print(json.dumps({k: out[k] for k in ("mean_cer_by_lang", "mean_cer_all", "n")}, ensure_ascii=False))
for r in rows:
    if r["cer"] > 0: print(r["lang"], r["native"], "|", r["ours"], "|", r["indic_transliteration"])
