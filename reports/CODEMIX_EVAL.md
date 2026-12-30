# Telugish and Hinglish captions: real code-mixed speech (30 Dec 2026)

Question: when a creator says English words inside Telugu or Hindi, do Vaakya's Roman captions spell them the English
way (`madam`, `sir`, `mobile`), the way viewers write them?

## Test sets (human transcripts, held-out speakers)

| set | source | licence | clips | audio | speakers | English words |
|---|---|---|---|---|---|---|
| te: Telugish | IndicVoices valid (Telugu; extempore + conversation, Telangana/AP districts) | CC BY 4.0 | 400 | 43.1 min | 136 | 1,222 |
| hi: Hinglish (everyday) | IndicVoices valid (Hindi) | CC BY 4.0 | 400 | 46.9 min | 197 | 947 |
| hien: Hinglish (tech) | MUCS 2021 sub-task 2 test (spoken tutorials, OpenSLR SLR104) | CC BY-SA 4.0 | 400 | 39.9 min | 30 recordings | 1,413 |

IndicVoices annotators tag every English word with its English spelling (`హలో [hello]`); that is the ground truth for
English recall. MUCS writes English words in Latin script. Clips were picked at random (seed 7) among clips with at
least one English word, max 8 per speaker (IndicVoices) or 14 per recording (MUCS), 1.5 to 15 s. Audio is not
committed; `scripts/cm_extract.py` and `scripts/cm_extract_mucs.py` rebuild the sets, `scripts/cm_eval.sh` scores them.

YouTube: direct download from this sandbox is blocked ("Sign in to confirm you're not a bot") for every yt-dlp player
client tried (web_embedded, mweb, android_vr, tv_simply, web_safari, ios), and public Invidious / Piped proxies refuse
or have the API off. What worked: YODAS2 (espnet/yodas2.1, CC BY 4.0), which mirrors CC BY YouTube videos with their
creator-uploaded captions. See "YouTube Hindi" below. A set of 40 CC BY Telugu YouTube videos with transcripts
(openbhasha/rsml-bench) is requested and waits for its owner's approval.

## Metrics

- English recall in Roman captions: share of tagged English words whose English spelling appears in our Roman caption
  of the clip (ASR + romanizer together; what a viewer reads).
- Romanizer only: the human transcript's own native word, romanized by Vaakya, equals the English spelling. This
  isolates our spelling layer from ASR errors.
- Native WER: TinyASR native-script output vs the human transcript (IndicVoices only).
- Over-conversion: untagged native words that Vaakya spells the English way (`scripts/cm_precision.py`).

ASR is TinyASR INT4, beam 4, 2 threads (the default Indic tier). The same ASR output is scored before and after.

## Results

| set | English recall before | after | romanizer-only before | after | native WER | speed |
|---|---|---|---|---|---|---|
| te | 0.400 | **0.721** | 0.286 | **0.886** | 0.372 | 23x real time |
| hi | 0.390 | **0.673** | 0.266 | **0.828** | 0.229 | 30x |
| hien | 0.621 | 0.631 | 1.000 | 1.000 | n/a | 30x |

Over-conversion after the change: te 63 of 3,751 untagged words (1.68 %), hi 37 of 6,962 (0.53 %). Reading the lists
(`reports/data/codemix/precision_*.txt`), nearly all are English words the annotators did not tag (`కన్ఫర్మ్గా` ->
confirmga, `इस्कूल` -> school, `डिज़िलॉकर` -> digilocker). Before the native-word veto it was 3.92 % for Telugu,
including real errors (`లేక` "or" -> like, `లేవు` -> live, `ఎన్ని` -> Nni); those are fixed and pinned by unit tests.

## YouTube Hindi: 130 real creator videos (YODAS2 hi000)

130 videos, 431 clips, 52.1 min, picked because their captions are mostly Devanagari with some English
(`scripts/cm_extract_yodas.py`; vlogs, Bigg Boss talk, finance, coding, biology, news). Scored the same way:
English recall 0.328, Roman WER 0.586. These numbers are not a fair accuracy score: reading the clips side by
side (`reports/data/codemix/youtube_hi_samples.md`), most "manual" captions are themselves machine captions with
errors, and Vaakya is usually the correct one: caption "mor faloji" vs Vaakya "morphology", "monday kiya" vs
"mandate kiya", "Bigg Boss nahi hota" vs "bhi soft nahi hota", "riming left over mind belkams" vs "Remaining left
over amount becomes", "javaskript" vs "JavaScript". So this set needs human-checked transcripts before it can rank
anything. Caveat: TinyASR was trained on YODAS v3, which likely includes these videos.

## What changed

1. Mined code-mixed lexicon: 714,466 IndicVoices TRAIN transcripts (te 269,306, hi 445,160; never the valid split
   used above) read for their English tags. A pair ships when seen >= 3 times, >= 80 % of its tags agree on the
   spelling, and the word is tagged English in >= 70 % of all its occurrences: 7,962 Telugu and 8,330 Hindi entries
   (`translit/mined/*.tsv`, `scripts/cm_mine_lexicon.py`, `scripts/cm_build_lexicon.py`).
2. Native-word veto: 10,950 Telugu and 8,207 Hindi words that occur >= 20 times and are tagged English < 10 % of the
   time; they block loose matches of the hand-written lexicon.
3. Spelled-out letters read as capitals (`सी टी वी` -> C T V). `सर` now reads `sir` (tagged English in 96 % of its
   IndicVoices occurrences); `बस`, `पास`, `ब्याज` stay native.

## What is left

- Tech Hinglish (MUCS) is limited by ASR, not spelling: TinyASR already writes English in Latin script there; the
  misses are dropped or shortened words at clip ends and plurals (`tutorials` vs `tutorial`, scored strictly).
- Telugu native WER 0.372 on spontaneous speech is far worse than on read FLEURS (0.149 pooled). IndicConformer was
  not re-run on these clips (model not on this machine); next: same-clip comparison and a native-script fix list.
- Inflected Hindi plurals (`क्लासों` -> classon) and some Telugu suffix joins (`ఏజన్సీలు` -> agencylu) come out as an
  English stem plus a native ending; a style option for `classes` / `agencies` is open.
- Only Telugu and Hindi use the mined lexicon so far; Tamil, Kannada, Malayalam, Bengali and Marathi are next
  (IndicVoices covers them).
