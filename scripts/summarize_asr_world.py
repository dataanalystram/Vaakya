#!/usr/bin/env python3
"""OFFLINE: world-language (non-Indic) table from reports/data/asr_indic_<whisper tag>.json, set
"fleurs_world" (FLEURS test, 5 clips/lang, CC-BY-4.0). Native-script WER and CER, pooled per
language; zh/ja have no spaces so CER is their primary metric. Also re-reads the Indic FLEURS set
for ur/ne. Writes reports/data/asr_world_table.md + .json."""
import json, pathlib
import jiwer
from measure_indic import norm, ROOT

D = ROOT / "reports/data"
ORDER = ["en", "es", "fr", "de", "pt", "ar", "zh", "ja", "ko", "ru", "id", "tr", "vi", "ur", "ne",
         "hi", "bn", "ta", "mr", "te"]
CER_PRIMARY = {"zh", "ja"}
TAGS = {"whisper": "whisper large-v3-turbo q5_0", "whisper_small-q5_1": "whisper small q5_1"}


def main():
    refs = {**{("fleurs", k): v for k, v in json.loads((D / "fleurs/refs.json").read_text()).items()},
            **{("fleurs_world", k): v for k, v in json.loads((D / "fleurs_world/refs.json").read_text()).items()}}
    res = {}
    for tag, name in TAGS.items():
        p = D / f"asr_indic_{tag}.json"
        if not p.exists():
            continue
        j = json.loads(p.read_text())
        per, sums = {}, []
        for key, st in j.items():
            if not (isinstance(st, dict) and "items" in st and key.startswith("fleurs")) or key.startswith("fleurs_dev"):
                continue
            sub = "fleurs_world" if key.startswith("fleurs_world") else "fleurs"
            sums.append(st["summary"])
            for e in st["items"]:
                if e.get("failed"):
                    continue
                a = per.setdefault(e["lang"], {"R": [], "H": [], "audio_s": 0.0, "asr_s": 0.0})
                a["R"].append(norm(refs[(sub, f"{e['lang']}/{e['file']}")]["text"]))
                a["H"].append(norm(e["hyp"]) or "∅")
                a["audio_s"] += e["audio_s"]; a["asr_s"] += e["asr_s"]
        out = {}
        for l, a in per.items():
            out[l] = {"n": len(a["R"]), "wer": round(jiwer.wer(a["R"], a["H"]), 3),
                      "cer": round(jiwer.cer(a["R"], a["H"]), 3), "audio_s": round(a["audio_s"], 1),
                      "asr_s": round(a["asr_s"], 1), "rtf_x": round(a["audio_s"] / a["asr_s"], 3) if a["asr_s"] else 0}
        res[tag] = {"name": name, "per": out,
                    "peak_rss_mb": max([s.get("peak_rss_mb", 0) for s in sums] or [0]),
                    "load_s": max([s.get("load_s", 0) for s in sums] or [0]),
                    "failed_files": sum(s.get("failed_files", 0) or 0 for s in sums),
                    "load_avg_before": [s.get("load_avg_before") for s in sums]}
    (D / "asr_world_table.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    tags = list(res)
    head = "| lang | n | " + " | ".join(f"{res[t]['name']} WER / CER / RTF" for t in tags) + " |"
    lines = [head, "|---|---|" + "---|" * len(tags)]
    for l in ORDER:
        cells, n = [], ""
        for t in tags:
            v = res[t]["per"].get(l)
            if not v:
                cells.append("—"); continue
            n = v["n"]
            w = f"({v['wer']:.3f})" if l in CER_PRIMARY else f"{v['wer']:.3f}"
            c = f"**{v['cer']:.3f}**" if l in CER_PRIMARY else f"{v['cer']:.3f}"
            cells.append(f"{w} / {c} / {v['rtf_x']:.2f}×")
        if n != "":
            lines.append(f"| {l} | {n} | " + " | ".join(cells) + " |")
    lines += ["", "| backend | peak RSS MB | load s | failed files |", "|---|---|---|---|"]
    for t in tags:
        r = res[t]
        lines.append(f"| {r['name']} | {r['peak_rss_mb']:.0f} | {r['load_s']:.1f} | {r['failed_files']} |")
    (D / "asr_world_table.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
