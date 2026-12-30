#!/usr/bin/env python3
"""OFFLINE (not shipped). Scores the Rust Auto Trim planner (`vaakya trim`) on the synthetic
fixture data/speech/trim_fixture_en.wav against its ground truth (silences, filler, repeated take).
Usage: measure_trim.py tiny base ...  -> reports/data/trim_eval.json"""
import json, subprocess, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
CLI = "/workspace/.cargo-target/vaakya/release/vaakya"
T = json.loads((ROOT / "data/speech/refs.json").read_text())["trim_fixture_en.wav"]["trim_truth"]
target = [tuple(s) for s in T["silences"]] + [tuple(T["filler"]), tuple(T["repeat"])]
keep = [(s["start"], s["end"]) for i, s in enumerate(T["segments"]) if i in (0, 3, 4)]
def ov(a, b): return max(0.0, min(a[1], b[1]) - max(a[0], b[0]))
def tot(xs, ys): return sum(ov(x, y) for x in xs for y in ys)
out = []
for m in sys.argv[1:]:
    p = subprocess.run([CLI, "trim", str(ROOT / "data/speech/trim_fixture_en.wav"), "--model", str(ROOT / f"models/ggml-{m}.bin"),
                        "--lang", "en"], capture_output=True, text=True, timeout=900)
    plan = json.loads(p.stdout); cuts = [(c["start"], c["end"]) for c in plan["cuts"] if c["active"]]
    cut_s = sum(b - a for a, b in cuts); tgt_s = sum(b - a for a, b in target)
    hit = tot(cuts, target)
    r = {"model": m, "cuts": [(c["reason"], c["start"], c["end"]) for c in plan["cuts"]],
         "target_s": round(tgt_s, 3), "cut_s": round(cut_s, 3),
         "recall_time": round(hit / tgt_s, 3), "precision_time": round(hit / cut_s, 3) if cut_s else None,
         "kept_speech_wrongly_cut_s": round(tot(cuts, keep), 3),
         "filler_removed": tot(cuts, [tuple(T["filler"])]) / (T["filler"][1] - T["filler"][0]) > 0.5,
         "repeat_removed": tot(cuts, [tuple(T["repeat"])]) / (T["repeat"][1] - T["repeat"][0]) > 0.5,
         "silences_removed": [round(tot(cuts, [tuple(s)]) / (s[1] - s[0]), 2) for s in T["silences"]],
         "duration_before": T["duration"], "duration_after": round(T["duration"] - cut_s, 3)}
    out.append(r); print(json.dumps(r), flush=True)
(ROOT / "reports/data/trim_eval.json").write_text(json.dumps(out, indent=1))
