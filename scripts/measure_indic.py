#!/usr/bin/env python3
"""OFFLINE measurement (not shipped). Runs the Rust `asr_eval` example (vaakya-asr,
feature indic-onnx) for one backend over the Hindi clip, the espeak Indic set and
the FLEURS real-speech subset; scores native WER/CER and Roman WER/CER (after our
Rust transliterator `vaakya romanize`), and records RTF + peak RSS.

Usage: measure_indic.py <backend> [set ...]     backend: indic-ctc | indic-rnnt | whisper | routed
       sets: clip espeak fleurs fleurs_world (default clip espeak fleurs); fleurs:hi,bn filters languages
Output: reports/data/asr_indic_<backend>.json (rewritten after every set: crash-safe)."""
import json, re, subprocess, sys, pathlib, unicodedata, time
import jiwer

ROOT = pathlib.Path(__file__).resolve().parent.parent
EVAL = "/workspace/.cargo-target/vaakya-asr/release/examples/asr_eval"
# a frozen copy of the Stage A CLI, used only for `romanize`
CLI = str(ROOT.parent / "asr_scratch/vaakya-cli") if (ROOT.parent / "asr_scratch/vaakya-cli").exists() \
    else "/workspace/.cargo-target/vaakya/release/vaakya"
CLIP = ROOT / "benchmark_inputs/hindi_test_clip.mp4"
CLIP_REF_NATIVE = "नमस्ते दोस्तों आज हम एक नया वीडियो बना रहे हैं तो चलिए शुरू करते हैं मतलब ये बहुत पसंद है"
CLIP_REF_ROMAN = "namaste doston aaj hum ek naya video bana rahe hain to chaliye shuru karte hain matlab ye bahut pasand hai"
FLUXO = "Namaste doston, aaj hum ek naya video bana rahe hain. to chaliye shuru karte hain matlab ye bahut pasand hai"


def norm(s):
    s = unicodedata.normalize("NFC", s.lower())
    s = re.sub(r"[^\w\s']", " ", s)
    return re.sub(r"\s+", " ", s).strip()


def score(ref, hyp):
    r, h = norm(ref), norm(hyp)
    if not h:
        return {"wer": 1.0, "cer": 1.0}
    return {"wer": round(jiwer.wer(r, h), 3), "cer": round(jiwer.cer(r, h), 3)}


LOOSE = [("aa", "a"), ("ee", "i"), ("ii", "i"), ("oo", "u"), ("uu", "u"), ("w", "v"), ("z", "j"), ("ph", "f"),
         ("q", "k")]


def loose(s):
    """Spelling-convention-robust Roman folding (same rules for every system): fold
    long vowels, w/v, z/j, ph/f, q/k, aspirate h after consonants, word-final h, y between
    vowels, doubled letters, final a."""
    out = []
    for w in norm(s).split():
        for a, b in LOOSE:
            w = w.replace(a, b)
        w = re.sub(r"([bcdgjklmnprstv])h", r"\1", w)
        w = re.sub(r"([aeiou])h$", r"\1", w)
        w = re.sub(r"([aeiou])y([aeiou])", r"\1\2", w)
        w = re.sub(r"(.)\1+", r"\1", w)
        if len(w) > 2 and w.endswith("a"):
            w = w[:-1]
        out.append(w)
    return " ".join(out)


def score_loose(ref, hyp):
    r, h = loose(ref), loose(hyp)
    return {"wer": round(jiwer.wer(r, h), 3) if h else 1.0, "cer": round(jiwer.cer(r, h), 3) if h else 1.0}


def is_latin(text):
    letters = [c for c in text if c.isalpha()]
    return bool(letters) and sum(c.isascii() for c in letters) / len(letters) > 0.8


def romanize(lang, text):
    if not text.strip():
        return ""
    p = subprocess.run([CLI, "romanize", lang, text], capture_output=True, text=True)
    return p.stdout.strip()


def avail_mb():
    for l in open("/proc/meminfo"):
        if l.startswith("MemAvailable:"):
            return int(l.split()[1]) // 1024
    return 0


def wait_mem(need_mb, max_wait_s=900):
    """The box is shared with another agent's builds: wait until enough RAM is free."""
    t0 = time.time()
    while avail_mb() < need_mb and time.time() - t0 < max_wait_s:
        time.sleep(15)
    return avail_mb()


# FLEURS "world" (non-Indic) languages, scored in native script only; zh/ja are read on CER
WORLD = {"en", "es", "fr", "de", "pt", "ar", "zh", "ja", "ko", "ru", "id", "tr", "vi"}

BATCH = 6  # files per process: crash-safe (an OOM kill loses one batch, which is retried once)


def run_eval(backend, items):
    # "whisper@<ggml file in models/>" runs another whisper.cpp model (e.g. a Hindi fine-tune)
    model = "ggml-large-v3-turbo-q5_0.bin"
    if "@" in backend:
        backend, model = backend.split("@", 1)
    base = [EVAL, "--backend", backend, "--indic-dir", str(ROOT / "models/indicconformer-600m"),
            "--whisper-model", str(ROOT / "models" / model), "--threads", "2"]
    need = 850 if backend.startswith("indic") else 1100
    rows, sums, t0 = [], [], time.time()
    for i in range(0, len(items), BATCH):
        chunk = items[i:i + BATCH]
        for attempt in (1, 2):
            free = wait_mem(need)
            p = subprocess.run(base + [f"{l}:{f}" for l, f in chunk], capture_output=True, text=True, timeout=7200)
            if p.returncode == 0:
                break
            (ROOT / "logs" / f"asr_eval_stderr_{backend}_{model}.log").write_text(
                f"batch {i} attempt {attempt} exit {p.returncode} avail_before={free}MB\n" + p.stderr)
            print(f"batch {i} attempt {attempt} failed exit {p.returncode} (avail before {free} MB)", flush=True)
        lines = [json.loads(l) for l in p.stdout.splitlines() if l.startswith("{")]
        got = [l for l in lines if not l.get("summary")]
        sums += [l for l in lines if l.get("summary")]
        # files a killed batch never reached are recorded as failures, not dropped
        for (l, f) in chunk[len(got):]:
            got.append({"file": f, "lang": l, "text": "", "words": [], "audio_s": 0.0, "asr_s": 0.0, "failed": True})
        rows += got
    ok = [s for s in sums]
    summ = {"backend": backend, "model": model, "summary": True, "batches": len(sums),
            "load_s": round(max([s["load_s"] for s in ok] or [0]), 2),
            "audio_s": sum(s["audio_s"] for s in ok), "asr_s": sum(s["asr_s"] for s in ok),
            "peak_rss_mb": max([s["peak_rss_mb"] for s in ok] or [0]),
            "failed_files": sum(1 for r in rows if r.get("failed"))}
    summ["rtf_x"] = summ["audio_s"] / summ["asr_s"] if summ["asr_s"] else 0
    summ["wall_s"] = round(time.time() - t0, 1)
    return rows, summ


def main():
    backend = sys.argv[1]
    sets = sys.argv[2:] or ["clip", "espeak", "fleurs"]
    tag = backend.replace("@ggml-", "_").replace(".bin", "").replace("@", "_")
    out_p = ROOT / f"reports/data/asr_indic_{tag}.json"
    out = json.loads(out_p.read_text()) if out_p.exists() else {}
    out.update({"backend": backend, "measured": time.strftime("%Y-%m-%d %H:%M UTC", time.gmtime()),
                "host": "aarch64, 2 vCPU, 7 GB RAM, no GPU (shared with other jobs; see load_avg)"})
    for s in sets:
        if s == "clip":
            items = [("hi", str(CLIP))]
            refs = [(CLIP_REF_NATIVE, CLIP_REF_ROMAN)]
        elif s == "espeak":
            d = json.loads((ROOT / "data/speech/refs.json").read_text())
            sel = [(k, v) for k, v in d.items() if v["lang"] != "en" and k.startswith("espeak_")]
            items = [(v["lang"], str(ROOT / "data/speech" / k)) for k, v in sel]
            refs = [(v["text"], None) for _, v in sel]
        elif s.startswith("fleurs"):
            sub = "fleurs_dev" if s.startswith("fleurs_dev") else (
                "fleurs_world" if s.startswith("fleurs_world") else "fleurs")
            d = json.loads((ROOT / f"reports/data/{sub}/refs.json").read_text())
            if ":" in s:  # e.g. fleurs:hi or fleurs:hi,bn
                keep = s.split(":")[1].split(",")
                d = {k: v for k, v in d.items() if v["lang"] in keep}
            items = [(v["lang"], str(ROOT / f"reports/data/{sub}" / k)) for k, v in d.items()]
            refs = [(v["text"], None) for v in d.values()]
        else:
            raise SystemExit(f"unknown set {s}")
        load0 = open("/proc/loadavg").read().split()[:3]
        rows, summ = run_eval(backend, items)
        summ["load_avg_before"] = load0
        res = []
        for (lang, f), (ref_n, ref_r), r in zip(items, refs, rows):
            hyp = r["text"]
            world = lang in WORLD  # non-Indic: native-script metrics only, no Roman route
            roman = "" if world else (hyp if is_latin(hyp) else romanize(lang, hyp))  # Hinglish models emit Roman
            ref_roman = "" if world else (ref_r or romanize(lang, ref_n))
            e = {"file": pathlib.Path(f).name, "lang": lang, "failed": bool(r.get("failed")), "audio_s": round(r["audio_s"], 2),
                 "asr_s": round(r["asr_s"], 2), "hyp": hyp, "roman": roman,
                 "native": score(ref_n, hyp), "roman_vs_ref": score(ref_roman, roman),
                 "roman_loose": score_loose(ref_roman, roman),
                 "ref_roman_kind": "gold" if ref_r else "translit(ref)",
                 "detected": r.get("detected"),
                 "n_words": len(r["words"]),
                 "first_word": r["words"][0] if r["words"] else None,
                 "last_word": r["words"][-1] if r["words"] else None}
            if s == "clip":
                e["roman_vs_fluxocut"] = score(FLUXO, roman)
                e["fluxocut_loose_vs_ref"] = score_loose(ref_roman, FLUXO)
                e["words"] = r["words"]
            res.append(e)
            print(json.dumps({k: e[k] for k in ["file", "lang", "native", "roman_vs_ref", "asr_s"]}, ensure_ascii=False), flush=True)
        # corpus-level (pooled) WER/CER per language
        agg = {}
        for (lang, _), (ref_n, ref_r), e in zip(items, refs, res):
            if e["failed"]:
                continue  # counted in summary.failed_files
            a = agg.setdefault(lang, {"refs": [], "hyps": [], "rrefs": [], "rhyps": [], "lrefs": [], "lhyps": []})
            a["refs"].append(norm(ref_n)); a["hyps"].append(norm(e["hyp"]) or "∅")
            a["chars"] = a.get("chars", 0) + len(norm(ref_n))
            if lang in WORLD:
                continue
            rr = ref_r or romanize(lang, ref_n)
            a["rrefs"].append(norm(rr)); a["rhyps"].append(norm(e["roman"]) or "∅")
            a["lrefs"].append(loose(rr)); a["lhyps"].append(loose(e["roman"]) or "∅")
        pooled = {}
        for l, a in agg.items():
            p = {"n": len(a["refs"]),
                 "native_wer": round(jiwer.wer(a["refs"], a["hyps"]), 3),
                 "native_cer": round(jiwer.cer(a["refs"], a["hyps"]), 3)}
            if a["rrefs"]:
                p.update({"roman_wer": round(jiwer.wer(a["rrefs"], a["rhyps"]), 3),
                          "roman_cer": round(jiwer.cer(a["rrefs"], a["rhyps"]), 3),
                          "roman_loose_wer": round(jiwer.wer(a["lrefs"], a["lhyps"]), 3)})
            ln = [e for e in res if e["lang"] == l and not e["failed"]]
            p["audio_s"] = round(sum(e["audio_s"] for e in ln), 1)
            p["asr_s"] = round(sum(e["asr_s"] for e in ln), 1)
            p["rtf_x"] = round(p["audio_s"] / p["asr_s"], 3) if p["asr_s"] else 0
            pooled[l] = p
        out[s] = {"summary": summ, "pooled": pooled, "items": res}
        out_p.write_text(json.dumps(out, ensure_ascii=False, indent=1))
        print(json.dumps({"set": s, "summary": summ, "pooled": pooled}, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
