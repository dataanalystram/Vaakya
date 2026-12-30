#!/usr/bin/env python3
"""OFFLINE (not shipped): world-language whisper results → reports/data/asr_world_whisper.json (+ .md table).

Reads the per-model raw runs written by measure_indic.py (set "fleurs_world", FLEURS test, CC-BY-4.0):
  reports/data/asr_indic_whisper_base.json        whisper base (f16)          if present
  reports/data/asr_indic_whisper_small-q5_1.json  whisper small q5_1
  reports/data/asr_indic_whisper.json             whisper large-v3-turbo q5_0 (session 3: 5 clips/lang)
Scores are re-computed from the stored hypotheses against refs.json (same norm() as measure_indic.py:
NFC, lower-case, punctuation → space). zh/ja: primary metric = CER with all whitespace removed (the
references have no word spaces; norm() turns their punctuation into spaces, whisper puts spaces at
pauses). Also a paired comparison on the clips every model ran (the 5 turbo clips per language)."""
import json, pathlib, sys
import jiwer
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from measure_indic import norm, ROOT  # noqa: E402

D = ROOT / "reports/data"
LANGS = ["en", "es", "fr", "de", "pt", "ar", "zh", "ja", "ko", "ru", "id", "tr", "vi"]
CER_PRIMARY = {"zh", "ja"}
MODELS = [("base", "asr_indic_whisper_base.json", "ggml-base.bin", 142),
          ("small-q5_1", "asr_indic_whisper_small-q5_1.json", "ggml-small-q5_1.bin", 190),
          ("large-v3-turbo-q5_0", "asr_indic_whisper.json", "ggml-large-v3-turbo-q5_0.bin", 547)]


def nospace(s):
    return "".join(s.split())


try:  # pip opencc-python-reimplemented (Apache-2.0), offline measurement only
    from opencc import OpenCC
    T2S = OpenCC("t2s").convert
except ImportError:  # pragma: no cover
    T2S = None


def metrics(R, H, lang):
    m = {"n": len(R), "wer": round(jiwer.wer(R, H), 4), "cer": round(jiwer.cer(R, H), 4)}
    if lang in CER_PRIMARY:
        m["cer_nospace"] = round(jiwer.cer([nospace(r) for r in R], [nospace(h) or "∅" for h in H]), 4)
        m["primary"] = ("cer_nospace", m["cer_nospace"])
        if lang == "zh" and T2S:
            # whisper often writes Traditional characters for Mandarin; FLEURS cmn refs are Simplified.
            # raw = what a user would see; t2s = acoustic accuracy after OpenCC Traditional→Simplified
            m["cer_nospace_t2s"] = round(jiwer.cer([nospace(r) for r in R], [nospace(T2S(h)) or "∅" for h in H]), 4)
            m["traditional_output_share"] = round(sum(1 for h in H if T2S(h) != h) / len(H), 3)
    else:
        m["primary"] = ("wer", m["wer"])
    return m


def main():
    refs = json.loads((D / "fleurs_world/refs.json").read_text())
    out = {"dataset": "FLEURS test (google/fleurs, CC-BY-4.0), first N distinct sentences per language in tar order",
           "host": "aarch64, 2 vCPU, 7.9 GB RAM, no GPU, shared with other agents' builds (load avg in each run)",
           "normalisation": "NFC + lower-case + punctuation→space; no Whisper EnglishTextNormalizer (digits vs words count as errors)",
           "metric_note": "zh/ja primary = CER without whitespace; others primary = WER (jiwer, pooled per language)",
           "models": {}, "paired_common_clips": {}}
    items = {}
    for tag, fn, ggml, mb in MODELS:
        p = D / fn
        if not p.exists():
            out["models"][tag] = {"status": "NOT RUN"}
            continue
        st = json.loads(p.read_text()).get("fleurs_world")
        if not st:
            out["models"][tag] = {"status": "NOT RUN (no fleurs_world set in file)"}
            continue
        its = [e for e in st["items"] if not e.get("failed")]
        items[tag] = {(e["lang"], e["file"]): e for e in its}
        per = {}
        for l in LANGS:
            ln = [e for e in its if e["lang"] == l]
            if not ln:
                continue
            R = [norm(refs[f"{l}/{e['file']}"]["text"]) for e in ln]
            H = [norm(e["hyp"]) or "∅" for e in ln]
            m = metrics(R, H, l)
            a, s = sum(e["audio_s"] for e in ln), sum(e["asr_s"] for e in ln)
            m.update({"audio_s": round(a, 1), "asr_s": round(s, 1), "rtf_x": round(a / s, 3) if s else 0})
            per[l] = m
        sm = st["summary"]
        out["models"][tag] = {"ggml": ggml, "file_mb": mb, "status": "run", "measured": json.loads(p.read_text()).get("measured"),
                              "clips_total": len(st["items"]), "failed_files": sm.get("failed_files"),
                              "peak_rss_mb": round(sm.get("peak_rss_mb", 0)), "load_s": sm.get("load_s"),
                              "rtf_x_overall": round(sm.get("rtf_x", 0), 3), "load_avg_before": sm.get("load_avg_before"),
                              "per_lang": per}
    # paired: clips present in every model that ran
    ran = list(items)
    if len(ran) > 1:
        common = set.intersection(*[set(items[t]) for t in ran])
        for l in LANGS:
            keys = sorted(k for k in common if k[0] == l)
            if not keys:
                continue
            R = [norm(refs[f"{l}/{f}"]["text"]) for _, f in keys]
            out["paired_common_clips"][l] = {t: metrics(R, [norm(items[t][k]["hyp"]) or "∅" for k in keys], l) for t in ran}
    (D / "asr_world_whisper.json").write_text(json.dumps(out, ensure_ascii=False, indent=1))
    # markdown
    L = []
    ranm = [t for t in out["models"] if out["models"][t].get("status") == "run"]
    L.append("| lang | metric | " + " | ".join(f"{t} (n)" for t in ranm) + " |")
    L.append("|---|---|" + "---|" * len(ranm))
    for l in LANGS:
        cells, metric = [], "CER" if l in CER_PRIMARY else "WER"
        for t in ranm:
            v = out["models"][t]["per_lang"].get(l)
            extra = f" [t2s {v['cer_nospace_t2s']:.3f}]" if v and "cer_nospace_t2s" in v else ""
            cells.append(f"{v['primary'][1]:.3f}{extra} ({v['n']})" if v else "—")
        L.append(f"| {l} | {metric} | " + " | ".join(cells) + " |")
    if out["paired_common_clips"]:
        L += ["", "Paired, same clips for every model:", "",
              "| lang | metric | n | " + " | ".join(ran) + " |", "|---|---|---|" + "---|" * len(ran)]
        for l, v in out["paired_common_clips"].items():
            n = next(iter(v.values()))["n"]
            L.append(f"| {l} | {'CER' if l in CER_PRIMARY else 'WER'} | {n} | " + " | ".join(
                f"{v[t]['primary'][1]:.3f}" + (f" [t2s {v[t]['cer_nospace_t2s']:.3f}]" if "cer_nospace_t2s" in v[t] else "") for t in ran) + " |")
    L += ["", "| model | clips | failed | peak RSS MB | RTF (× real time) |", "|---|---|---|---|---|"]
    for t in ranm:
        m = out["models"][t]
        L.append(f"| {t} | {m['clips_total']} | {m['failed_files']} | {m['peak_rss_mb']} | {m['rtf_x_overall']:.2f} |")
    (D / "asr_world_whisper.md").write_text("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main()
