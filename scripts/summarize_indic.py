#!/usr/bin/env python3
"""OFFLINE: per-language table from reports/data/asr_indic_*.json (+ asr_ctc_lm_fleurs.json).
Pooled (corpus-level) WER/CER per language on the FLEURS test subset. Also reports
Tamil without the re-take clip and a digits-free variant (FLEURS refs write numbers as
digits; IndicConformer speaks them as words). Writes reports/data/asr_indic_table.md + .json."""
import json, pathlib, re
import jiwer
from measure_indic import norm, loose, romanize, ROOT

D = ROOT / "reports/data"
REFS = json.loads((D / "fleurs/refs.json").read_text())
TA_RETAKE = "10072241588933076862.wav"
LANGS = ["hi", "bn", "mr", "te", "ta", "gu", "kn", "ml", "pa", "or", "as", "ur", "ne"]


def ref_of(lang, f):
    return REFS[f"{lang}/{f}"]["text"]


def load(tag, key):
    p = D / f"asr_indic_{tag}.json"
    if not p.exists():
        return None
    j = json.loads(p.read_text())
    sets = [v for k, v in j.items() if isinstance(v, dict) and k.startswith(key) and "items" in v
            and not k.startswith(("fleurs_world", "fleurs_dev"))]  # Indic FLEURS test only
    if not sets:
        return None
    items, summ = [], []
    for s in sets:
        items += s["items"]; summ.append(s["summary"])
    return items, summ


_rr = {}


def rref(lang, f):
    k = (lang, f)
    if k not in _rr:
        _rr[k] = romanize(lang, ref_of(lang, f))
    return _rr[k]


def pool(items, lang, skip=(), no_digits=False, roman=True):
    R, H, RR, RH, LR, LH = [], [], [], [], [], []
    for e in items:
        if e["lang"] != lang or e["file"] in skip or e.get("failed"):
            continue
        ref = ref_of(lang, e["file"])
        if no_digits and re.search(r"\d", ref):
            continue
        R.append(norm(ref)); H.append(norm(e["hyp"]) or "∅")
        if roman:
            rr = rref(lang, e["file"])
            RR.append(norm(rr)); RH.append(norm(e["roman"]) or "∅")
            LR.append(loose(rr)); LH.append(loose(e["roman"]) or "∅")
    if not R:
        return None
    out = {"n": len(R), "wer": jiwer.wer(R, H), "cer": jiwer.cer(R, H)}
    if roman:
        out.update({"r_wer": jiwer.wer(RR, RH), "r_cer": jiwer.cer(RR, RH), "r_loose": jiwer.wer(LR, LH)})
    return out


def main():
    res = {}
    backends = {"indic-ctc": "IndicConformer CTC greedy", "indic-rnnt": "IndicConformer RNNT greedy",
                "whisper": "whisper large-v3-turbo q5_0",
                "whisper_hindi2hinglish-apex-q5_0": "Oriserve Hindi2Hinglish Apex q5_0 (Roman out)"}
    for tag, name in backends.items():
        got = load(tag, "fleurs")
        if not got:
            continue
        items, summ = got
        per = {}
        for l in LANGS:
            p = pool(items, l)
            if p:
                per[l] = p
        if "ta" in per:
            per["ta_no_retake"] = pool(items, "ta", skip={TA_RETAKE})
        per["_nodigits"] = {l: pool(items, l, no_digits=True, roman=False) for l in LANGS}
        rss = max(s.get("peak_rss_mb", 0) for s in summ)
        a = sum(s["audio_s"] for s in summ); c = sum(s["asr_s"] for s in summ)
        res[tag] = {"name": name, "per": per, "rtf_x": a / c if c else 0, "peak_rss_mb": rss,
                    "load_s": max(s.get("load_s", 0) for s in summ)}
    # CTC + LM (test set) if measured
    p = D / "asr_ctc_lm_fleurs.json"
    if p.exists():
        j = json.loads(p.read_text())
        res["ctc_lm"] = {"name": "IndicConformer CTC beam16 + FLEURS-train trigram", "pooled": j["pooled"],
                         "all_langs": j["all_langs"], "grid": j.get("grid")}
    (D / "asr_indic_table.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    lines = ["| lang | n | backend | native WER | native CER | Roman WER | Roman CER | Roman loose WER |",
             "|---|---|---|---|---|---|---|---|"]
    for l in LANGS + ["ta_no_retake"]:
        for tag, r in res.items():
            if tag == "ctc_lm":
                continue
            v = r["per"].get(l)
            if not v:
                continue
            lines.append(f"| {l} | {v['n']} | {tag} | {v['wer']:.3f} | {v['cer']:.3f} | {v['r_wer']:.3f} | "
                         f"{v['r_cer']:.3f} | {v['r_loose']:.3f} |")
    lines += ["", "| backend | RTF (× real time) | peak RSS MB | load s |", "|---|---|---|---|"]
    for tag, r in res.items():
        if tag != "ctc_lm":
            lines.append(f"| {tag} | {r['rtf_x']:.2f} | {r['peak_rss_mb']:.0f} | {r['load_s']:.1f} |")
    if "ctc_lm" in res:
        r = res["ctc_lm"]
        names = sorted(r["all_langs"])
        lines += ["", "CTC decoding variants on FLEURS test (native WER, pooled; LM weights chosen on FLEURS dev)", "",
                  "| lang | " + " | ".join(names) + " |", "|---" * (len(names) + 1) + "|"]
        for l in LANGS:
            if l in r["pooled"]:
                lines.append(f"| {l} | " + " | ".join(f"{r['pooled'][l][n]['wer']:.3f}" if n in r["pooled"][l] else "—"
                                                   for n in names) + " |")
        lines.append("| **all** | " + " | ".join(f"**{r['all_langs'][n]['wer']:.3f}**" for n in names) + " |")
    (D / "asr_indic_table.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
