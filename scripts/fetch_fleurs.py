#!/usr/bin/env python3
"""OFFLINE (not shipped): stream the first N utterances of FLEURS test split for
some languages (google/fleurs, CC-BY-4.0, real human read speech) into
reports/data/fleurs/<lang>/ as 16 kHz wav + refs.json. Usage: fetch_fleurs.py hi_in:10 bn_in:5 ..
An optional 4th field names the output dir: en_us:5:test:fleurs_world.
An optional third field picks the split: hi_in:10:dev → reports/data/fleurs_dev/ + refs.json there
(dev clips are used only to tune decoder weights, never for the reported numbers)."""
import sys, tarfile, urllib.request, json, pathlib, subprocess, csv, io
ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://huggingface.co/datasets/google/fleurs/resolve/main/data"
out_refs = {}
for arg in sys.argv[1:]:
    parts = arg.split(":"); cfg, n = parts[0], int(parts[1]); split = parts[2] if len(parts) > 2 else "test"
    lang = {"cmn": "zh"}.get(cfg.split("_")[0], cfg.split("_")[0])  # whisper/ISO-639-1 code
    # optional 4th field: output dir name under reports/data (e.g. fleurs_world for non-Indic languages)
    sub = parts[3] if len(parts) > 3 else ("fleurs" if split == "test" else f"fleurs_{split}")
    base = ROOT / "reports/data" / sub
    d = base / lang; d.mkdir(parents=True, exist_ok=True)
    tsv = urllib.request.urlopen(f"{B}/{cfg}/{split}.tsv").read().decode()
    rows = {}
    for line in tsv.splitlines():
        p = line.split("\t")
        rows[p[1]] = {"id": p[0], "raw": p[2], "norm": p[3], "gender": p[6] if len(p) > 6 else ""}
    got = 0; seen_ids = set()
    with urllib.request.urlopen(f"{B}/{cfg}/audio/{split}.tar.gz") as r, tarfile.open(fileobj=r, mode="r|gz") as tf:
        for m in tf:
            if not m.isfile(): continue
            name = pathlib.Path(m.name).name
            if name not in rows or rows[name]["id"] in seen_ids: continue  # one recording per sentence
            seen_ids.add(rows[name]["id"])
            raw = tf.extractfile(m).read()
            wav = d / (name.replace(".wav", "") + ".wav")
            subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", "-", "-ac", "1", "-ar", "16000", str(wav)], input=raw, check=True)
            out_refs[f"{lang}/{wav.name}"] = {"lang": lang, "text": rows[name]["raw"], "norm": rows[name]["norm"], "fleurs_id": rows[name]["id"]}
            got += 1
            if got >= n: break
    print(cfg, got, file=sys.stderr)
p = base / "refs.json"
old = json.loads(p.read_text()) if p.exists() else {}
old.update(out_refs)
p.write_text(json.dumps(old, ensure_ascii=False, indent=1))
(ROOT / "reports/data/fleurs/SOURCE.md").write_text("FLEURS test split (google/fleurs on Hugging Face), licence CC-BY-4.0.\n"
  "Conneau et al. 2022, https://huggingface.co/datasets/google/fleurs . Real human read speech.\n"
  "Fetched by scripts/fetch_fleurs.py (first N distinct sentences per language in tar order).\n")
