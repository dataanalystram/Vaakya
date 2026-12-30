#!/usr/bin/env python3
"""Real YouTube creator videos with creator-uploaded (manual) captions, from YODAS2 (espnet/yodas2.1, CC BY 4.0;
YouTube videos their creators licensed CC BY). Subset <lang>000 = manual captions.

1. Pick videos whose captions are mostly native script with some English in Latin script (cm scan json).
2. Stream the shard tars, keep only those videos' audio.
3. Cut up to PER_VIDEO caption segments (2-15 s) per video into 16 kHz clips + manifest.jsonl
   {id, ref (caption text), en: [[w, w]] (Latin-script words in the caption), video, duration}.

Caveat: Telegram TinyASR was trained on YODAS v3, so TinyASR word error rate on these clips is optimistic; the Roman
spelling layer (what this set is for) was never fitted on them.
Usage: cm_extract_yodas.py <lang> <good.json> <text json dir> <out dir> <max videos>
"""
import collections, html, io, json, random, re, subprocess, sys, tarfile, pathlib
import numpy as np, soundfile as sf

PER_VIDEO = 8
lang, goodp, textdir, out, cap = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4]), int(sys.argv[5])
out.mkdir(parents=True, exist_ok=True)
good = json.load(open(goodp))
by_shard = collections.defaultdict(list)
for vid, shard, *_ in good:
    by_shard[shard].append(vid)
shards = sorted(by_shard, key=lambda s: -len(by_shard[s]))
man = open(out / "manifest.jsonl", "a")
done_v = {json.loads(l)["video"] for l in open(out / "manifest.jsonl")} if (out / "manifest.jsonl").stat().st_size else set()
nv = len(done_v)
rng = random.Random(7)
for shard in shards:
    if nv >= cap:
        break
    want = set(by_shard[shard]) - done_v
    if not want:
        continue
    texts = {x["audio_id"]: x["text"] for x in json.load(open(textdir / f"{lang}_{shard:08d}.json"))}
    url = f"https://huggingface.co/datasets/espnet/yodas2.1/resolve/main/data/{lang}000/audio/{shard:08d}.tar.gz"
    p = subprocess.Popen(["curl", "-sL", url], stdout=subprocess.PIPE)
    with tarfile.open(fileobj=p.stdout, mode="r|gz") as tf:
        for m in tf:
            vid = pathlib.Path(m.name).stem
            if vid not in want or nv >= cap:
                continue
            x, sr = sf.read(io.BytesIO(tf.extractfile(m).read()), dtype="float32")
            if x.ndim > 1:
                x = x.mean(1)
            segs = []
            for key, t in texts[vid].items():
                a, b = (int(v) / 100 for v in key.split("-")[-2:])
                t = html.unescape(t).strip()
                if 2 <= b - a <= 15 and re.search(r"[A-Za-z]{2,}", t) and len(t) > 8:
                    segs.append((key, a, b, t))
            rng.shuffle(segs)
            for key, a, b, t in segs[:PER_VIDEO]:
                clip = x[int(a * sr):int(b * sr)]
                if sr != 16000:
                    n = int(round(len(clip) * 16000 / sr))
                    clip = np.interp(np.linspace(0, len(clip) - 1, n), np.arange(len(clip)), clip).astype(np.float32)
                uid = key.replace("-", "_")
                sf.write(out / f"{uid}.wav", clip, 16000, subtype="PCM_16")
                en = re.findall(r"[A-Za-z][A-Za-z']+", t)
                man.write(json.dumps({"id": uid, "ref": t, "en": [[w, w.lower()] for w in en], "video": vid,
                                      "scenario": "youtube", "duration": b - a}, ensure_ascii=False) + "\n")
            man.flush()
            nv += 1
            print("shard", shard, "video", vid, "clips", min(len(segs), PER_VIDEO), "videos", nv, flush=True)
    p.kill()
print("videos", nv)
