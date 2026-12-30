# Plan: TinyASR as the default Indic ASR backend (2026-12-30)

## Why (measured, not assumed)
Benchmark `reports/ASR_TINYASR_VS_INDICCONFORMER.md`: same 70 FLEURS test clips (12 Indic languages, 1,304 reference
words), same strict scorer for both systems. Pooled WER TinyASR 0.149 vs IndicConformer 0.189; TinyASR better or
tied in all 12 languages, ~27x real time on 2 vCPU vs 9.7x, ~100 MB RAM vs 867 MB. Adds punctuation, word timestamps,
spoken-language ID (tinylid) — two gaps in STATUS_AND_NOT_TESTED.md (auto-detect, punctuation).
Licence: Apache-2.0 (code + models, since 2026-12-29). Training data YODAS v3 (CC BY 3.0) -> attribution in
docs/THIRD_PARTY.md. Pure Rust, no C/C++ toolchain, also builds to WASM (later: in-browser instant captions).

## Scope of this change
1. `vaakya-asr` feature `tinyasr` (git dependency pinned to dkaraush/tinyasr@c2e03f2 (the benchmarked commit; crates.io 0.1.0 is older), Apache-2.0).
2. `TinyAsr` implements `Asr`: loads every `*.tzf` pack in a directory (+ `silero_vad.onnx`, optional `tinylid.bin`,
   optional `tinypar.tpar`), routes a language code to the pack that has it, maps words (`join` glued to previous
   word) into `vaakya_core::Word`, `detect_language` via tinylid restricted to the languages the packs hold.
3. `RoutedAsr` auto-detect: ask the Indic backend's detector first (tinylid knows Indic languages far better than
   Whisper's), then the general backend's.
4. Not in scope: server/CLI wiring flag (next step, needs the server build), WASM tier, Nepali (no pack -> stays on
   IndicConformer), Roman output (unchanged: native + our transliterator).

## Proof required before merge
- Unit tests (no models): pack routing, word mapping with `join`, error when a language has no pack.
- Model test (runs when `VAAKYA_TINYASR_DIR` + `VAAKYA_TINYASR_WAV` are set; skips otherwise): real FLEURS clip ->
  non-empty native-script text, monotonic word times inside the clip, auto-detect returns the right language.
- `cargo fmt --check`, `clippy -D warnings`, `cargo test -p vaakya-asr --no-default-features --features tinyasr`.
- Benchmark reproducible from `scripts/bench_tinyasr.sh` + `scripts/wer_strict.py`.

## Risks
- Small sample (4-12 clips/language), read speech only. Real Hinglish/Teluglish creator audio still NOT TESTED.
- Old report's pooled 0.112 used a scorer whose source is not in the repo (only a .pyc); strict scoring gives
  IndicConformer 0.189 on the same clips. Both systems scored identically here.
