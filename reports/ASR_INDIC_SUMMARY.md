# ASR — Indic and world-language summary (Stage B measurements)

Measured on this box: aarch64, 2 vCPU, 7.9 GB RAM (shared with other agents' builds), **no GPU**. Rust release
build of `vaakya-asr` (examples `asr_eval`, `ctc_lm_eval`), 2 threads. Real human read speech from **FLEURS test**
(google/fleurs, CC-BY-4.0), first N distinct sentences per language in tar order; decoder weights tuned on
**FLEURS dev** only. WER/CER = jiwer, pooled per language (corpus level), after NFC + lower-case + punctuation →
space. No Whisper-style text normaliser (digits in the reference vs words in the output count as errors). No paid
API was called for any number here. Crash-safe log: `reports/ASR_INDIC_NOTES.md`.

**Sample sizes are small** (Indic 4–12 clips, ~50–200 words per language; world 20 clips per language for
whisper base/small, 5 for turbo). A difference of ≤1–2 WER points between two systems on one language is noise at
these sizes. Speed numbers were taken while the box ran other jobs (load average logged in each JSON, 2–9 on 2
vCPU); treat them as lower bounds for an idle CPU.

Raw data:
| file | what |
|---|---|
| `reports/data/asr_indic_indic-ctc.json`, `asr_indic_indic-rnnt.json` | IndicConformer greedy CTC / RNNT, FLEURS test ×13 Indic langs + clip |
| `reports/data/asr_ctc_lm_fleurs_dev_grid1.json`, `asr_ctc_lm_fleurs_dev.json` | LM weight grid on FLEURS **dev** (2 grids, 14 settings) |
| `reports/data/asr_ctc_lm_fleurs.json` | greedy / beam16 / beam16+LM(α0.1 β0.5) on FLEURS **test** |
| `reports/data/asr_indic_whisper_hindi2hinglish-{apex-q5_0,swift}.json` | Hindi Roman candidates |
| `reports/data/fleurs_check/ta/` | Tamil re-take check (both FLEURS recordings of sentence 1666 + CTC output) |
| `reports/data/asr_world_whisper.json` (+ `.md`) | world languages, whisper base / small / turbo (built by `scripts/build_asr_world_json.py`) |

## 1. Indic: native-script accuracy, FLEURS test (pooled)

IndicConformer-600M multilingual (int8 ONNX encoder, ORT 1.32), 71 clips over 13 languages.

| lang | n | CTC greedy WER / CER | RNNT WER / CER | CTC beam16, no LM | CTC beam16 + LM (α0.1 β0.5) |
|---|---|---|---|---|---|
| hi | 12 | 0.064 / 0.035 | 0.071 / 0.047 | 0.061 | 0.057 |
| bn | 5 | 0.029 / 0.013 | 0.033 / 0.014 | 0.029 | 0.033 |
| mr | 5 | 0.087 / 0.051 | 0.063 / 0.046 | 0.092 | 0.077 |
| te | 4 | 0.019 / 0.014 | 0.013 / 0.009 | 0.019 | 0.019 |
| ta (as sampled, incl. re-take clip) | 5 | 0.397 / 0.380 | 0.435 / 0.415 | 0.388 | 0.388 |
| **ta\*** (re-take clip excluded) | 4 | **0.131 / 0.090** | 0.144 / 0.106 | 0.119 | 0.119 |
| gu | 5 | 0.112 / 0.070 | 0.094 / 0.061 | 0.112 | 0.108 |
| kn | 5 | 0.048 / 0.034 | 0.054 / 0.044 | 0.048 | 0.048 |
| ml | 5 | 0.139 / 0.104 | 0.176 / 0.137 | 0.131 | 0.131 |
| pa | 5 | 0.087 / 0.044 | 0.092 / 0.046 | 0.087 | 0.092 |
| or | 5 | 0.122 / 0.090 | 0.122 / 0.090 | 0.122 | 0.127 |
| as | 5 | 0.077 / 0.047 | 0.064 / 0.038 | 0.077 | 0.069 |
| ur | 5 | 0.207 / 0.045 | 0.165 / 0.037 | 0.207 | 0.183 |
| ne | 5 | 0.142 / 0.074 | 0.127 / 0.072 | 0.137 | 0.137 |
| **all 13, 71 clips** | 71 | 0.112 / 0.073 | 0.112 / 0.079 | 0.110 / 0.072 | 0.107 / 0.071 |
| **all, re-take excluded** | 70 | **0.093 / 0.053** | 0.091 / 0.057 | 0.091 / 0.052 | 0.088 / 0.051 |

Urdu: WER ≫ CER because the references and the model disagree on word joining (spaces/ZWNJ), not on letters.

**Decoding choice.** CTC and RNNT are tied on accuracy (70 clips: 0.093 vs 0.091 WER, CTC better on CER), but CTC
is faster (9.7× vs 7.9× real time) and lighter (peak RSS 867 MB vs 1277 MB) and supports beam/LM. → **CTC is the
default** (`Decoding::Ctc`). RNNT stays selectable.

### 1.1 CTC trigram LM: weights chosen on dev, measured on test

Per-language word trigram (absolute discounting, pure Rust `lm.rs`) trained on FLEURS **train** transcripts minus
every dev/test sentence id (846–1504 sentences per language, `models/lm/`), shallow fusion in the CTC prefix beam
search (beam 16): score = log P_ctc + α·log P_lm + β·(word count).

Dev set: FLEURS dev hi 8 / bn 4 / ta 4 / mr 4 / te 4 = 24 clips. Pooled dev WER for every setting tried:

| setting | greedy | beam16 no LM | α0.1 β0 | **α0.1 β0.5** | α0.2 β0.5 | α0.2 β1 | α0.3 β0.5 | α0.3 β1 | α0.3 β1.5 | α0.5 β1 | α0.5 β2 | α0.5 β3 | α0.8 β1.5 | α0.8 β3 | α1.2 β2 | α1.2 β4 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| dev WER | 0.0966 | 0.0889 | 0.0889 | **0.0880** | 0.0915 | 0.0906 | 0.0984 | 0.1001 | 0.0966 | 0.1234 | 0.1148 | 0.1018 | 0.3218 | 0.1890 | 0.4685 | 0.4392 |

Per-language dev WER (beam no LM → α0.1 β0.5): hi 0.130 → 0.127, bn 0.023 → 0.017, ta 0.049 → 0.052,
mr 0.055 → 0.055, te 0.185 → 0.185.

**Chosen: α = 0.1, β = 0.5** (now `BeamOptions::default()`). Rule fixed before looking at test: turn the LM on
by default only if its dev gain over beam-without-LM is ≥ 1 WER point. The gain is 0.09 pt (≈ 1 word in ~1,100),
so **the LM is off by default**; it remains an option.

**Test WER with / without LM per language** is the last two columns of the table in §1 (greedy column = no beam).
Pooled test, 71 clips: greedy 0.112 → beam 0.110 → beam+LM 0.107; without the Tamil re-take (70 clips):
0.093 → 0.091 → 0.088. Per language the LM helps hi (−0.3 pt vs beam), mr (−1.5), gu (−0.4), as (−0.9),
ur (−2.4), and hurts bn (+0.4), pa (+0.5), or (+0.5); each of those is 1–2 words on 5 clips. The test direction
agrees with dev (small gain), and every LM weight ≥ 0.3 hurt on dev: the corpora (~1.3 k sentences) are too small
to help a 600M acoustic model. A larger in-domain text corpus is what would make the LM pay; NOT TESTED.

### 1.2 Tamil re-take clip (check)

Clip `ta/10072241588933076862.wav` (FLEURS sentence id 1666) scored WER 1.185 alone in the stored CTC run (RNNT 1.296; today's re-run of the same binary on its word list: 1.333). Checked without
listening, by three independent measurements (`reports/data/fleurs_check/ta/`):
1. FLEURS's own `test.tsv` lists two recordings of sentence 1666: this one = 407,040 samples (25.4 s); the
   other speaker's (`7639975782976070264.wav`) = 168,000 samples (10.5 s), i.e. 2.4× shorter for the same text.
2. Energy pauses ≥ 0.3 s (35 dB below peak) at 11.1–11.8 s and 13.9–14.7 s split the clip into three spans.
3. CTC word timings: full sentence 0.64–11.04 s (WER 0.133 vs ref), a false start 11.6–13.76 s
   ("நீங்கள் உங்கள் சொ கருத்தை தவிர"), then the full sentence again 14.4–24.4 s (WER **0.000**). The other
   speaker's recording: CTC WER **0.000**.

**Conclusion:** the speaker read the sentence, restarted, and read it again; the reference has it once. The
model transcribed the audio faithfully, so the clip measures FLEURS labelling, not ASR. Tamil numbers to quote:
**ta\* = 0.131 WER (4 clips)**, or 0.098 WER / 0.067 CER with the re-take replaced by the other recording of the
same sentence (5 clips). The as-sampled 0.397 stays in the table for transparency. Product note: a re-take like
this is exactly what Auto Trim's repeated-take detection should remove (not tested on this clip).

## 2. Hindi Roman (Hinglish) route: Apex vs IndicConformer + our transliterator

Roman references: FLEURS = our transliterator applied to the native reference (**biased toward the transliterator
route** — same spelling conventions); clip = gold human-written Roman. "Loose" folds spelling conventions
(aa/a, ee/i, w/v, z/j, ph/f, aspirates, doubled letters, final a) identically for every system.

| system | FLEURS hi test, 12 clips: Roman WER / CER / **loose WER** | Hindi clip (espeak-synthetic, gold Roman): Roman WER / loose WER | speed (× real time) | peak RSS |
|---|---|---|---|---|
| IndicConformer CTC + translit | 0.107 / 0.037 / **0.082** | 0.85 / 0.85 | 9.7× | 867 MB |
| IndicConformer RNNT + translit | 0.100 / 0.047 / **0.082** | 0.85 / 0.85 | 7.9× | 1277 MB |
| Oriserve Hindi2Hinglish **Apex** (turbo fine-tune, q5_0, Roman out) | 0.433 / 0.180 / **0.310** | 0.35 / **0.25** | **0.23×** (slower than real time) | 966 MB |
| Oriserve Hindi2Hinglish Swift (base fine-tune) | 0.483 / 0.226 / 0.364 | 0.60 / 0.60 | 4.1× | 337 MB |
| FluxoCut (observed UI, Stage A) | not run on FLEURS | 0.00 / 0.00 | cloud | — |

Reading the FLEURS outputs: part of Apex's gap is convention the reference penalises (it writes English loanwords
in English: "Television report" for टेलीविज़न रिपोर्टों — arguably what a Hinglish viewer wants), but it also makes
real lexical errors on formal Hindi (अस्थिर→"astr", वैश्विक→"vaismik", शत्रुतापूर्ण→"satrtaapur"). The loose metric
removes most spelling-convention differences and Apex is still ~4× worse (0.310 vs 0.082). IndicConformer is poor
on the clip only because the clip is espeak-synthesised (robotic audio); that one synthetic clip is the only case
Apex wins.

**Decision: native + transliterator is the default; Apex is opt-in.** Why: on the only real-speech Roman data we
have (12 FLEURS clips, ~200 words) it is ~4× more accurate on the loose metric and ~40× faster (9.7× vs 0.23× real
time — Apex is slower than real time on CPU), and it is the same path every other Indic language already uses (one
engine to run and monitor). Apex's one win is a synthetic clip, which we weight low.

**Applied in routing** (2026-12-27):
- `vaakya-asr/src/routing.rs`: `DEFAULT_ROMAN_LANGS = []`, `OPT_IN_ROMAN_LANGS = ["hi"]` (session 3).
- `vaakya-providers/src/routing.rs::default_rules()`: removed `hi × TransliterateRoman → [Apex, VaakyaTranslit]`;
  Hindi now falls through to `indic × TransliterateRoman → [VaakyaTranslit]`. Apex is opt-in with a user rule
  `{"language":"hi","task":"transliterate_roman","chain":[{"type":"builtin","engine":"apex"},{"type":"builtin","engine":"vaakya_translit"}]}`.
- Tests updated: `routing.rs` unit test, `tests/providers.rs` (default chain + opt-in Apex path),
  `vaakya-server/tests/byok.rs` (`opt_in_hindi_roman_accepts_direct_roman_engine`, plus "default does not use
  Apex"), `web/src/lib/routing.ts` display mirror and `web/tests/int/routing.int.spec.ts`. Results: see §7.

Re-evaluate on a real code-mixed creator set (NOT TESTED: we have no human Hinglish recording with a gold Roman
reference; this is the biggest open risk for the decision, since FLEURS is formal read Hindi, not creator speech).

## 3. Speed and memory (Indic backends)
| backend | RTF on FLEURS Indic (× real time) | peak RSS MB | model load s (cold, shared box) |
|---|---|---|---|
| IndicConformer CTC (int8, ORT low-mem session) | 9.65 | 867 | 12–37 |
| IndicConformer RNNT | 7.91 | 1277 | 12–24 |
| Apex q5_0 (whisper.cpp) | 0.23 | 966 | 11.5 |

## 4. World languages (whisper.cpp, local, free)

FLEURS test, 20 utterances per language for whisper **base** (f16, 142 MB) and **small q5_1** (190 MB), 5 for
**large-v3-turbo q5_0** (547 MB; the same first 5 clips, measured 2026-12-24). zh/ja are scored on CER with all
whitespace removed (no word spaces in the references); every other language on WER. 260 clips per model for
base/small, 0 failed. Full per-language WER + CER table: `reports/ASR_QUALITY.md` §8; data
`reports/data/asr_world_whisper.json`.

| lang | metric | base (n=20) | small q5_1 (n=20) | turbo q5_0 (n=5) | paired n=5: base / small / turbo |
|---|---|---|---|---|---|
| en | WER | 0.121 | 0.071 | 0.078 | 0.126 / 0.078 / 0.078 |
| es | WER | 0.102 | 0.054 | 0.015 | 0.099 / 0.046 / 0.015 |
| fr | WER | 0.320 | 0.179 | 0.141 | 0.353 / 0.192 / 0.141 |
| de | WER | 0.198 | 0.096 | 0.026 | 0.167 / 0.061 / 0.026 |
| pt | WER | 0.172 | 0.069 | 0.064 | 0.240 / 0.112 / 0.064 |
| ar | WER | 0.467 | 0.314 | 0.155 | 0.398 / 0.262 / 0.155 |
| zh | CER | 0.334 (t2s 0.201) | 0.190 (t2s 0.129) | 0.056 | 0.282 / 0.123 / 0.056 |
| ja | CER | 0.236 | 0.127 | 0.080 | 0.300 / 0.168 / 0.080 |
| ko | WER | 0.306 | 0.239 | 0.211 | 0.366 / 0.366 / 0.211 |
| ru | WER | 0.198 | 0.115 | 0.000 | 0.114 / 0.068 / 0.000 |
| id | WER | 0.348 | 0.141 | 0.067 | 0.240 / 0.093 / 0.067 |
| tr | WER | 0.314 | 0.197 | 0.084 | 0.379 / 0.263 / 0.084 |
| vi | WER | 0.385 | 0.204 | 0.048 | 0.270 / 0.127 / 0.048 |
| **mean of 13** | | 0.269 | 0.154 | 0.079 | 0.256 / 0.151 / 0.079 |

| model | peak RSS | RTF this run (× real time, shared box) | idle long-form RTF (Stage A, §3 of ASR_QUALITY) |
|---|---|---|---|
| base | 356 MB | 1.59× (load 7.8) | 10.5× |
| small q5_1 | 505 MB | 0.67× (load 3.7→10) | 2.54× |
| large-v3-turbo q5_0 | 968 MB | 0.14× (load 6.8, 2026-12-24) | 0.42× |

**Model choice ("smallest model that fits RAM").** All three fit easily in 7.9 GB (≤ 1 GB peak each), so RAM does
not decide; accuracy does. Accuracy improves monotonically with size in every language (paired on identical
clips: turbo best in 12/13, tied with small on en). Taking "acceptable" as ≤ 10 % WER (≤ 10 % CER for zh/ja) on
these clips: base meets it in 0/13 languages, small in 4/13 (en, es, pt, de), turbo in 10/13 (not fr 0.141,
ar 0.155, ko 0.211 — ko's CER is 0.041, so its WER is mostly word-spacing). So the smallest model that is good
enough is **large-v3-turbo q5_0 for the world route** (already the built-in `Whisper` engine); small q5_1 is a
defensible low-CPU option for en/es/pt/de only. turbo is ~2.4× slower than real time on this 2-vCPU CPU
(Stage A idle), so production needs a GPU or more cores — that is a cost question, not an accuracy one.

**Finding — Chinese script:** whisper writes Traditional characters for Mandarin on part of the clips (base 15/20,
small 6/20, turbo 0/5) while FLEURS references are Simplified. That is a real user-visible error (raw CER above),
but most of it is script, not recognition: after OpenCC Traditional→Simplified, small drops 0.190 → 0.129 and base
0.334 → 0.201. Recommended (NOT implemented): force Simplified via an initial prompt or a t2s post-step when the
user picks zh-Hans.

## 5. Default route per language (feeds the routing profile)

| languages | default route (built-in) | evidence | alternatives |
|---|---|---|---|
| hi bn mr te ta gu kn ml pa or as ur ne (13 measured) | IndicConformer-600M, **CTC greedy**, native script; Whisper fallback | §1: 70 clips WER 0.093 / CER 0.053 | RNNT (same accuracy, slower); beam16 (−0.2 pt); beam16 + LM α0.1 β0.5 (−0.5 pt, off by default) |
| ur, ne specifically | IndicConformer (not Whisper) | same 5 clips: ur WER 0.207 vs turbo 0.250 (CER 0.045 vs 0.079); ne 0.142 vs 0.402 | — |
| other 9 scheduled Indic langs (sa, sd, ks, kok, mai, mni, brx, doi, sat) | IndicConformer (covers them) | **NOT TESTED** (no FLEURS data used for them) | Whisper fallback |
| Roman output, all Indic incl. **hi** | native IndicConformer + `VaakyaTranslit` | §2: hi Roman-loose 0.082 vs Apex 0.310, ~40× faster | Apex opt-in (user rule) for "English words in English" Hinglish |
| en es fr de pt ar zh ja ko ru id tr vi | **whisper large-v3-turbo q5_0** | §4: mean 0.079 (5 clips/lang), best in 12/13 | small q5_1 for en/es/pt/de when CPU-bound; zh: add t2s when Simplified wanted |
| any other language / auto-detect | whisper large-v3-turbo q5_0 | not measured here | — |

These match `vaakya-providers/src/routing.rs::default_rules()` after today's Hindi change; no change was needed
for the world route.

## 6. Licences
| component | licence | source |
|---|---|---|
| IndicConformer-600M multilingual (upstream) | MIT | https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual |
| int8 ONNX mirror we run (encoder, CTC/RNNT heads, vocab, masks) | MIT (inherited) | https://huggingface.co/yashwork-byte/indic-conformer-600m-int8-onnx @9c590ef |
| nemo128.onnx (feature parity check only) | MIT | https://huggingface.co/christopherthompson81/indicconformer-600m-onnx @938d265 |
| ONNX Runtime 1.32.0 (aarch64) | MIT | https://github.com/microsoft/onnxruntime/releases/tag/v1.32.0 |
| whisper base / small / large-v3-turbo (ggml, whisper.cpp) | MIT | https://huggingface.co/ggerganov/whisper.cpp |
| Oriserve Whisper-Hindi2Hinglish-Apex / -Swift (converted + quantised by us) | Apache-2.0 | https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex @f3214ee |
| FLEURS (test/dev audio, train transcripts → LM corpora) | CC-BY-4.0 | https://huggingface.co/datasets/google/fleurs |

## 7. Status of this run, and what was NOT done

Done this run (session 4, 2026-12-27):
- LM: weights chosen on dev (α0.1 β0.5), test with/without LM per language reported (§1, §1.1).
- Hindi Roman default set to native + transliterator in routing, with tests (§2). Tests: `vaakya-providers`
  11 unit + 16 integration passed; `vaakya-server --test byok` 7/7 passed; `cargo clippy -p vaakya-providers
  -p vaakya-server --all-targets -- -D warnings` clean; `web/tests/int/routing.int.spec.ts` 5/5 passed (in the web
  agent's run; that run's only failure was `auth.int.spec.ts`, unrelated). Log: `logs/asr_routing_test.log`.
- World languages: base + small on 20 clips × 13 languages (520 clips), turbo kept at 5 × 13 (§4).
- Tamil re-take checked (§1.2).

NOT done / limitations:
- turbo on 20 clips per world language: **not run** (~90 s per clip on this loaded 2-vCPU box ≈ 6 h); its numbers
  are 5 clips per language (~40–70 words), so differences of a few points are noise.
- No human listening for any clip (re-take conclusion rests on duration, pauses and word timings).
- FLEURS is read, formal speech. Creator speech (fast, noisy, code-mixed) is **NOT TESTED**; Hindi Roman decision
  should be re-checked on a real Hinglish set with gold Roman references (none available).
- Roman references for FLEURS are our transliterator's output (biased toward that route); loose metric mitigates
  but does not remove this. The transliterator is being changed by another agent (loanword lexicon, 2026-12-27);
  the Roman numbers here used the frozen Stage A CLI and were not re-measured.
- No Whisper text normaliser: number formatting and punctuation conventions count as errors for every model alike.
- 9 scheduled Indic languages without FLEURS data were not measured.
- GPU speed: not measured (no GPU). No paid API was called.
