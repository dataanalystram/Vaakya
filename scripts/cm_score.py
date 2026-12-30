#!/usr/bin/env python3
"""Score Telugish / Hinglish captions.

Inputs: a manifest.jsonl (cm_extract*.py) and an ASR output jsonl (tinyasr_bench: {file, hyp, audio_s, asr_s}),
plus Roman lines for each hyp (romanize_lines) in the same order.

Metrics
- native WER: hyp vs human transcript, both in native script (IndicVoices only; MUCS references mix scripts).
- English-word recall in Roman captions: for each word the annotators tagged as English (`హలో [hello]`), is that
  English spelling a token of our Roman caption? This is what a Telugish/Hinglish viewer reads.
- Romanizer-only recall: same check on the human transcript's own native word, romanized by Vaakya. Separates
  "ASR misheard" from "our spelling is wrong".
Usage: cm_score.py <manifest> <asr.jsonl> <hyp_roman.txt> <ref_roman_words.txt> [errors.tsv]
"""
import collections, json, re, sys, unicodedata, os


def toks(s):
    s = unicodedata.normalize("NFC", s).lower().replace("\u200c", "").replace("\u200d", "")
    s = "".join(" " if unicodedata.category(c)[0] in "PS" else c for c in s)
    return s.split()


def ed(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[len(b)]


def en_variants(e):
    e = e.lower().strip()
    v = {e, e.replace("'", ""), e.replace(" ", "")}
    if e in ("ok", "okay"):
        v |= {"ok", "okay"}
    if e in ("madam", "mam", "ma'am", "maam"):
        v |= {"madam", "mam", "ma'am", "maam"}
    return v


def main():
    man, asr, hrom, rrom = sys.argv[1:5]
    errs = open(sys.argv[5], "w") if len(sys.argv) > 5 else None
    M = {json.loads(l)["id"]: json.loads(l) for l in open(man)}
    H = [json.loads(l) for l in open(asr)]
    HR = open(hrom).read().split("\n")
    RR = open(rrom).read().split("\n")  # one line per manifest row in manifest order: romanized tagged native words
    rr = {mid: RR[i].split("\t") if i < len(RR) else [] for i, mid in enumerate(M)}
    native_mixed = all(m.get("scenario") in ("tutorial", "youtube") for m in M.values())  # refs mix scripts
    E = N = hits = tot = rhits = 0
    au = asr_s = 0.0
    miss = collections.Counter()
    for k, h in enumerate(H):
        mid = os.path.basename(h["file"])[:-4]
        m = M[mid]
        au += h["audio_s"]; asr_s += h["asr_s"]
        if not native_mixed:
            r = toks(m["ref"]); E += ed(r, toks(h["hyp"])); N += len(r)
        rom = set(toks(HR[k])) | {t.replace("'", "") for t in toks(HR[k])}
        rom_joined = " ".join(toks(HR[k]))
        for j, (w, e) in enumerate(m["en"]):
            tot += 1
            ok = any(v in rom or (" " in v and v in rom_joined) for v in en_variants(e))
            hits += ok
            ref_rom = rr[mid][j] if j < len(rr[mid]) else ""
            rok = any(v == ref_rom.lower() or v.replace(" ", "") == ref_rom.lower() for v in en_variants(e))
            rhits += rok
            if not rok:
                miss[(w, e, ref_rom)] += 1
            if errs and not ok:
                errs.write(f"{mid}\t{w}\t{e}\t{ref_rom}\t{HR[k]}\n")
    out = {"clips": len(H), "audio_min": round(au / 60, 1), "speed_x_rt": round(au / max(asr_s, 1e-9), 1),
           "english_words": tot, "english_recall_roman_captions": round(hits / max(tot, 1), 3),
           "english_recall_romanizer_only": round(rhits / max(tot, 1), 3)}
    if N:
        out["native_wer"] = round(E / N, 3)
        out["ref_words"] = N
    out["top_romanizer_misses"] = [f"{w}->{r or '?'} (want {e}) x{c}" for (w, e, r), c in miss.most_common(25)]
    print(json.dumps(out, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main()
