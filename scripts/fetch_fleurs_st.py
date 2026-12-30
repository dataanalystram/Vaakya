#!/usr/bin/env python3
"""OFFLINE (not shipped): speech-translation eval set from FLEURS test (google/fleurs, CC-BY-4.0).
For each Indic language, stream the first N distinct sentences (tar order) whose FLEURS sentence id
also appears in the English (en_us) test/dev/train tsv, so every clip has a human English parallel
sentence as reference. Writes reports/data/fleurs_st/<lang>/*.wav + reports/data/fleurs_st/refs.json
{"<lang>/<file>.wav": {lang, text (native), norm, en (English raw), fleurs_id}}.
Usage: fetch_fleurs_st.py 15 te_in hi_in ta_in bn_in kn_in ml_in mr_in"""
import sys, tarfile, urllib.request, json, pathlib, subprocess
ROOT = pathlib.Path(__file__).resolve().parent.parent
B = "https://huggingface.co/datasets/google/fleurs/resolve/main/data"
base = ROOT / "reports/data/fleurs_st"; base.mkdir(parents=True, exist_ok=True)
def tsv(cfg, split):
    rows = {}
    for line in urllib.request.urlopen(f"{B}/{cfg}/{split}.tsv").read().decode().splitlines():
        p = line.split("\t"); rows[p[1]] = {"id": p[0], "raw": p[2], "norm": p[3]}
    return rows
en = {}
for sp in ("train", "dev", "test"):
    for r in tsv("en_us", sp).values(): en.setdefault(r["id"], r["raw"])
print("english ids", len(en), file=sys.stderr)
n = int(sys.argv[1]); p = base / "refs.json"
refs = json.loads(p.read_text()) if p.exists() else {}
for cfg in sys.argv[2:]:
    lang = cfg.split("_")[0]; d = base / lang; d.mkdir(exist_ok=True)
    rows = tsv(cfg, "test"); got = 0; seen = set()
    with urllib.request.urlopen(f"{B}/{cfg}/audio/test.tar.gz") as r, tarfile.open(fileobj=r, mode="r|gz") as tf:
        for m in tf:
            if not m.isfile(): continue
            name = pathlib.Path(m.name).name
            row = rows.get(name)
            if not row or row["id"] in seen or row["id"] not in en: continue
            seen.add(row["id"])
            wav = d / name
            subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", "-", "-ac", "1", "-ar", "16000", str(wav)],
                           input=tf.extractfile(m).read(), check=True)
            refs[f"{lang}/{name}"] = {"lang": lang, "text": row["raw"], "norm": row["norm"], "en": en[row["id"]], "fleurs_id": row["id"]}
            got += 1
            if got >= n: break
    print(cfg, got, file=sys.stderr)
    p.write_text(json.dumps(refs, ensure_ascii=False, indent=1))
(base / "SOURCE.md").write_text("FLEURS test split (google/fleurs, CC-BY-4.0), real human read speech; English references = the\n"
  "en_us FLEURS sentence with the same sentence id (human translation of the same source sentence).\n"
  "Fetched by scripts/fetch_fleurs_st.py: first N distinct sentence ids per language in tar order.\n")
