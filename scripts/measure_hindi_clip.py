#!/usr/bin/env python3
"""OFFLINE (not shipped). Runs the Rust `vaakya` CLI (native Devanagari, then our Rust romanizer via
`vaakya romanize hi`) on benchmark_inputs/hindi_test_clip.mp4 for each model, and scores against the
reference established by scripts/verify_hindi_clip.py. Also scores FluxoCut's observed output.
Usage: measure_hindi_clip.py tiny base small-q5_1 large-v3-turbo-q5_0"""
import json, re, subprocess, sys, time, pathlib, unicodedata
import jiwer
ROOT = pathlib.Path(__file__).resolve().parent.parent
CLI = "/workspace/.cargo-target/vaakya/release/vaakya"
CLIP = ROOT / "benchmark_inputs/hindi_test_clip.mp4"
REF_NATIVE = "नमस्ते दोस्तों आज हम एक नया वीडियो बना रहे हैं तो चलिए शुरू करते हैं मतलब ये बहुत पसंद है"
REF_ROMAN = "namaste doston aaj hum ek naya video bana rahe hain to chaliye shuru karte hain matlab ye bahut pasand hai"
FLUXO = "Namaste doston, aaj hum ek naya video bana rahe hain. to chaliye shuru karte hain matlab ye bahut pasand hai"
def norm(s):
    s = unicodedata.normalize("NFC", s.lower()); s = re.sub(r"[^\w\s']", " ", s)
    return re.sub(r"\s+", " ", s).strip()
def score(ref, hyp):
    r, h = norm(ref), norm(hyp)
    return (round(jiwer.wer(r, h), 3), round(jiwer.cer(r, h), 3)) if h else (1.0, 1.0)
out = {"reference_native": REF_NATIVE, "reference_roman": REF_ROMAN, "fluxocut_observed": FLUXO,
       "fluxocut_vs_ref_roman": dict(zip(["wer", "cer"], score(REF_ROMAN, FLUXO))), "runs": []}
for m in sys.argv[1:]:
    t0 = time.time()
    p = subprocess.run([CLI, "transcribe", str(CLIP), "--model", str(ROOT / f"models/ggml-{m}.bin"), "--lang", "hi",
                        "--format", "json", "--threads", "2"], capture_output=True, text=True, timeout=1200)
    wall = time.time() - t0
    if p.returncode != 0:
        out["runs"].append({"model": m, "error": p.stderr[-500:]}); continue
    st = re.search(r"([\d.]+)s audio in ([\d.]+)s", p.stderr)
    words = json.loads(p.stdout)["words"]
    native = " ".join(w["text"] for w in words)
    roman = subprocess.run([CLI, "romanize", "hi", native], capture_output=True, text=True).stdout.strip()
    deva = sum(1 for ch in native if "\u0900" <= ch <= "\u097f"); letters = sum(1 for ch in native if ch.isalpha())
    r = {"model": m, "audio_s": float(st.group(1)), "asr_s": float(st.group(2)), "wall_s": round(wall, 1),
         "rtf_x_realtime": round(float(st.group(1)) / float(st.group(2)), 2),
         "devanagari_share": round(deva / max(letters, 1), 2), "native": native, "roman": roman,
         "native_vs_ref": dict(zip(["wer", "cer"], score(REF_NATIVE, native))),
         "roman_vs_ref": dict(zip(["wer", "cer"], score(REF_ROMAN, roman))),
         "roman_vs_fluxocut": dict(zip(["wer", "cer"], score(FLUXO, roman))),
         "first_word_start_s": words[0]["start"] if words else None, "n_words": len(words)}
    out["runs"].append(r); print(json.dumps(r, ensure_ascii=False), flush=True)
    (ROOT / "reports/data/hindi_clip_models.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
# translit-only check: our romanizer on the exact native reference (isolates translit from ASR)
rr = subprocess.run([CLI, "romanize", "hi", REF_NATIVE], capture_output=True, text=True).stdout.strip()
out["translit_only"] = {"roman": rr, **dict(zip(["wer", "cer"], score(REF_ROMAN, rr)))}
print(json.dumps(out["translit_only"], ensure_ascii=False))
(ROOT / "reports/data/hindi_clip_models.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
