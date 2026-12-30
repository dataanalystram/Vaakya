#!/usr/bin/env python3
"""OFFLINE measurement script (not shipped). Runs the Rust `vaakya` CLI on test
clips and computes WER/CER with jiwer, RTF, and word-onset timing error on the
synthetic trim fixture. Usage: measure_asr.py <model-name> [clip-glob]"""
import json, re, subprocess, sys, time, pathlib, unicodedata
import jiwer

ROOT = pathlib.Path(__file__).resolve().parent.parent
CLI = "/workspace/.cargo-target/vaakya/release/vaakya"
model = sys.argv[1]
only = sys.argv[2] if len(sys.argv) > 2 else None
MODEL = ROOT / "models" / f"ggml-{model}.bin"

def norm(s):
    s = unicodedata.normalize("NFC", s.lower())
    s = re.sub(r"[^\w\s']", " ", s)  # \w keeps Indic letters + combining marks
    return re.sub(r"\s+", " ", s).strip()

def run(path, lang):
    t0 = time.time()
    p = subprocess.run([CLI, "transcribe", str(path), "--model", str(MODEL), "--lang", lang,
                        "--format", "json", "--threads", "2"], capture_output=True, text=True, timeout=900)
    wall = time.time() - t0
    if p.returncode != 0:
        raise RuntimeError(p.stderr)
    m = re.search(r"([\d.]+)s audio in ([\d.]+)s", p.stderr)
    data = json.loads(p.stdout)
    return data, float(m.group(1)), float(m.group(2)), wall

clips = []
for refs_file in [ROOT / "data/speech/refs.json", ROOT / "data/speech_pd/refs.json"]:
    for name, r in json.loads(refs_file.read_text()).items():
        clips.append((refs_file.parent / name, r))
results = []
for path, r in clips:
    if only and only not in path.name:
        continue
    data, audio_s, asr_s, wall = run(path, r["lang"])
    hyp = " ".join(w["text"] for w in data["words"])
    ref_n, hyp_n = norm(r["text"]), norm(hyp)
    res = {"clip": path.name, "lang": r["lang"], "model": model, "audio_s": audio_s, "asr_s": round(asr_s, 2),
           "rtf_x_realtime": round(audio_s / asr_s, 2), "wer": round(jiwer.wer(ref_n, hyp_n), 3) if hyp_n else 1.0,
           "cer": round(jiwer.cer(ref_n, hyp_n), 3) if hyp_n else 1.0, "hyp": hyp}
    if "trim_truth" in r:
        segs = r["trim_truth"]["segments"]; words = data["words"]; errs = []
        for s in segs:
            first = norm(s["text"]).split()[0]
            cands = [w for w in words if norm(w["text"]).startswith(first[:4]) and abs(w["start"] - s["start"]) < 1.5]
            if cands:
                errs.append(min(abs(w["start"] - s["start"]) for w in cands))
        res["onset_err_ms_mean"] = round(1000 * sum(errs) / len(errs)) if errs else None
        res["onset_matched"] = f"{len(errs)}/{len(segs)}"
    if "Venus" in path.name or "venus" in path.name:
        hw = hyp_n.split()
        try:
            a = hw.index("tell"); b = len(hw) - 1 - hw[::-1].index("feet")
            span = " ".join(hw[a:b + 1]); res["wer_poem_span"] = round(jiwer.wer(ref_n, span), 3)
        except ValueError:
            res["wer_poem_span"] = None
    results.append(res)
    print(json.dumps(res, ensure_ascii=False), flush=True)
out = ROOT / "reports" / "data" / f"asr_{model}.json"
out.parent.mkdir(exist_ok=True)
out.write_text(json.dumps(results, ensure_ascii=False, indent=1))
