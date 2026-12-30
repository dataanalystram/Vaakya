# TinyASR vs IndicConformer on our FLEURS test clips (2026-12-30)

**Result:** on the same 70 FLEURS *test* clips, 12 Indic languages, 1,304 reference words, scored the same way,
Telegram TinyASR (INT4, beam 4) had pooled **WER 0.149** vs **0.189** for IndicConformer-600M (int8, CTC greedy).
TinyASR was better or tied in all 12 languages, ran ~27x real time on 2 vCPU (aarch64, no GPU), and loads a
30-38 MiB pack (~100 MB RAM) instead of 867 MB peak RSS.

| lang | TinyASR WER | IndicConformer WER | ref words | TinyASR speed |
|---|---|---|---|---|
| hi | 0.110 | 0.125 | 319 | 29x |
| mr | 0.175 | 0.175 | 80 | 19x |
| ur | 0.131 | 0.188 | 160 | 33x |
| te | 0.109 | 0.109 | 55 | 28x |
| ta (incl. the re-take clip) | 0.274 | 0.565 | 62 | 27x |
| kn | 0.066 | 0.098 | 61 | 27x |
| ml | 0.155 | 0.254 | 71 | 25x |
| bn | 0.105 | 0.105 | 95 | 28x |
| gu | 0.194 | 0.204 | 108 | 28x |
| pa | 0.204 | 0.222 | 108 | 26x |
| or | 0.264 | 0.287 | 87 | 29x |
| as | 0.102 | 0.163 | 98 | 25x |
| **all 12** | **0.149** | **0.189** | 1,304 | 27x |

## Method
- Clips: exactly the files in `reports/data/asr_indic_indic-ctc.json` (FLEURS test, first N per language), minus
  Nepali (no TinyASR pack). Audio from the HF parquet of `google/fleurs`, written as 16 kHz PCM16.
- IndicConformer: the stored hypotheses (`hyp`) from that JSON, i.e. the run of 2026-12-24 (no re-decode).
- TinyASR: `dkaraush/tinyasr@c2e03f2` (Apache-2.0), packs `hi-mr-ur`, `ta-te-kn-ml`, `gu-bn-pa-si-or-as` from
  `huggingface.co/TelegramMessenger/TinyASR`, `Transcription` API, beam 4, 2 threads, `RUSTFLAGS=-C target-cpu=native`.
  Per-clip output: `reports/data/asr_tinyasr_fleurs.jsonl`.
- Scorer (`scripts/wer_strict.py`, both systems): reference = FLEURS `raw_transcription`; NFC, lower-case, every
  Unicode punctuation character -> space, split on whitespace, word edit distance pooled per language.
- Reproduce: `scripts/fleurs_fetch_eval_clips.py` then `scripts/bench_tinyasr.sh`.

## Caveats (read before quoting)
- **Small sample**: 4-12 clips (55-319 words) per language. Differences of 1-2 points in one language are noise.
- **Read speech only.** Real Hinglish / Teluglish creator audio is still NOT TESTED for either system.
- **Different numbers from reports/ASR_INDIC_SUMMARY.md** (IndicConformer pooled 0.112 there): that report's scorer
  (`scripts/measure_indic.py`) is not in the repo (only a stale `.pyc`), so its normalisation cannot be checked. Under
  the strict scorer above, word-split differences such as "ఫ్రాన్స్ తో" vs "ఫ్రాన్స్తో" count as errors for both systems.
  The comparison here is like-for-like; the absolute values of the old report should not be quoted until its scorer
  is recovered.
- TinyASR writes punctuation; the scorer strips it, so punctuation is neither rewarded nor penalised.

## Decision
TinyASR becomes the default Indic backend (`vaakya-asr` feature `tinyasr`, `TinyAsr`), tinylid does auto-detect.
IndicConformer stays as fallback and for Nepali. Roman captions unchanged (native ASR + our transliterator).
