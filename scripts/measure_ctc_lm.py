#!/usr/bin/env python3
"""OFFLINE (not shipped): CTC decoder experiment. Runs the Rust `ctc_lm_eval` example
(IndicConformer encoder once per file; greedy / beam / beam + FLEURS-train trigram LM over an
(alpha, beta) grid) and scores native WER/CER per variant, pooled per language.
Usage: measure_ctc_lm.py <set> [grid]   set = fleurs_dev | fleurs  (optionally :hi,bn)
Output: reports/data/asr_ctc_lm_<set>.json"""
import json, subprocess, sys, pathlib, time
import jiwer
from measure_indic import norm, ROOT, wait_mem  # noqa: E402
EVAL = "/workspace/.cargo-target/vaakya-asr/release/examples/ctc_lm_eval"
s = sys.argv[1]
grid = sys.argv[2] if len(sys.argv) > 2 else "0.3:0.5,0.5:1.0,0.5:2.0,0.8:1.5,0.8:3.0,1.2:2.0,1.2:4.0"
sub = "fleurs_dev" if s.startswith("fleurs_dev") else "fleurs"
d = json.loads((ROOT / f"reports/data/{sub}/refs.json").read_text())
if ":" in s:
    keep = s.split(":")[1].split(",")
    d = {k: v for k, v in d.items() if v["lang"] in keep}
base = [EVAL, "--indic-dir", str(ROOT / "models/indicconformer-600m"), "--lm-dir", str(ROOT / "models/lm"),
        "--grid", grid, "--threads", "2"]
items = [f"{v['lang']}:{ROOT / f'reports/data/{sub}' / k}" for k, v in d.items()]
t0 = time.time()
out_lines = []
for i in range(0, len(items), 6):
    for attempt in (1, 2):
        wait_mem(850)
        p = subprocess.run(base + items[i:i + 6], capture_output=True, text=True)
        if p.returncode == 0:
            break
        print(f"batch {i} attempt {attempt} exit {p.returncode}", file=sys.stderr)
    if p.returncode != 0:
        sys.exit(f"batch {i} failed twice: " + p.stderr[-2000:])
    out_lines += p.stdout.splitlines()
rows = [json.loads(l) for l in out_lines if l.startswith("{")]
agg = {}
for (k, v), r in zip(d.items(), rows):
    for name, var in r["variants"].items():
        a = agg.setdefault(v["lang"], {}).setdefault(name, {"r": [], "h": [], "dec_s": 0.0})
        a["r"].append(norm(v["text"])); a["h"].append(norm(var["text"]) or "∅"); a["dec_s"] += var["decode_s"]
pooled = {l: {n: {"wer": round(jiwer.wer(a["r"], a["h"]), 4), "cer": round(jiwer.cer(a["r"], a["h"]), 4),
                  "decode_s": round(a["dec_s"], 2), "n": len(a["r"])} for n, a in vs.items()} for l, vs in agg.items()}
# all-language pool per variant (only variants every language has)
names = set.intersection(*[set(v) for v in agg.values()])
allp = {}
for n in sorted(names):
    R = [x for l in agg for x in agg[l][n]["r"]]; H = [x for l in agg for x in agg[l][n]["h"]]
    allp[n] = {"wer": round(jiwer.wer(R, H), 4), "cer": round(jiwer.cer(R, H), 4)}
out = {"set": s, "grid": grid, "wall_s": round(time.time() - t0, 1),
       "measured": time.strftime("%Y-%m-%d %H:%M UTC", time.gmtime()), "pooled": pooled, "all_langs": allp,
       "items": [{"file": k, "lang": v["lang"], "ref": v["text"], **r} for (k, v), r in zip(d.items(), rows)]}
tag = s.replace(":", "_").replace(",", "-")
(ROOT / f"reports/data/asr_ctc_lm_{tag}.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
print(json.dumps({"all_langs": allp, "pooled": pooled}, ensure_ascii=False))
