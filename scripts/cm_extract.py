#!/usr/bin/env python3
"""Build the code-mixed eval sets (Telugish / Hinglish) from public, human-transcribed speech.

IndicVoices valid split (ai4bharat/IndicVoices, CC BY 4.0, gated): natural extempore + conversation speech recorded
across districts; its `unsanitized_normalized` field tags every English word with its English spelling
(`హలో [hello] ఆటో [auto]`). We keep utterances with >=1 English word, at most PER_SPK per speaker.

Usage: cm_extract.py <valid.parquet> <lang> <out_dir> [max]
Writes <out_dir>/<id>.wav (16 kHz mono) and <out_dir>/manifest.jsonl with
{id, ref (native text), en: [[native_word, english]...], speaker, scenario, duration}.
"""
import io, json, re, sys, pathlib, random
import pyarrow.parquet as pq, soundfile as sf, numpy as np

PER_SPK = 8
TAG = re.compile(r"([^\s\[\]<>]+)\s+\[([A-Za-z][A-Za-z'\u2019 .]*)\]")
NOISE = {"uhh", "umm", "hmm", "noise", "horn", "unintelligible", "cough", "inhaling", "exhaling", "stammers", "talking",
         "breathing", "click", "laugh", "laughter", "laughing", "music", "silence", "crying", "sneeze", "whistle", "baby",
         "applause", "beep", "ring", "song", "singing", "clapping", "door", "dog", "bark", "barking", "wind", "rain",
         "background", "overlap", "pause", "sigh", "smack", "throat", "yawn"}


def english_pairs(un):
    s = re.sub(r"[<\[][^\]>]*(?:-start|-end|_)[^\]>]*[>\]]", " ", un or "")
    out = []
    for w, e in TAG.findall(s):
        e = e.strip().replace("\u2019", "'")
        if e.lower() in NOISE:
            continue
        out.append((w.replace("\u200d", "").replace("\u200c", ""), e.lower()))
    return out


def main():
    src, lang, out = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    cap = int(sys.argv[4]) if len(sys.argv) > 4 else 400
    out.mkdir(parents=True, exist_ok=True)
    f = pq.ParquetFile(src)
    cols = ["audio_filepath", "text", "duration", "speaker_id", "scenario", "unsanitized_normalized", "verification_report"]
    cand = []
    for rg in range(f.num_row_groups):
        t = f.read_row_group(rg, columns=[c for c in cols if c != "audio_filepath"]).to_pylist()
        for i, r in enumerate(t):
            en = english_pairs(r["unsanitized_normalized"])
            if not en or not (1.5 <= r["duration"] <= 15) or "'decision': 'reject" in (r["verification_report"] or ""):
                continue
            cand.append((rg, i, r, en))
    random.Random(7).shuffle(cand)
    per, keep = {}, []
    for c in cand:
        s = c[2]["speaker_id"]
        if per.get(s, 0) >= PER_SPK:
            continue
        per[s] = per.get(s, 0) + 1
        keep.append(c)
        if len(keep) >= cap:
            break
    by_rg = {}
    for c in keep:
        by_rg.setdefault(c[0], []).append(c)
    man = open(out / "manifest.jsonl", "w")
    for rg, cs in sorted(by_rg.items()):
        audio = f.read_row_group(rg, columns=["audio_filepath"]).column(0).to_pylist()
        for _, i, r, en in cs:
            a = audio[i]
            x, sr = sf.read(io.BytesIO(a["bytes"]), dtype="float32")
            if x.ndim > 1:
                x = x.mean(1)
            if sr != 16000:
                n = int(round(len(x) * 16000 / sr))
                x = np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x).astype(np.float32)
            uid = f"{lang}_{rg}_{i}"
            sf.write(out / f"{uid}.wav", x, 16000, subtype="PCM_16")
            man.write(json.dumps({"id": uid, "ref": r["text"], "en": en, "speaker": r["speaker_id"],
                                  "scenario": r["scenario"], "duration": r["duration"]}, ensure_ascii=False) + "\n")
    print(lang, "candidates", len(cand), "kept", len(keep), "speakers", len(per),
          "hours", round(sum(c[2]["duration"] for c in keep) / 3600, 2),
          "english words", sum(len(c[3]) for c in keep))


if __name__ == "__main__":
    main()
