#!/usr/bin/env python3
"""Hinglish eval set from MUCS 2021 sub-task 2 test (OpenSLR SLR104, CC BY-SA 4.0): Hindi spoken tutorials where
English words are written in Latin script in the human transcript.
Usage: cm_extract_mucs.py <mucs test dir> <out_dir> [max]  -> <out>/<id>.wav + manifest.jsonl {id, ref, en:[[w,w]...]}"""
import json, re, sys, pathlib, random
import soundfile as sf

src, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
cap = int(sys.argv[3]) if len(sys.argv) > 3 else 400
PER_REC = 14
out.mkdir(parents=True, exist_ok=True)
text = dict(l.rstrip("\n").split(" ", 1) for l in open(src / "transcripts/text", encoding="utf-8") if " " in l)
segs = [l.split() for l in open(src / "transcripts/segments")]
random.Random(7).shuffle(segs)
per, keep = {}, []
for uid, rec, a, b in segs:
    a, b = float(a), float(b)
    t = text.get(uid, "")
    en = re.findall(r"[A-Za-z][A-Za-z'+.-]*", t)
    if not en or not (2 <= b - a <= 15) or per.get(rec, 0) >= PER_REC:
        continue
    per[rec] = per.get(rec, 0) + 1
    keep.append((uid, rec, a, b, t, en))
    if len(keep) >= cap:
        break
man = open(out / "manifest.jsonl", "w")
for uid, rec, a, b, t, en in keep:
    x, sr = sf.read(src / f"{rec}.wav", start=int(a * 16000), stop=int(b * 16000), dtype="float32")
    sf.write(out / f"{uid}.wav", x, 16000, subtype="PCM_16")
    man.write(json.dumps({"id": uid, "ref": t, "en": [[w, w.lower()] for w in en], "speaker": uid.split("_")[0],
                          "scenario": "tutorial", "duration": b - a}, ensure_ascii=False) + "\n")
print("mucs kept", len(keep), "recordings", len(per), "hours", round(sum(k[3] - k[2] for k in keep) / 3600, 2),
      "english words", sum(len(k[5]) for k in keep))
