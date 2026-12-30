#!/usr/bin/env python3
"""OFFLINE (not shipped): builds per-language LM corpora for the CTC beam search from
FLEURS *train* transcripts (google/fleurs, CC-BY-4.0). Every sentence whose FLoRes id
also appears in the FLEURS dev or test split is dropped, so the LM never sees an
evaluation sentence. Output: models/lm/<lang>.txt (one normalised sentence per line).
Usage: build_lm_corpus.py hi_in bn_in ..."""
import sys, urllib.request, pathlib, re, unicodedata, json
ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://huggingface.co/datasets/google/fleurs/resolve/main/data"
out = ROOT / "models/lm"; out.mkdir(parents=True, exist_ok=True)
stats = {}
for cfg in sys.argv[1:]:
    lang = cfg.split("_")[0]
    get = lambda split: [l.split("\t") for l in urllib.request.urlopen(f"{B}/{cfg}/{split}.tsv").read().decode().splitlines()]
    held = {p[0] for sp in ("dev", "test") for p in get(sp)}
    seen, lines = set(), []
    for p in get("train"):
        if p[0] in held or p[0] in seen:
            continue
        seen.add(p[0])
        lines.append(unicodedata.normalize("NFC", p[2]))
    (out / f"{lang}.txt").write_text("\n".join(lines) + "\n")
    stats[lang] = {"sentences": len(lines), "held_out_ids": len(held)}
    print(cfg, stats[lang], file=sys.stderr)
(out / "SOURCE.md").write_text("Per-language LM corpora = FLEURS train transcripts (google/fleurs, CC-BY-4.0),\n"
  "minus any FLoRes sentence id present in FLEURS dev/test. Built by scripts/build_lm_corpus.py.\n"
  + json.dumps(stats, ensure_ascii=False) + "\n")
