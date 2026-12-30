#!/usr/bin/env python3
"""OFFLINE. Turns reports/data/asr_*.json + translit evals into markdown tables (reports/data/asr_summary.md)."""
import json, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent; D = ROOT / "reports/data"
models = ["tiny", "base", "small-q5_1", "large-v3-turbo-q5_0"]
runs = {m: {r["clip"]: r for r in json.loads((D / f"asr_{m}.json").read_text())} for m in models if (D / f"asr_{m}.json").exists()}
clips = list(next(iter(runs.values())).keys())
out = ["### WER / CER per clip (lower is better)", "", "| clip | lang | " + " | ".join(f"{m} WER / CER" for m in runs) + " |", "|---|---|" + "---|" * len(runs)]
for c in clips:
    lang = next(iter(runs.values()))[c]["lang"]
    cells = []
    for m in runs:
        r = runs[m].get(c)
        cells.append(f"{r['wer']:.2f} / {r['cer']:.2f}" if r else "NOT TESTED")
    out.append(f"| {c} | {lang} | " + " | ".join(cells) + " |")
out += ["", "### Speed on this box (2 vCPU aarch64, 2 threads, release build; RTF = audio seconds per compute second)", "",
        "| model | total audio s | total ASR s | aggregate RTF (x realtime) | RTF on 74.8 s LibriVox clip | RTF on <=7 s clips (median) |", "|---|---|---|---|---|---|"]
for m, rs in runs.items():
    a = sum(r["audio_s"] for r in rs.values()); s = sum(r["asr_s"] for r in rs.values())
    lv = rs.get("venus_transiens_librivox.ogg", {}).get("rtf_x_realtime", "NOT TESTED")
    short = sorted(r["rtf_x_realtime"] for r in rs.values() if r["audio_s"] <= 7)
    med = short[len(short) // 2] if short else "n/a"
    out.append(f"| {m} | {a:.1f} | {s:.1f} | {a / s:.2f} | {lv} | {med} |")
out += ["", "### Word-onset error on the synthetic trim fixture / LibriVox poem-span WER", "", "| model | onset err mean (ms) | segments matched | LibriVox WER full | LibriVox WER poem span |", "|---|---|---|---|---|"]
for m, rs in runs.items():
    t = rs.get("trim_fixture_en.wav", {}); v = rs.get("venus_transiens_librivox.ogg", {})
    out.append(f"| {m} | {t.get('onset_err_ms_mean')} | {t.get('onset_matched')} | {v.get('wer')} | {v.get('wer_poem_span')} |")
out += ["", "### Hypotheses (Indic espeak clips)", ""]
for c in clips:
    if c.startswith("espeak_") and not c.endswith("_en.wav"):
        for m in runs:
            r = runs[m].get(c)
            if r: out.append(f"- {c} [{m}]: {r['hyp']}")
(D / "asr_summary.md").write_text("\n".join(out) + "\n"); print("\n".join(out))
