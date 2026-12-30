# Third-party components and licences

Generated 2026-12-27. Sources: `cargo metadata` (engine/Cargo.lock), each installed npm package's `package.json` `license` field (web/node_modules/.pnpm), `fonts/manifest.json`, `assets/music/library.json`, model cards in `models/`, and `reports/ASR_INDIC_SUMMARY.md` §6. Licences are copied from those declarations, never guessed; anything without a declaration is marked **unknown**. Declared metadata is not a legal review — check the flagged items before shipping.

Vaakya's own code: `engine/` workspace declares `license = "UNLICENSED"` (proprietary); `web/package.json` still says `"license": "MIT"` (inherited from the Payload blank template) — decide which is intended.

## Summary

| Group | Count |
|---|---|
| Rust crates in Cargo.lock (third-party) | 192 |
| … resolved for Linux targets (x86_64/aarch64, incl. dev/build deps) | 169 |
| npm packages installed (web, prod + dev, transitive) | 763 |
| … of which in the production dependency tree (`pnpm licenses list --prod`) | 464 |
| Models / model runtimes | see table |
| Font families shipped (fonts/manifest.json) | 199 |
| Music tracks | 6 |

### Items to review

- **npm `@img/sharp-libvips-*` — LGPL-3.0-or-later** (native libvips pulled in by `sharp`). `sharp` is a web dependency but is not used on Workers; if it ships in a Node/self-host build, LGPL dynamic-linking obligations apply. Consider dropping `sharp` from `dependencies`.
- npm `caniuse-lite` — CC-BY-4.0 (data; attribution). `argparse` — Python-2.0. `dompurify` — MPL-2.0 OR Apache-2.0 (Apache-2.0 elected). `truncate-utf8-bytes` — WTFPL; `sanitize-filename` WTFPL OR ISC; `utf8-byte-length` WTFPL OR MIT.
- Rust: `webpki-roots`/root-cert data under **CDLA-Permissive-2.0**; several `Unicode-3.0` (ICU data) crates; `aws-lc-sys` / `aws-lc-rs` (TLS crypto) use combined ISC/Apache-2.0/MIT/BSD-3-Clause expressions — all permissive, keep their notices.
- pnpm's own `licenses list` reported 222 production packages as "Unknown" (it could not read them from the store path); reading each package's `package.json` directly found a declared licence for **all** installed packages, which is what the npm table uses.
- `ggml-base.bin`, `ggml-tiny.bin` and `models/hf/assets/mel_filters.npz`: download source is not recorded in the repo (see models table).

### Rust licence counts (Linux-resolved)

| Licence expression | Crates |
|---|---|
| MIT OR Apache-2.0 | 76 |
| MIT | 25 |
| Unicode-3.0 | 18 |
| Apache-2.0 OR MIT | 11 |
| MIT/Apache-2.0 | 6 |
| BSD-3-Clause | 4 |
| Apache-2.0 | 3 |
| ISC | 3 |
| Unlicense OR MIT | 2 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 2 |
| MIT OR Zlib OR Apache-2.0 | 2 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | 2 |
| Unlicense | 2 |
| 0BSD OR MIT OR Apache-2.0 | 1 |
| BSD-2-Clause | 1 |
| ISC AND (Apache-2.0 OR ISC) | 1 |
| ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | 1 |
| Zlib OR Apache-2.0 OR MIT | 1 |
| Apache-2.0/MIT | 1 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | 1 |
| MIT AND BSD-3-Clause | 1 |
| Apache-2.0 AND ISC | 1 |
| Apache-2.0 OR ISC OR MIT | 1 |
| Apache-2.0 OR BSL-1.0 | 1 |
| CDLA-Permissive-2.0 | 1 |
| Zlib | 1 |

### npm licence counts (all installed / production tree)

| Licence | All | Prod |
|---|---|---|
| MIT | 660 | 406 |
| Apache-2.0 | 34 | 11 |
| ISC | 24 | 18 |
| BSD-3-Clause | 16 | 14 |
| BSD-2-Clause | 11 | 2 |
| BlueOak-1.0.0 | 4 | 4 |
| MIT-0 | 2 | 0 |
| LGPL-3.0-or-later | 2 | 2 |
| CC0-1.0 | 2 | 0 |
| Python-2.0 | 1 | 1 |
| MPL-2.0 | 1 | 0 |
| CC-BY-4.0 | 1 | 1 |
| (MPL-2.0 OR Apache-2.0) | 1 | 1 |
| WTFPL OR ISC | 1 | 1 |
| WTFPL | 1 | 1 |
| 0BSD | 1 | 1 |
| (WTFPL OR MIT) | 1 | 1 |

## Models and model runtimes

| Component (path) | Licence | Source |
|---|---|---|
| IndicConformer-600M multilingual, upstream | MIT | https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual (ASR_INDIC_SUMMARY §6; README front matter `license: mit`) |
| IndicConformer int8 ONNX we run (`models/indicconformer-600m/` encoder, CTC/RNNT heads, vocab, masks) | MIT (inherited) | https://huggingface.co/yashwork-byte/indic-conformer-600m-int8-onnx @9c590ef (models/indicconformer-600m/MODEL_CARD.md) |
| nemo128.onnx, ct_config.json, ct_README.md (parity check only) | MIT | https://huggingface.co/christopherthompson81/indicconformer-600m-onnx @938d265 |
| ONNX Runtime 1.32.0 aarch64 (`models/onnxruntime/`) | MIT (+ ThirdPartyNotices.txt shipped alongside) | https://github.com/microsoft/onnxruntime/releases/tag/v1.32.0 (models/onnxruntime/LICENSE) |
| whisper large-v3-turbo q5_0, small q5_1 (ggml, `models/ggml-large-v3-turbo-q5_0.bin`, `ggml-small-q5_1.bin`) | MIT | https://huggingface.co/ggerganov/whisper.cpp (ASR_INDIC_SUMMARY §6); OpenAI Whisper weights are MIT |
| whisper base / tiny ggml (`models/ggml-base.bin`, `ggml-tiny.bin`) | unknown (not recorded) — almost certainly the same whisper.cpp MIT release; confirm source | not recorded in repo |
| Whisper-Hindi2Hinglish-Apex (`models/ggml-hindi2hinglish-apex-q5_0.bin`, converted + quantised by us; base openai/whisper-large-v3-turbo) | Apache-2.0 | https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Apex @f3214ee (models/hf/h2h-Apex/README.md `license: apache-2.0`) |
| Whisper-Hindi2Hinglish-Swift (`models/ggml-hindi2hinglish-swift.bin`, `models/hf/h2h-Swift/`; base openai/whisper-base) | Apache-2.0 | https://huggingface.co/Oriserve/Whisper-Hindi2Hinglish-Swift (models/hf/h2h-Swift/README.md `license: apache-2.0`) |
| `models/hf/assets/mel_filters.npz` (used by scripts/convert_hf_whisper_to_ggml.py) | unknown (not recorded; the file of this name in openai/whisper is MIT) | not recorded in repo |
| Per-language LM corpora (`models/lm/*.txt`) | CC-BY-4.0 (derived from FLEURS train transcripts; attribution required) | https://huggingface.co/datasets/google/fleurs (models/lm/SOURCE.md) |
| TinyASR library (`tinyasr` crate, git dkaraush/tinyasr@c2e03f2) | Apache-2.0 (since 2026-12-29; GPL-3.0 before) | https://github.com/dkaraush/tinyasr |
| TinyASR packs (`models/tinyasr/*.tzf`, unzipped from `*.tzf.gz`), `tinylid.bin`, `tinypar.tpar` | Apache-2.0. Trained on YODAS v3 (CC BY 3.0): credit "ESPnet YODAS" in the app's About/credits | https://huggingface.co/TelegramMessenger/TinyASR |
| Silero VAD v5 (`models/tinyasr/silero_vad.onnx`, used by TinyASR) | MIT | https://github.com/snakers4/silero-vad |
| whisper.cpp (linked via `whisper-rs` / `whisper-rs-sys`) | see Rust table (whisper-rs crates); whisper.cpp itself is MIT | https://github.com/ggerganov/whisper.cpp |
| FLEURS evaluation audio (`reports/data/fleurs*`, benchmark only, not shipped) | CC-BY-4.0 | https://huggingface.co/datasets/google/fleurs |
| BYOK providers (Groq, OpenAI, Gemini, Deepgram, ElevenLabs, AssemblyAI, Sarvam, Ollama, whisper.cpp local) | n/a — remote APIs / user-run software under the user's own terms; nothing bundled | deploy/plan_limits.json |

## Music (`assets/music/`)

| Track | File | Licence | Author |
|---|---|---|---|
| Chai Morning | chai-morning.m4a | CC0-1.0 | Vaakya (generated) |
| Neon Auto | neon-auto.m4a | CC0-1.0 | Vaakya (generated) |
| Monsoon Drift | monsoon-drift.m4a | CC0-1.0 | Vaakya (generated) |
| Market Run | market-run.m4a | CC0-1.0 | Vaakya (generated) |
| Study Lamp | study-lamp.m4a | CC0-1.0 | Vaakya (generated) |
| Rooftop Golden | rooftop-golden.m4a | CC0-1.0 | Vaakya (generated) |

All tracks are synthesised from scratch with ffmpeg (`scripts/make_music.py`), no samples; dedicated to the public domain under CC0 1.0 (`assets/music/LICENSE.txt`).

## Fonts (`fonts/`, 199 families)

Licences: OFL-1.1 × 191, Apache-2.0 × 8. Every family folder carries its licence file (`OFL.txt` or `LICENSE.txt`), fetched from github.com/google/fonts. OFL fonts may be bundled and embedded in rendered video; they may not be sold on their own. The marketing site also serves subsetted woff2 copies (`web/public/site/fonts/`, built by `scripts/build_site_fonts.py`, each with its OFL licence copy alongside) of: Bricolage Grotesque, Figtree, Instrument Serif (italic), JetBrains Mono, and Noto Sans Arabic/Bengali/Devanagari/Gujarati/Gurmukhi/Kannada/Malayalam/Oriya/Tamil/Telugu (all OFL-1.1).

| Family | Licence | Licence file | Designer | Source |
|---|---|---|---|---|
| Aboreto | OFL-1.1 | fonts/aboreto/OFL.txt | Dominik Jáger | https://raw.githubusercontent.com/google/fonts/main/ofl/aboreto/ |
| Abril Fatface | OFL-1.1 | fonts/abrilfatface/OFL.txt | TypeTogether | https://raw.githubusercontent.com/google/fonts/main/ofl/abrilfatface/ |
| Akaya Kanadaka | OFL-1.1 | fonts/akayakanadaka/OFL.txt | Vaishnavi Murthy, Juan Luis Blanco | https://raw.githubusercontent.com/google/fonts/main/ofl/akayakanadaka/ |
| Akaya Telivigala | OFL-1.1 | fonts/akayatelivigala/OFL.txt | Vaishnavi Murthy, Juan Luis Blanco | https://raw.githubusercontent.com/google/fonts/main/ofl/akayatelivigala/ |
| Alex Brush | OFL-1.1 | fonts/alexbrush/OFL.txt | Robert Leuschke | https://raw.githubusercontent.com/google/fonts/main/ofl/alexbrush/ |
| Alfa Slab One | OFL-1.1 | fonts/alfaslabone/OFL.txt | JM Solé | https://raw.githubusercontent.com/google/fonts/main/ofl/alfaslabone/ |
| Allura | OFL-1.1 | fonts/allura/OFL.txt | Robert Leuschke | https://raw.githubusercontent.com/google/fonts/main/ofl/allura/ |
| Almendra | OFL-1.1 | fonts/almendra/OFL.txt | Ana Sanfelippo | https://raw.githubusercontent.com/google/fonts/main/ofl/almendra/ |
| Amita | OFL-1.1 | fonts/amita/OFL.txt | Eduardo Tunni, Brian Bonislawsky | https://raw.githubusercontent.com/google/fonts/main/ofl/amita/ |
| Anek Bangla | OFL-1.1 | fonts/anekbangla/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekbangla/ |
| Anek Devanagari | OFL-1.1 | fonts/anekdevanagari/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekdevanagari/ |
| Anek Gujarati | OFL-1.1 | fonts/anekgujarati/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekgujarati/ |
| Anek Gurmukhi | OFL-1.1 | fonts/anekgurmukhi/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekgurmukhi/ |
| Anek Kannada | OFL-1.1 | fonts/anekkannada/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekkannada/ |
| Anek Malayalam | OFL-1.1 | fonts/anekmalayalam/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekmalayalam/ |
| Anek Odia | OFL-1.1 | fonts/anekodia/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anekodia/ |
| Anek Tamil | OFL-1.1 | fonts/anektamil/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anektamil/ |
| Anek Telugu | OFL-1.1 | fonts/anektelugu/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/anektelugu/ |
| Anton | OFL-1.1 | fonts/anton/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/anton/ |
| Architects Daughter | OFL-1.1 | fonts/architectsdaughter/OFL.txt | Kimberly Geswein | https://raw.githubusercontent.com/google/fonts/main/ofl/architectsdaughter/ |
| Archivo Black | OFL-1.1 | fonts/archivoblack/OFL.txt | Omnibus-Type | https://raw.githubusercontent.com/google/fonts/main/ofl/archivoblack/ |
| Arima | OFL-1.1 | fonts/arima/OFL.txt | Natanael Gama, Joana Correia, Rosalie Wagner | https://raw.githubusercontent.com/google/fonts/main/ofl/arima/ |
| Arvo | OFL-1.1 | fonts/arvo/OFL.txt | Anton Koovit | https://raw.githubusercontent.com/google/fonts/main/ofl/arvo/ |
| Atkinson Hyperlegible | OFL-1.1 | fonts/atkinsonhyperlegible/OFL.txt | Braille Institute, Applied Design Works, Elliott Scott, Megan Eiswerth, Linus Boman, Theodore Petrosky | https://raw.githubusercontent.com/google/fonts/main/ofl/atkinsonhyperlegible/ |
| Atma | OFL-1.1 | fonts/atma/OFL.txt | Black Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/atma/ |
| Bagel Fat One | OFL-1.1 | fonts/bagelfatone/OFL.txt | Kyungwon Kim, JAMO | https://raw.githubusercontent.com/google/fonts/main/ofl/bagelfatone/ |
| Baloo 2 | OFL-1.1 | fonts/baloo2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloo2/ |
| Baloo Bhai 2 | OFL-1.1 | fonts/baloobhai2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloobhai2/ |
| Baloo Bhaina 2 | OFL-1.1 | fonts/baloobhaina2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloobhaina2/ |
| Baloo Chettan 2 | OFL-1.1 | fonts/baloochettan2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloochettan2/ |
| Baloo Da 2 | OFL-1.1 | fonts/balooda2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/balooda2/ |
| Baloo Paaji 2 | OFL-1.1 | fonts/baloopaaji2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloopaaji2/ |
| Baloo Tamma 2 | OFL-1.1 | fonts/balootamma2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/balootamma2/ |
| Baloo Tammudu 2 | OFL-1.1 | fonts/balootammudu2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/balootammudu2/ |
| Baloo Thambi 2 | OFL-1.1 | fonts/baloothambi2/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/baloothambi2/ |
| Bangers | OFL-1.1 | fonts/bangers/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/bangers/ |
| Bebas Neue | OFL-1.1 | fonts/bebasneue/OFL.txt | Ryoichi Tsunekawa | https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/ |
| Bevan | OFL-1.1 | fonts/bevan/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/bevan/ |
| Big Shoulders Display | OFL-1.1 | fonts/bigshouldersdisplay/OFL.txt | Patric King | https://raw.githubusercontent.com/google/fonts/main/ofl/bigshouldersdisplay/ |
| Black Ops One | OFL-1.1 | fonts/blackopsone/OFL.txt | James Grieshaber, Eben Sorkin | https://raw.githubusercontent.com/google/fonts/main/ofl/blackopsone/ |
| Bodoni Moda | OFL-1.1 | fonts/bodonimoda/OFL.txt | Owen Earl | https://raw.githubusercontent.com/google/fonts/main/ofl/bodonimoda/ |
| Bricolage Grotesque | OFL-1.1 | fonts/bricolagegrotesque/OFL.txt | Mathieu Triay | https://raw.githubusercontent.com/google/fonts/main/ofl/bricolagegrotesque/ |
| Bungee | OFL-1.1 | fonts/bungee/OFL.txt | David Jonathan Ross | https://raw.githubusercontent.com/google/fonts/main/ofl/bungee/ |
| Bungee Inline | OFL-1.1 | fonts/bungeeinline/OFL.txt | David Jonathan Ross | https://raw.githubusercontent.com/google/fonts/main/ofl/bungeeinline/ |
| Catamaran | OFL-1.1 | fonts/catamaran/OFL.txt | Pria Ravichandran | https://raw.githubusercontent.com/google/fonts/main/ofl/catamaran/ |
| Caveat | OFL-1.1 | fonts/caveat/OFL.txt | Impallari Type | https://raw.githubusercontent.com/google/fonts/main/ofl/caveat/ |
| Caveat Brush | OFL-1.1 | fonts/caveatbrush/OFL.txt | Impallari Type | https://raw.githubusercontent.com/google/fonts/main/ofl/caveatbrush/ |
| Chewy | Apache-2.0 | fonts/chewy/LICENSE.txt | Sideshow | https://raw.githubusercontent.com/google/fonts/main/apache/chewy/ |
| Chilanka | OFL-1.1 | fonts/chilanka/OFL.txt | SMC, Santhosh Thottingal | https://raw.githubusercontent.com/google/fonts/main/ofl/chilanka/ |
| Cinzel | OFL-1.1 | fonts/cinzel/OFL.txt | Natanael Gama | https://raw.githubusercontent.com/google/fonts/main/ofl/cinzel/ |
| Cinzel Decorative | OFL-1.1 | fonts/cinzeldecorative/OFL.txt | Natanael Gama | https://raw.githubusercontent.com/google/fonts/main/ofl/cinzeldecorative/ |
| Cormorant Garamond | OFL-1.1 | fonts/cormorantgaramond/OFL.txt | Christian Thalmann | https://raw.githubusercontent.com/google/fonts/main/ofl/cormorantgaramond/ |
| Crimson Pro | OFL-1.1 | fonts/crimsonpro/OFL.txt | Jacques Le Bailly | https://raw.githubusercontent.com/google/fonts/main/ofl/crimsonpro/ |
| Dancing Script | OFL-1.1 | fonts/dancingscript/OFL.txt | Impallari Type | https://raw.githubusercontent.com/google/fonts/main/ofl/dancingscript/ |
| Dela Gothic One | OFL-1.1 | fonts/delagothicone/OFL.txt | artakana | https://raw.githubusercontent.com/google/fonts/main/ofl/delagothicone/ |
| Delicious Handrawn | OFL-1.1 | fonts/delicioushandrawn/OFL.txt | Agung Rohmat | https://raw.githubusercontent.com/google/fonts/main/ofl/delicioushandrawn/ |
| Diplomata | OFL-1.1 | fonts/diplomata/OFL.txt | Eduardo Tunni | https://raw.githubusercontent.com/google/fonts/main/ofl/diplomata/ |
| DM Sans | OFL-1.1 | fonts/dmsans/OFL.txt | Colophon Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/dmsans/ |
| DM Serif Display | OFL-1.1 | fonts/dmserifdisplay/OFL.txt | Colophon Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/ |
| EB Garamond | OFL-1.1 | fonts/ebgaramond/OFL.txt | Georg Duffner, Octavio Pardo | https://raw.githubusercontent.com/google/fonts/main/ofl/ebgaramond/ |
| Fascinate | OFL-1.1 | fonts/fascinate/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/fascinate/ |
| Federo | OFL-1.1 | fonts/federo/OFL.txt | Cyreal | https://raw.githubusercontent.com/google/fonts/main/ofl/federo/ |
| Figtree | OFL-1.1 | fonts/figtree/OFL.txt | Erik Kennedy | https://raw.githubusercontent.com/google/fonts/main/ofl/figtree/ |
| Fira Code | OFL-1.1 | fonts/firacode/OFL.txt | The Mozilla Foundation, Telefonica S.A., Nikita Prokopov | https://raw.githubusercontent.com/google/fonts/main/ofl/firacode/ |
| Forum | OFL-1.1 | fonts/forum/OFL.txt | Denis Masharov | https://raw.githubusercontent.com/google/fonts/main/ofl/forum/ |
| Fraunces | OFL-1.1 | fonts/fraunces/OFL.txt | Undercase Type, Phaedra Charles, Flavia Zimbardi | https://raw.githubusercontent.com/google/fonts/main/ofl/fraunces/ |
| Fredoka | OFL-1.1 | fonts/fredoka/OFL.txt | Milena Brandão, Hafontia | https://raw.githubusercontent.com/google/fonts/main/ofl/fredoka/ |
| Galada | OFL-1.1 | fonts/galada/OFL.txt | Black Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/galada/ |
| Gayathri | OFL-1.1 | fonts/gayathri/OFL.txt | SMC, Binoy Dominic | https://raw.githubusercontent.com/google/fonts/main/ofl/gayathri/ |
| Geist | OFL-1.1 | fonts/geist/OFL.txt | Andrés Briganti, Mateo Zaragoza, Guillermo Rauch, Evil Rabbit, José Rago, Facundo Santana | https://raw.githubusercontent.com/google/fonts/main/ofl/geist/ |
| Gidugu | OFL-1.1 | fonts/gidugu/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/gidugu/ |
| Gloock | OFL-1.1 | fonts/gloock/OFL.txt | Duarte Pinto | https://raw.githubusercontent.com/google/fonts/main/ofl/gloock/ |
| Gloria Hallelujah | OFL-1.1 | fonts/gloriahallelujah/OFL.txt | Kimberly Geswein | https://raw.githubusercontent.com/google/fonts/main/ofl/gloriahallelujah/ |
| Gochi Hand | OFL-1.1 | fonts/gochihand/OFL.txt | HT Fonts | https://raw.githubusercontent.com/google/fonts/main/ofl/gochihand/ |
| Gotu | OFL-1.1 | fonts/gotu/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/gotu/ |
| Great Vibes | OFL-1.1 | fonts/greatvibes/OFL.txt | Robert Leuschke | https://raw.githubusercontent.com/google/fonts/main/ofl/greatvibes/ |
| Gulzar | OFL-1.1 | fonts/gulzar/OFL.txt | Borna Izadpanah, Fiona Ross, Alice Savoie, Simon Cozens | https://raw.githubusercontent.com/google/fonts/main/ofl/gulzar/ |
| Gurajada | OFL-1.1 | fonts/gurajada/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/gurajada/ |
| Hind | OFL-1.1 | fonts/hind/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/hind/ |
| Hind Guntur | OFL-1.1 | fonts/hindguntur/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/hindguntur/ |
| Hind Madurai | OFL-1.1 | fonts/hindmadurai/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/hindmadurai/ |
| Hind Siliguri | OFL-1.1 | fonts/hindsiliguri/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/hindsiliguri/ |
| Hind Vadodara | OFL-1.1 | fonts/hindvadodara/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/hindvadodara/ |
| Holtwood One SC | OFL-1.1 | fonts/holtwoodonesc/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/holtwoodonesc/ |
| Homemade Apple | Apache-2.0 | fonts/homemadeapple/LICENSE.txt | Font Diner | https://raw.githubusercontent.com/google/fonts/main/apache/homemadeapple/ |
| IBM Plex Mono | OFL-1.1 | fonts/ibmplexmono/OFL.txt | Mike Abbink, Bold Monday | https://raw.githubusercontent.com/google/fonts/main/ofl/ibmplexmono/ |
| IM Fell English | OFL-1.1 | fonts/imfellenglish/OFL.txt | Igino Marini | https://raw.githubusercontent.com/google/fonts/main/ofl/imfellenglish/ |
| Indie Flower | OFL-1.1 | fonts/indieflower/OFL.txt | Kimberly Geswein | https://raw.githubusercontent.com/google/fonts/main/ofl/indieflower/ |
| Instrument Serif | OFL-1.1 | fonts/instrumentserif/OFL.txt | Rodrigo Fuenzalida, Jordan Egstad | https://raw.githubusercontent.com/google/fonts/main/ofl/instrumentserif/ |
| Inter | OFL-1.1 | fonts/inter/OFL.txt | Rasmus Andersson | https://raw.githubusercontent.com/google/fonts/main/ofl/inter/ |
| JetBrains Mono | OFL-1.1 | fonts/jetbrainsmono/OFL.txt | JetBrains, Philipp Nurullin, Konstantin Bulenkov | https://raw.githubusercontent.com/google/fonts/main/ofl/jetbrainsmono/ |
| Josefin Slab | OFL-1.1 | fonts/josefinslab/OFL.txt | Santiago Orozco | https://raw.githubusercontent.com/google/fonts/main/ofl/josefinslab/ |
| Kalam | OFL-1.1 | fonts/kalam/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/kalam/ |
| Kaushan Script | OFL-1.1 | fonts/kaushanscript/OFL.txt | Impallari Type | https://raw.githubusercontent.com/google/fonts/main/ofl/kaushanscript/ |
| Kavivanar | OFL-1.1 | fonts/kavivanar/OFL.txt | Tharique Azeez | https://raw.githubusercontent.com/google/fonts/main/ofl/kavivanar/ |
| Khand | OFL-1.1 | fonts/khand/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/khand/ |
| Laila | OFL-1.1 | fonts/laila/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/laila/ |
| Lateef | OFL-1.1 | fonts/lateef/OFL.txt | SIL International | https://raw.githubusercontent.com/google/fonts/main/ofl/lateef/ |
| Lexend | OFL-1.1 | fonts/lexend/OFL.txt | Bonnie Shaver-Troup, Thomas Jockin, Santiago Orozco, Héctor Gómez, Superunion | https://raw.githubusercontent.com/google/fonts/main/ofl/lexend/ |
| Libre Bodoni | OFL-1.1 | fonts/librebodoni/OFL.txt | Pablo Impallari, Rodrigo Fuenzalida | https://raw.githubusercontent.com/google/fonts/main/ofl/librebodoni/ |
| Libre Caslon Text | OFL-1.1 | fonts/librecaslontext/OFL.txt | Pablo Impallari | https://raw.githubusercontent.com/google/fonts/main/ofl/librecaslontext/ |
| Lilita One | OFL-1.1 | fonts/lilitaone/OFL.txt | Juan Montoreano | https://raw.githubusercontent.com/google/fonts/main/ofl/lilitaone/ |
| Limelight | OFL-1.1 | fonts/limelight/OFL.txt | Nicole Fally, Sorkin Type | https://raw.githubusercontent.com/google/fonts/main/ofl/limelight/ |
| Lora | OFL-1.1 | fonts/lora/OFL.txt | Cyreal | https://raw.githubusercontent.com/google/fonts/main/ofl/lora/ |
| Luckiest Guy | Apache-2.0 | fonts/luckiestguy/LICENSE.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/apache/luckiestguy/ |
| Macondo | OFL-1.1 | fonts/macondo/OFL.txt | John Vargas Beltrán | https://raw.githubusercontent.com/google/fonts/main/ofl/macondo/ |
| Mallanna | OFL-1.1 | fonts/mallanna/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/mallanna/ |
| Mandali | OFL-1.1 | fonts/mandali/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/mandali/ |
| Manjari | OFL-1.1 | fonts/manjari/OFL.txt | Santhosh Thottingal | https://raw.githubusercontent.com/google/fonts/main/ofl/manjari/ |
| Manrope | OFL-1.1 | fonts/manrope/OFL.txt | Mikhail Sharanda | https://raw.githubusercontent.com/google/fonts/main/ofl/manrope/ |
| Marcellus | OFL-1.1 | fonts/marcellus/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/marcellus/ |
| Marcellus SC | OFL-1.1 | fonts/marcellussc/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/marcellussc/ |
| Marck Script | OFL-1.1 | fonts/marckscript/OFL.txt | Denis Masharov | https://raw.githubusercontent.com/google/fonts/main/ofl/marckscript/ |
| Martel | OFL-1.1 | fonts/martel/OFL.txt | Dan Reynolds | https://raw.githubusercontent.com/google/fonts/main/ofl/martel/ |
| Meera Inimai | OFL-1.1 | fonts/meerainimai/OFL.txt | SMC | https://raw.githubusercontent.com/google/fonts/main/ofl/meerainimai/ |
| Mina | OFL-1.1 | fonts/mina/OFL.txt | Suman Bhandary, Natanael Gama, Mooniak | https://raw.githubusercontent.com/google/fonts/main/ofl/mina/ |
| Mogra | OFL-1.1 | fonts/mogra/OFL.txt | Lipi Raval | https://raw.githubusercontent.com/google/fonts/main/ofl/mogra/ |
| Monoton | OFL-1.1 | fonts/monoton/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/monoton/ |
| Montserrat | OFL-1.1 | fonts/montserrat/OFL.txt | Julieta Ulanovsky, Sol Matas, Juan Pablo del Peral, Jacques Le Bailly | https://raw.githubusercontent.com/google/fonts/main/ofl/montserrat/ |
| Mukta | OFL-1.1 | fonts/mukta/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/mukta/ |
| Mukta Malar | OFL-1.1 | fonts/muktamalar/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/muktamalar/ |
| Mukta Vaani | OFL-1.1 | fonts/muktavaani/OFL.txt | Ek Type | https://raw.githubusercontent.com/google/fonts/main/ofl/muktavaani/ |
| Mynerve | OFL-1.1 | fonts/mynerve/OFL.txt | Carolina Short | https://raw.githubusercontent.com/google/fonts/main/ofl/mynerve/ |
| Noto Naskh Arabic | OFL-1.1 | fonts/notonaskharabic/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notonaskharabic/ |
| Noto Nastaliq Urdu | OFL-1.1 | fonts/notonastaliqurdu/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notonastaliqurdu/ |
| Noto Sans | OFL-1.1 | fonts/notosans/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/ |
| Noto Sans Arabic | OFL-1.1 | fonts/notosansarabic/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansarabic/ |
| Noto Sans Bengali | OFL-1.1 | fonts/notosansbengali/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansbengali/ |
| Noto Sans Devanagari | OFL-1.1 | fonts/notosansdevanagari/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansdevanagari/ |
| Noto Sans Egyptian Hieroglyphs | OFL-1.1 | fonts/notosansegyptianhieroglyphs/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansegyptianhieroglyphs/ |
| Noto Sans Gujarati | OFL-1.1 | fonts/notosansgujarati/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansgujarati/ |
| Noto Sans Gurmukhi | OFL-1.1 | fonts/notosansgurmukhi/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansgurmukhi/ |
| Noto Sans Kannada | OFL-1.1 | fonts/notosanskannada/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosanskannada/ |
| Noto Sans Malayalam | OFL-1.1 | fonts/notosansmalayalam/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansmalayalam/ |
| Noto Sans Oriya | OFL-1.1 | fonts/notosansoriya/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosansoriya/ |
| Noto Sans Tamil | OFL-1.1 | fonts/notosanstamil/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosanstamil/ |
| Noto Sans Telugu | OFL-1.1 | fonts/notosanstelugu/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notosanstelugu/ |
| Noto Serif Bengali | OFL-1.1 | fonts/notoserifbengali/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notoserifbengali/ |
| Noto Serif Devanagari | OFL-1.1 | fonts/notoserifdevanagari/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notoserifdevanagari/ |
| Noto Serif Tamil | OFL-1.1 | fonts/notoseriftamil/OFL.txt | Google | https://raw.githubusercontent.com/google/fonts/main/ofl/notoseriftamil/ |
| NTR | OFL-1.1 | fonts/ntr/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/ntr/ |
| Onest | OFL-1.1 | fonts/onest/OFL.txt | Dmitri Voloshin, Andrey Kudryavtsev | https://raw.githubusercontent.com/google/fonts/main/ofl/onest/ |
| Outfit | OFL-1.1 | fonts/outfit/OFL.txt | Smartsheet Inc, Rodrigo Fuenzalida | https://raw.githubusercontent.com/google/fonts/main/ofl/outfit/ |
| Pacifico | OFL-1.1 | fonts/pacifico/OFL.txt | Vernon Adams, Jacques Le Bailly, Botjo Nikoltchev, Ani Petrova | https://raw.githubusercontent.com/google/fonts/main/ofl/pacifico/ |
| Patrick Hand | OFL-1.1 | fonts/patrickhand/OFL.txt | Patrick Wagesreiter | https://raw.githubusercontent.com/google/fonts/main/ofl/patrickhand/ |
| Pavanam | OFL-1.1 | fonts/pavanam/OFL.txt | Tharique Azeez | https://raw.githubusercontent.com/google/fonts/main/ofl/pavanam/ |
| Paytone One | OFL-1.1 | fonts/paytoneone/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/paytoneone/ |
| Permanent Marker | Apache-2.0 | fonts/permanentmarker/LICENSE.txt | Font Diner | https://raw.githubusercontent.com/google/fonts/main/apache/permanentmarker/ |
| Philosopher | OFL-1.1 | fonts/philosopher/OFL.txt | Jovanny Lemonad | https://raw.githubusercontent.com/google/fonts/main/ofl/philosopher/ |
| Pirata One | OFL-1.1 | fonts/pirataone/OFL.txt | Rodrigo Fuenzalida, Nicolas Massi | https://raw.githubusercontent.com/google/fonts/main/ofl/pirataone/ |
| Playfair Display | OFL-1.1 | fonts/playfairdisplay/OFL.txt | Claus Eggers Sørensen | https://raw.githubusercontent.com/google/fonts/main/ofl/playfairdisplay/ |
| Plus Jakarta Sans | OFL-1.1 | fonts/plusjakartasans/OFL.txt | Tokotype | https://raw.githubusercontent.com/google/fonts/main/ofl/plusjakartasans/ |
| Poiret One | OFL-1.1 | fonts/poiretone/OFL.txt | Denis Masharov | https://raw.githubusercontent.com/google/fonts/main/ofl/poiretone/ |
| Poppins | OFL-1.1 | fonts/poppins/OFL.txt | Indian Type Foundry, Jonny Pinhorn, Ninad Kale | https://raw.githubusercontent.com/google/fonts/main/ofl/poppins/ |
| Press Start 2P | OFL-1.1 | fonts/pressstart2p/OFL.txt | CodeMan38 | https://raw.githubusercontent.com/google/fonts/main/ofl/pressstart2p/ |
| Rajdhani | OFL-1.1 | fonts/rajdhani/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/rajdhani/ |
| Ramabhadra | OFL-1.1 | fonts/ramabhadra/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/ramabhadra/ |
| Rasa | OFL-1.1 | fonts/rasa/OFL.txt | Rosetta, Anna Giedryś, David Březina | https://raw.githubusercontent.com/google/fonts/main/ofl/rasa/ |
| Righteous | OFL-1.1 | fonts/righteous/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/righteous/ |
| Roboto | OFL-1.1 | fonts/roboto/OFL.txt | Christian Robertson, ParaType, Font Bureau | https://raw.githubusercontent.com/google/fonts/main/ofl/roboto/ |
| Rock Salt | Apache-2.0 | fonts/rocksalt/LICENSE.txt | Sideshow | https://raw.githubusercontent.com/google/fonts/main/apache/rocksalt/ |
| Rokkitt | OFL-1.1 | fonts/rokkitt/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/rokkitt/ |
| Rozha One | OFL-1.1 | fonts/rozhaone/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/rozhaone/ |
| Rubik Bubbles | OFL-1.1 | fonts/rubikbubbles/OFL.txt | NaN, Luke Prowse | https://raw.githubusercontent.com/google/fonts/main/ofl/rubikbubbles/ |
| Rubik Glitch | OFL-1.1 | fonts/rubikglitch/OFL.txt | NaN, Luke Prowse | https://raw.githubusercontent.com/google/fonts/main/ofl/rubikglitch/ |
| Russo One | OFL-1.1 | fonts/russoone/OFL.txt | Jovanny Lemonad | https://raw.githubusercontent.com/google/fonts/main/ofl/russoone/ |
| Rye | OFL-1.1 | fonts/rye/OFL.txt | Nicole Fally | https://raw.githubusercontent.com/google/fonts/main/ofl/rye/ |
| Sacramento | OFL-1.1 | fonts/sacramento/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/sacramento/ |
| Sahitya | OFL-1.1 | fonts/sahitya/OFL.txt | Juan Pablo del Peral | https://raw.githubusercontent.com/google/fonts/main/ofl/sahitya/ |
| Sancreek | OFL-1.1 | fonts/sancreek/OFL.txt | Vernon Adams | https://raw.githubusercontent.com/google/fonts/main/ofl/sancreek/ |
| Satisfy | Apache-2.0 | fonts/satisfy/LICENSE.txt | Sideshow | https://raw.githubusercontent.com/google/fonts/main/apache/satisfy/ |
| Shadows Into Light | OFL-1.1 | fonts/shadowsintolight/OFL.txt | Kimberly Geswein | https://raw.githubusercontent.com/google/fonts/main/ofl/shadowsintolight/ |
| Shrikhand | OFL-1.1 | fonts/shrikhand/OFL.txt | Jonny Pinhorn | https://raw.githubusercontent.com/google/fonts/main/ofl/shrikhand/ |
| Silkscreen | OFL-1.1 | fonts/silkscreen/OFL.txt | Jason Kottke | https://raw.githubusercontent.com/google/fonts/main/ofl/silkscreen/ |
| Sora | OFL-1.1 | fonts/sora/OFL.txt | Jonathan Barnbrook, Julián Moncada | https://raw.githubusercontent.com/google/fonts/main/ofl/sora/ |
| Source Serif 4 | OFL-1.1 | fonts/sourceserif4/OFL.txt | Frank Grießhammer | https://raw.githubusercontent.com/google/fonts/main/ofl/sourceserif4/ |
| Space Grotesk | OFL-1.1 | fonts/spacegrotesk/OFL.txt | Florian Karsten | https://raw.githubusercontent.com/google/fonts/main/ofl/spacegrotesk/ |
| Space Mono | OFL-1.1 | fonts/spacemono/OFL.txt | Colophon Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/spacemono/ |
| Suranna | OFL-1.1 | fonts/suranna/OFL.txt | Purushoth Kumar Guttula | https://raw.githubusercontent.com/google/fonts/main/ofl/suranna/ |
| Syne | OFL-1.1 | fonts/syne/OFL.txt | Bonjour Monde, Lucas Descroix, George Triantafyllakos | https://raw.githubusercontent.com/google/fonts/main/ofl/syne/ |
| Teko | OFL-1.1 | fonts/teko/OFL.txt | Indian Type Foundry | https://raw.githubusercontent.com/google/fonts/main/ofl/teko/ |
| Tenali Ramakrishna | OFL-1.1 | fonts/tenaliramakrishna/OFL.txt | Appaji Ambarisha Darbha | https://raw.githubusercontent.com/google/fonts/main/ofl/tenaliramakrishna/ |
| Tilt Warp | OFL-1.1 | fonts/tiltwarp/OFL.txt | Andy Clymer | https://raw.githubusercontent.com/google/fonts/main/ofl/tiltwarp/ |
| Tiro Bangla | OFL-1.1 | fonts/tirobangla/OFL.txt | Tiro Typeworks, John Hudson, Fiona Ross, Neelakash Kshetrimayum | https://raw.githubusercontent.com/google/fonts/main/ofl/tirobangla/ |
| Tiro Devanagari Hindi | OFL-1.1 | fonts/tirodevanagarihindi/OFL.txt | Tiro Typeworks, John Hudson, Fiona Ross, Paul Hanslow | https://raw.githubusercontent.com/google/fonts/main/ofl/tirodevanagarihindi/ |
| Tiro Gurmukhi | OFL-1.1 | fonts/tirogurmukhi/OFL.txt | Tiro Typeworks, John Hudson, Fiona Ross, Paul Hanslow | https://raw.githubusercontent.com/google/fonts/main/ofl/tirogurmukhi/ |
| Tiro Kannada | OFL-1.1 | fonts/tirokannada/OFL.txt | Tiro Typeworks, John Hudson, Fiona Ross, Kaja Słojewska | https://raw.githubusercontent.com/google/fonts/main/ofl/tirokannada/ |
| Tiro Tamil | OFL-1.1 | fonts/tirotamil/OFL.txt | Tiro Typeworks, Fernando Mello, Fiona Ross, Kaja Słojewska | https://raw.githubusercontent.com/google/fonts/main/ofl/tirotamil/ |
| Tiro Telugu | OFL-1.1 | fonts/tirotelugu/OFL.txt | Tiro Typeworks, John Hudson, Fiona Ross, Kaja Słojewska | https://raw.githubusercontent.com/google/fonts/main/ofl/tirotelugu/ |
| Titan One | OFL-1.1 | fonts/titanone/OFL.txt | Rodrigo Fuenzalida | https://raw.githubusercontent.com/google/fonts/main/ofl/titanone/ |
| Ultra | Apache-2.0 | fonts/ultra/LICENSE.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/apache/ultra/ |
| Unbounded | OFL-1.1 | fonts/unbounded/OFL.txt | NaN | https://raw.githubusercontent.com/google/fonts/main/ofl/unbounded/ |
| Uncial Antiqua | OFL-1.1 | fonts/uncialantiqua/OFL.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/ofl/uncialantiqua/ |
| UnifrakturMaguntia | OFL-1.1 | fonts/unifrakturmaguntia/OFL.txt | j. \'mach\' wust | https://raw.githubusercontent.com/google/fonts/main/ofl/unifrakturmaguntia/ |
| VT323 | OFL-1.1 | fonts/vt323/OFL.txt | Peter Hull | https://raw.githubusercontent.com/google/fonts/main/ofl/vt323/ |
| Work Sans | OFL-1.1 | fonts/worksans/OFL.txt | Wei Huang | https://raw.githubusercontent.com/google/fonts/main/ofl/worksans/ |
| Yatra One | OFL-1.1 | fonts/yatraone/OFL.txt | Catherine Leigh Schmidt | https://raw.githubusercontent.com/google/fonts/main/ofl/yatraone/ |
| Yellowtail | Apache-2.0 | fonts/yellowtail/LICENSE.txt | Astigmatic | https://raw.githubusercontent.com/google/fonts/main/apache/yellowtail/ |
| Young Serif | OFL-1.1 | fonts/youngserif/OFL.txt | Bastien Sozeau | https://raw.githubusercontent.com/google/fonts/main/ofl/youngserif/ |

## Rust crates (`engine/Cargo.lock`, 192 third-party packages)

`Linux` = resolved when building for x86_64/aarch64 Linux (includes dev- and build-dependencies); `no` = only pulled in for other platforms (e.g. Windows/macOS) and not compiled into Linux builds.

| Crate | Version | Licence | Linux | Repository |
|---|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | yes | https://github.com/oyvindln/adler2 |
| aho-corasick | 1.1.5 | Unlicense OR MIT | yes | https://github.com/BurntSushi/aho-corasick |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/anyhow |
| arrayref | 0.3.9 | BSD-2-Clause | yes | https://github.com/droundy/arrayref |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | yes | https://github.com/bluss/arrayvec |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | yes | https://github.com/smol-rs/atomic-waker |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | yes | https://github.com/aws/aws-lc-rs |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | yes | https://github.com/aws/aws-lc-rs |
| axum | 0.8.9 | MIT | yes | https://github.com/tokio-rs/axum |
| axum-core | 0.5.6 | MIT | yes | https://github.com/tokio-rs/axum |
| base64 | 0.23.1 | MIT OR Apache-2.0 | yes | https://github.com/marshallpierce/rust-base64 |
| bindgen | 0.72.1 | BSD-3-Clause | yes | https://github.com/rust-lang/rust-bindgen |
| bitflags | 1.3.2 | MIT/Apache-2.0 | yes | https://github.com/bitflags/bitflags |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | yes | https://github.com/bitflags/bitflags |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | no | https://github.com/fitzgen/bumpalo |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | yes | https://github.com/Lokathor/bytemuck |
| bytes | 1.12.2 | MIT | yes | https://github.com/tokio-rs/bytes |
| cc | 1.15.0 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/cc-rs |
| cexpr | 0.6.0 | Apache-2.0/MIT | yes | https://github.com/jethrogb/rust-cexpr |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/cfg-if |
| clang-sys | 1.9.1 | Apache-2.0 | yes | https://github.com/KyleMayes/clang-sys |
| cmake | 0.1.58 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/cmake-rs |
| cookie | 0.18.4 | MIT OR Apache-2.0 | yes | https://github.com/SergioBenitez/cookie-rs |
| cookie_store | 0.22.1 | MIT OR Apache-2.0 | yes | https://github.com/pfernie/cookie_store |
| core_maths | 0.1.1 | MIT | yes | https://github.com/robertbastian/core_maths |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | yes | https://github.com/srijs/rust-crc32fast |
| deranged | 0.5.9 | MIT OR Apache-2.0 | yes | https://github.com/jhpratt/deranged |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | yes | https://github.com/yaahc/displaydoc |
| document-features | 0.2.12 | MIT OR Apache-2.0 | yes | https://github.com/slint-ui/document-features |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | yes | https://gitlab.com/kornelski/dunce |
| either | 1.19.0 | MIT OR Apache-2.0 | yes | https://github.com/rayon-rs/either |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | yes | https://github.com/indexmap-rs/equivalent |
| errno | 0.3.15 | MIT OR Apache-2.0 | yes | https://github.com/lambda-fairy/rust-errno |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | yes | https://github.com/smol-rs/fastrand |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | yes | https://github.com/image-rs/fdeflate |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/cc-rs |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/flate2-rs |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | yes | https://github.com/servo/rust-url |
| fs_extra | 1.3.0 | MIT | yes | https://github.com/webdesus/fs_extra |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/futures-rs |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/futures-rs |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/futures-rs |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | yes | https://github.com/rust-random/getrandom |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | yes | https://github.com/rust-random/getrandom |
| glob | 0.3.4 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/glob |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/hashbrown |
| hound | 3.5.1 | Apache-2.0 | yes | https://github.com/ruuda/hound |
| http | 1.6.0 | MIT OR Apache-2.0 | yes | https://github.com/hyperium/http |
| http-body | 1.1.0 | MIT | yes | https://github.com/hyperium/http-body |
| http-body-util | 0.1.5 | MIT | yes | https://github.com/hyperium/http-body |
| httparse | 1.10.1 | MIT OR Apache-2.0 | yes | https://github.com/seanmonstar/httparse |
| httpdate | 1.0.4 | MIT OR Apache-2.0 | yes | https://github.com/pyfisch/httpdate |
| hyper | 1.13.1 | MIT | yes | https://github.com/hyperium/hyper |
| hyper-util | 0.1.22 | MIT | yes | https://github.com/hyperium/hyper-util |
| icu_collections | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_properties | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| icu_provider | 2.4.0 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| idna | 1.1.0 | MIT OR Apache-2.0 | yes | https://github.com/servo/rust-url/ |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | yes | https://github.com/hsivonen/idna_adapter |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | yes | https://github.com/indexmap-rs/indexmap |
| itertools | 0.13.0 | MIT OR Apache-2.0 | yes | https://github.com/rust-itertools/itertools |
| itoa | 1.0.19 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/itoa |
| jobserver | 0.1.36 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/jobserver-rs |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | no | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys |
| libc | 0.2.192 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/libc |
| libloading | 0.8.9 | ISC | yes | https://github.com/nagisa/rust_libloading/ |
| libm | 0.2.16 | MIT | yes | https://github.com/rust-lang/compiler-builtins |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | yes | https://github.com/sunfishcode/linux-raw-sys |
| litemap | 0.8.3 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| litrs | 1.1.0 | MIT OR Apache-2.0 | yes | https://github.com/LukasKalbertodt/litrs |
| log | 0.4.35 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/log |
| matchit | 0.8.4 | MIT AND BSD-3-Clause | yes | https://github.com/ibraheemdev/matchit |
| memchr | 2.8.4 | Unlicense OR MIT | yes | https://github.com/BurntSushi/memchr |
| mime | 0.3.18 | MIT OR Apache-2.0 | yes | https://github.com/hyperium/mime |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | yes | https://github.com/Alexhuszagh/minimal-lexical |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | yes | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | yes | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| mio | 1.2.6 | MIT | yes | https://github.com/tokio-rs/mio |
| nom | 7.1.3 | MIT | yes | https://github.com/Geal/nom |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | yes | https://github.com/jhpratt/num-conv |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | yes | https://github.com/matklad/once_cell |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | yes | https://github.com/servo/rust-url/ |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | yes | https://github.com/taiki-e/pin-project-lite |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/pkg-config-rs |
| png | 0.17.16 | MIT OR Apache-2.0 | yes | https://github.com/image-rs/image-png |
| potential_utf | 0.1.6 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | yes | https://github.com/jhpratt/powerfmt |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/prettyplease |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/proc-macro2 |
| quote | 1.0.47 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/quote |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | no | https://github.com/r-efi/r-efi |
| regex | 1.13.2 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/regex |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/regex |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/regex |
| ring | 0.17.14 | Apache-2.0 AND ISC | yes | https://github.com/briansmith/ring |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | yes | https://github.com/rust-lang/rustc-hash |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | yes | https://github.com/bytecodealliance/rustix |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | yes | https://github.com/rustls/rustls |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | yes | https://github.com/rustls/pki-types |
| rustls-webpki | 0.103.17 | ISC | yes | https://github.com/rustls/webpki |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | no | https://github.com/dtolnay/rustversion |
| rustybuzz | 0.20.1 | MIT | yes | https://github.com/harfbuzz/rustybuzz |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | yes | https://github.com/dtolnay/ryu |
| semver | 1.0.28 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/semver |
| serde | 1.0.230 | MIT OR Apache-2.0 | yes | https://github.com/serde-rs/serde |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | yes | https://github.com/serde-rs/serde |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | yes | https://github.com/serde-rs/serde |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | yes | https://github.com/serde-rs/json |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/path-to-error |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | yes | https://github.com/nox/serde_urlencoded |
| shlex | 1.3.0 | MIT OR Apache-2.0 | yes | https://github.com/comex/rust-shlex |
| shlex | 2.0.1 | MIT OR Apache-2.0 | yes | https://github.com/comex/rust-shlex |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | yes | https://github.com/vorner/signal-hook |
| simd-adler32 | 0.3.10 | MIT | yes | https://github.com/mcountryman/simd-adler32 |
| slab | 0.4.12 | MIT | yes | https://github.com/tokio-rs/slab |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | yes | https://github.com/smallvec/smallvec |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | yes | https://github.com/rust-lang/socket2 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | yes | https://github.com/storyyeller/stable_deref_trait |
| strict-num | 0.1.1 | MIT | yes | https://github.com/RazrFalcon/strict-num |
| subtle | 2.6.1 | BSD-3-Clause | yes | https://github.com/dalek-cryptography/subtle |
| syn | 2.0.119 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/syn |
| syn | 3.0.10 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/syn |
| sync_wrapper | 1.0.3 | Apache-2.0 | yes | https://github.com/Actyx/sync_wrapper |
| synstructure | 0.14.0 | MIT | yes | https://github.com/mystor/synstructure |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | yes | https://github.com/Stebalien/tempfile |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | yes | https://github.com/dtolnay/thiserror |
| time | 0.3.55 | MIT OR Apache-2.0 | yes | https://github.com/time-rs/time |
| time-core | 0.1.9 | MIT OR Apache-2.0 | yes | https://github.com/time-rs/time |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | yes | https://github.com/time-rs/time |
| tiny-skia | 0.11.4 | BSD-3-Clause | yes | https://github.com/RazrFalcon/tiny-skia |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | yes | https://github.com/RazrFalcon/tiny-skia/tree/master/path |
| tinystr | 0.8.5 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| tokio | 1.55.0 | MIT | yes | https://github.com/tokio-rs/tokio |
| tokio-macros | 2.7.2 | MIT | yes | https://github.com/tokio-rs/tokio |
| tower | 0.5.3 | MIT | yes | https://github.com/tower-rs/tower |
| tower-layer | 0.3.3 | MIT | yes | https://github.com/tower-rs/tower |
| tower-service | 0.3.3 | MIT | yes | https://github.com/tower-rs/tower |
| tracing | 0.1.45 | MIT | yes | https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.37 | MIT | yes | https://github.com/tokio-rs/tracing |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | yes | https://github.com/harfbuzz/ttf-parser |
| unicode-bidi-mirroring | 0.4.0 | MIT/Apache-2.0 | yes | https://github.com/RazrFalcon/unicode-bidi-mirroring |
| unicode-ccc | 0.4.0 | MIT/Apache-2.0 | yes | https://github.com/RazrFalcon/unicode-ccc |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | yes | https://github.com/dtolnay/unicode-ident |
| unicode-properties | 0.1.5 | (MIT OR Apache-2.0) AND Unicode-3.0 | yes | https://github.com/unicode-rs/unicode-properties |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 | yes | https://github.com/unicode-rs/unicode-script |
| untrusted | 0.9.0 | ISC | yes | https://github.com/briansmith/untrusted |
| ureq | 3.6.0 | MIT OR Apache-2.0 | yes | https://github.com/algesten/ureq |
| ureq-proto | 0.7.2 | MIT OR Apache-2.0 | yes | https://github.com/algesten/ureq-proto |
| url | 2.5.9 | MIT OR Apache-2.0 | yes | https://github.com/servo/rust-url |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | yes | https://github.com/algesten/utf8-zero |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | yes | https://github.com/hsivonen/utf8_iter |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | yes | https://github.com/hsivonen/utf_types |
| uuid | 1.30.0 | Apache-2.0 OR MIT | yes | https://github.com/uuid-rs/uuid |
| version_check | 0.9.5 | MIT/Apache-2.0 | yes | https://github.com/SergioBenitez/version_check |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | no | https://github.com/bytecodealliance/wasi |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | no | https://github.com/wasm-bindgen/wasm-bindgen |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | no | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | no | https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | no | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | yes | https://github.com/rustls/webpki-roots |
| whisper-rs | 0.16.0 | Unlicense | yes | https://codeberg.org/tazz4843/whisper-rs |
| whisper-rs-sys | 0.15.0 | Unlicense | yes | https://codeberg.org/tazz4843/whisper-rs |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | no | https://github.com/microsoft/windows-rs |
| writeable | 0.6.4 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| yoke | 0.8.4 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.4 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zerofrom | 0.1.8 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | yes | https://github.com/RustCrypto/utils |
| zerotrie | 0.2.5 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zerovec | 0.11.9 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.7 | Unicode-3.0 | yes | https://github.com/unicode-org/icu4x |
| zlib-rs | 0.6.10 | Zlib | yes | https://github.com/trifectatechfoundation/zlib-rs |
| zmij | 1.0.23 | MIT | yes | https://github.com/dtolnay/zmij |

## npm packages (`web/`, 763 installed)

Direct dependencies: `@opennextjs/cloudflare`, `@payloadcms/db-d1-sqlite`, `@payloadcms/db-postgres`, `@payloadcms/db-sqlite`, `@payloadcms/next`, `@payloadcms/richtext-lexical`, `@payloadcms/storage-r2`, `@payloadcms/ui`, `cross-env`, `dotenv`, `graphql`, `hash-wasm`, `jose`, `next`, `payload`, `react`, `react-dom`, `sharp`.

Direct devDependencies: `@playwright/test`, `@testing-library/react`, `@types/node`, `@types/react`, `@types/react-dom`, `@vitejs/plugin-react`, `eslint`, `eslint-config-next`, `jsdom`, `prettier`, `tsx`, `typescript`, `vite-tsconfig-paths`, `vitest`.

`Prod` = in the production dependency tree per `pnpm licenses list --prod`; others are dev/test tooling only.

| Package | Version | Licence | Prod |
|---|---|---|---|
| @acemir/cssom | 0.9.33 | MIT |  |
| @apidevtools/json-schema-ref-parser | 11.9.3 | MIT | yes |
| @asamuzakjp/css-color | 4.1.2 | MIT |  |
| @asamuzakjp/dom-selector | 6.8.1 | MIT |  |
| @asamuzakjp/nwsapi | 2.3.9 | MIT |  |
| @babel/code-frame | 7.29.20 | MIT | yes |
| @babel/compat-data | 7.29.17 | MIT | yes |
| @babel/core | 7.29.21 | MIT | yes |
| @babel/generator | 7.29.21 | MIT | yes |
| @babel/helper-compilation-targets | 7.29.17 | MIT | yes |
| @babel/helper-globals | 7.29.17 | MIT | yes |
| @babel/helper-module-imports | 7.29.17 | MIT | yes |
| @babel/helper-module-transforms | 7.29.20 | MIT | yes |
| @babel/helper-plugin-utils | 7.29.17 | MIT |  |
| @babel/helper-string-parser | 7.29.20 | MIT | yes |
| @babel/helper-validator-identifier | 7.29.20 | MIT | yes |
| @babel/helper-validator-option | 7.29.17 | MIT | yes |
| @babel/helpers | 7.29.20 | MIT | yes |
| @babel/parser | 7.29.21 | MIT | yes |
| @babel/plugin-transform-react-jsx-self | 7.29.7 | MIT |  |
| @babel/plugin-transform-react-jsx-source | 7.29.7 | MIT |  |
| @babel/runtime | 7.29.20 | MIT | yes |
| @babel/template | 7.29.17 | MIT | yes |
| @babel/traverse | 7.29.20 | MIT | yes |
| @babel/types | 7.29.20 | MIT | yes |
| @borewit/text-codec | 0.2.3 | MIT | yes |
| @csstools/color-helpers | 6.1.3 | MIT-0 |  |
| @csstools/css-calc | 3.4.4 | MIT |  |
| @csstools/css-color-parser | 4.2.8 | MIT |  |
| @csstools/css-parser-algorithms | 4.0.3 | MIT |  |
| @csstools/css-syntax-patches-for-csstree | 1.1.17 | MIT-0 |  |
| @csstools/css-tokenizer | 4.0.3 | MIT |  |
| @date-fns/tz | 1.2.0 | MIT | yes |
| @dnd-kit/accessibility | 3.1.1 | MIT | yes |
| @dnd-kit/core | 6.3.1 | MIT | yes |
| @dnd-kit/modifiers | 9.0.0 | MIT | yes |
| @dnd-kit/sortable | 10.0.0 | MIT | yes |
| @dnd-kit/utilities | 3.2.2 | MIT | yes |
| @drizzle-team/brocli | 0.10.2 | Apache-2.0 | yes |
| @emotion/babel-plugin | 11.13.5 | MIT | yes |
| @emotion/cache | 11.14.0 | MIT | yes |
| @emotion/hash | 0.9.2 | MIT | yes |
| @emotion/memoize | 0.9.0 | MIT | yes |
| @emotion/react | 11.14.0 | MIT | yes |
| @emotion/serialize | 1.3.3 | MIT | yes |
| @emotion/sheet | 1.4.0 | MIT | yes |
| @emotion/unitless | 0.10.0 | MIT | yes |
| @emotion/use-insertion-effect-with-fallbacks | 1.2.0 | MIT | yes |
| @emotion/utils | 1.4.2 | MIT | yes |
| @emotion/weak-memoize | 0.4.0 | MIT | yes |
| @esbuild-kit/core-utils | 3.3.2 | MIT | yes |
| @esbuild-kit/esm-loader | 2.6.5 | MIT | yes |
| @esbuild/linux-arm64 | 0.18.20 | MIT | yes |
| @esbuild/linux-arm64 | 0.25.12 | MIT | yes |
| @esbuild/linux-arm64 | 0.28.2 | MIT | yes |
| @eslint-community/eslint-utils | 4.10.1 | MIT |  |
| @eslint-community/eslint-utils | 4.9.1 | MIT |  |
| @eslint-community/regexpp | 4.12.4 | MIT |  |
| @eslint/config-array | 0.21.2 | Apache-2.0 |  |
| @eslint/config-helpers | 0.4.2 | Apache-2.0 |  |
| @eslint/core | 0.17.0 | Apache-2.0 |  |
| @eslint/eslintrc | 3.3.7 | MIT |  |
| @eslint/js | 9.39.5 | MIT |  |
| @eslint/object-schema | 2.1.7 | Apache-2.0 |  |
| @eslint/plugin-kit | 0.4.1 | Apache-2.0 |  |
| @exodus/bytes | 1.16.0 | MIT |  |
| @faceless-ui/modal | 3.0.0 | MIT | yes |
| @faceless-ui/scroll-info | 2.0.0 | MIT | yes |
| @faceless-ui/window-info | 3.0.1 | MIT | yes |
| @floating-ui/core | 1.8.1 | MIT | yes |
| @floating-ui/dom | 1.8.1 | MIT | yes |
| @floating-ui/react | 0.27.20 | MIT | yes |
| @floating-ui/react-dom | 2.1.10 | MIT | yes |
| @floating-ui/utils | 0.2.13 | MIT | yes |
| @humanfs/core | 0.19.2 | Apache-2.0 |  |
| @humanfs/node | 0.16.8 | Apache-2.0 |  |
| @humanfs/types | 0.15.0 | Apache-2.0 |  |
| @humanwhocodes/module-importer | 1.0.1 | Apache-2.0 |  |
| @humanwhocodes/retry | 0.4.3 | Apache-2.0 |  |
| @img/colour | 1.1.0 | MIT | yes |
| @img/sharp-libvips-linux-arm64 | 1.3.3 | LGPL-3.0-or-later | yes |
| @img/sharp-libvips-linux-arm64 | 1.3.5 | LGPL-3.0-or-later | yes |
| @img/sharp-linux-arm64 | 0.35.4 | Apache-2.0 | yes |
| @img/sharp-linux-arm64 | 0.35.6 | Apache-2.0 | yes |
| @isaacs/nonrecursive-glob-match | 1.1.9 | BlueOak-1.0.0 | yes |
| @jridgewell/gen-mapping | 0.3.13 | MIT | yes |
| @jridgewell/remapping | 2.3.5 | MIT | yes |
| @jridgewell/resolve-uri | 3.1.3 | MIT | yes |
| @jridgewell/sourcemap-codec | 1.6.0 | MIT | yes |
| @jridgewell/trace-mapping | 0.3.31 | MIT | yes |
| @jsdevtools/ono | 7.1.3 | MIT | yes |
| @lexical/a11y | 0.50.0 | MIT | yes |
| @lexical/clipboard | 0.50.0 | MIT | yes |
| @lexical/code-core | 0.50.0 | MIT | yes |
| @lexical/devtools-core | 0.50.0 | MIT | yes |
| @lexical/dragon | 0.50.0 | MIT | yes |
| @lexical/extension | 0.50.0 | MIT | yes |
| @lexical/hashtag | 0.50.0 | MIT | yes |
| @lexical/headless | 0.50.0 | MIT | yes |
| @lexical/history | 0.50.0 | MIT | yes |
| @lexical/html | 0.50.0 | MIT | yes |
| @lexical/internal | 0.50.0 | MIT | yes |
| @lexical/link | 0.50.0 | MIT | yes |
| @lexical/list | 0.50.0 | MIT | yes |
| @lexical/mark | 0.50.0 | MIT | yes |
| @lexical/markdown | 0.50.0 | MIT | yes |
| @lexical/overflow | 0.50.0 | MIT | yes |
| @lexical/plain-text | 0.50.0 | MIT | yes |
| @lexical/react | 0.50.0 | MIT | yes |
| @lexical/rich-text | 0.50.0 | MIT | yes |
| @lexical/selection | 0.50.0 | MIT | yes |
| @lexical/table | 0.50.0 | MIT | yes |
| @lexical/text | 0.50.0 | MIT | yes |
| @lexical/utils | 0.50.0 | MIT | yes |
| @lexical/yjs | 0.50.0 | MIT | yes |
| @libsql/client | 0.14.0 | MIT | yes |
| @libsql/core | 0.14.0 | MIT | yes |
| @libsql/hrana-client | 0.7.0 | MIT | yes |
| @libsql/isomorphic-fetch | 0.3.1 | MIT | yes |
| @libsql/isomorphic-ws | 0.1.5 | MIT | yes |
| @libsql/linux-arm64-gnu | 0.4.7 | MIT | yes |
| @monaco-editor/loader | 1.7.0 | MIT | yes |
| @monaco-editor/react | 4.7.0 | MIT | yes |
| @neon-rs/load | 0.0.4 | MIT | yes |
| @next/env | 15.5.31 | MIT | yes |
| @next/env | 16.4.6 | MIT | yes |
| @next/eslint-plugin-next | 16.4.6 | MIT |  |
| @next/swc-linux-arm64-gnu | 16.4.6 | MIT | yes |
| @nodelib/fs.scandir | 2.1.5 | MIT | yes |
| @nodelib/fs.stat | 2.0.5 | MIT | yes |
| @nodelib/fs.walk | 1.2.8 | MIT | yes |
| @nolyfill/is-core-module | 1.0.39 | MIT |  |
| @payloadcms/db-postgres | 3.97.0 | MIT | yes |
| @payloadcms/db-sqlite | 3.97.0 | MIT | yes |
| @payloadcms/drizzle | 3.97.0 | MIT | yes |
| @payloadcms/graphql | 3.97.0 | MIT | yes |
| @payloadcms/next | 3.97.0 | MIT | yes |
| @payloadcms/richtext-lexical | 3.97.0 | MIT | yes |
| @payloadcms/translations | 3.97.0 | MIT | yes |
| @payloadcms/ui | 3.97.0 | MIT | yes |
| @pinojs/redact | 0.4.0 | MIT | yes |
| @playwright/test | 1.63.0 | Apache-2.0 |  |
| @preact/signals-core | 1.15.0 | MIT | yes |
| @rolldown/pluginutils | 1.0.0-beta.11 | MIT |  |
| @rollup/rollup-linux-arm64-gnu | 4.71.1 | MIT |  |
| @rtsao/scc | 1.1.0 | MIT |  |
| @standard-schema/spec | 1.1.0 | MIT |  |
| @swc/helpers | 0.5.23 | Apache-2.0 | yes |
| @swc/helpers | 0.5.24 | Apache-2.0 | yes |
| @testing-library/dom | 10.4.2 | MIT |  |
| @testing-library/react | 16.3.0 | MIT |  |
| @tokenizer/inflate | 0.4.1 | MIT | yes |
| @tokenizer/token | 1.0.0 | MIT | yes |
| @types/acorn | 4.0.6 | MIT | yes |
| @types/aria-query | 5.0.4 | MIT |  |
| @types/babel__core | 7.20.5 | MIT |  |
| @types/babel__generator | 7.27.1 | MIT |  |
| @types/babel__template | 7.4.4 | MIT |  |
| @types/babel__traverse | 7.28.0 | MIT |  |
| @types/busboy | 1.5.4 | MIT | yes |
| @types/chai | 5.2.3 | MIT |  |
| @types/debug | 4.1.13 | MIT | yes |
| @types/deep-eql | 4.0.2 | MIT |  |
| @types/estree | 1.0.11 | MIT | yes |
| @types/estree-jsx | 1.0.5 | MIT | yes |
| @types/hast | 3.0.5 | MIT | yes |
| @types/json-schema | 7.0.15 | MIT | yes |
| @types/json5 | 0.0.29 | MIT |  |
| @types/lodash | 4.17.28 | MIT | yes |
| @types/mdast | 4.0.4 | MIT | yes |
| @types/ms | 2.1.0 | MIT | yes |
| @types/node | 22.19.9 | MIT | yes |
| @types/parse-json | 4.0.2 | MIT | yes |
| @types/pg | 8.20.0 | MIT | yes |
| @types/react | 19.2.14 | MIT | yes |
| @types/react-dom | 19.2.3 | MIT |  |
| @types/react-transition-group | 4.4.12 | MIT | yes |
| @types/trusted-types | 2.0.7 | MIT | yes |
| @types/unist | 2.0.11 | MIT | yes |
| @types/unist | 3.0.3 | MIT | yes |
| @types/whatwg-mimetype | 3.0.2 | MIT | yes |
| @types/ws | 8.18.2 | MIT | yes |
| @typescript-eslint/eslint-plugin | 8.77.0 | MIT |  |
| @typescript-eslint/parser | 8.77.0 | MIT |  |
| @typescript-eslint/project-service | 8.77.0 | MIT |  |
| @typescript-eslint/scope-manager | 8.77.0 | MIT |  |
| @typescript-eslint/tsconfig-utils | 8.77.0 | MIT |  |
| @typescript-eslint/type-utils | 8.77.0 | MIT |  |
| @typescript-eslint/types | 8.77.0 | MIT |  |
| @typescript-eslint/typescript-estree | 8.77.0 | MIT |  |
| @typescript-eslint/utils | 8.77.0 | MIT |  |
| @typescript-eslint/visitor-keys | 8.77.0 | MIT |  |
| @unrs/resolver-binding-linux-arm64-gnu | 1.13.0 | MIT |  |
| @vitejs/plugin-react | 4.5.2 | MIT |  |
| @vitest/expect | 4.0.18 | MIT |  |
| @vitest/mocker | 4.0.18 | MIT |  |
| @vitest/pretty-format | 4.0.18 | MIT |  |
| @vitest/runner | 4.0.18 | MIT |  |
| @vitest/snapshot | 4.0.18 | MIT |  |
| @vitest/spy | 4.0.18 | MIT |  |
| @vitest/utils | 4.0.18 | MIT |  |
| @vscode/diff | 0.0.2-145 | MIT | yes |
| acorn | 8.16.0 | MIT | yes |
| acorn | 8.19.2 | MIT | yes |
| acorn-jsx | 5.3.2 | MIT |  |
| agent-base | 7.1.4 | MIT |  |
| ajv | 6.15.0 | MIT |  |
| ajv | 8.18.0 | MIT | yes |
| ansi-regex | 5.0.1 | MIT | yes |
| ansi-styles | 4.3.0 | MIT |  |
| ansi-styles | 5.2.0 | MIT |  |
| anymatch | 3.1.3 | ISC | yes |
| argparse | 2.0.1 | Python-2.0 | yes |
| aria-query | 5.3.0 | Apache-2.0 |  |
| aria-query | 5.3.2 | Apache-2.0 |  |
| array-buffer-byte-length | 1.0.2 | MIT |  |
| array-includes | 3.2.1 | MIT |  |
| array.prototype.findlast | 1.2.5 | MIT |  |
| array.prototype.findlastindex | 1.2.6 | MIT |  |
| array.prototype.flat | 1.3.3 | MIT |  |
| array.prototype.flatmap | 1.3.3 | MIT |  |
| array.prototype.tosorted | 1.1.4 | MIT |  |
| arraybuffer.prototype.slice | 1.0.4 | MIT |  |
| assertion-error | 2.0.1 | MIT |  |
| ast-types-flow | 0.0.8 | MIT |  |
| async-function | 1.0.0 | MIT |  |
| atomic-sleep | 1.0.0 | MIT | yes |
| available-typed-arrays | 1.0.7 | MIT |  |
| axe-core | 4.14.1 | MPL-2.0 |  |
| axobject-query | 4.1.0 | Apache-2.0 |  |
| babel-plugin-macros | 3.1.0 | MIT | yes |
| balanced-match | 1.0.2 | MIT |  |
| balanced-match | 4.0.4 | MIT | yes |
| baseline-browser-mapping | 2.11.46 | Apache-2.0 | yes |
| bidi-js | 1.1.0 | MIT |  |
| binary-extensions | 2.3.0 | MIT | yes |
| body-scroll-lock | 4.0.0-beta.0 | MIT | yes |
| brace-expansion | 1.1.22 | MIT |  |
| brace-expansion | 5.1.6 | MIT | yes |
| braces | 3.0.3 | MIT | yes |
| browserslist | 4.30.0 | MIT | yes |
| buffer-from | 1.1.2 | MIT | yes |
| buffer-image-size | 0.6.4 | MIT | yes |
| busboy | 1.6.0 | MIT | yes |
| call-bind | 1.0.9 | MIT |  |
| call-bind-apply-helpers | 1.0.2 | MIT | yes |
| call-bound | 1.0.4 | MIT | yes |
| callsites | 3.1.0 | MIT | yes |
| caniuse-lite | 1.0.30001835 | CC-BY-4.0 | yes |
| ccount | 2.0.1 | MIT | yes |
| chai | 6.3.0 | MIT |  |
| chalk | 4.1.2 | MIT |  |
| character-entities | 2.0.2 | MIT | yes |
| character-entities-html4 | 2.1.0 | MIT | yes |
| character-entities-legacy | 3.0.0 | MIT | yes |
| character-reference-invalid | 2.0.1 | MIT | yes |
| charenc | 0.0.2 | BSD-3-Clause | yes |
| chokidar | 3.6.0 | MIT | yes |
| ci-info | 4.5.0 | MIT | yes |
| client-only | 0.0.1 | MIT | yes |
| clsx | 2.1.1 | MIT | yes |
| color-convert | 2.0.1 | MIT |  |
| color-name | 1.1.4 | MIT |  |
| colorette | 2.0.20 | MIT | yes |
| commander | 2.20.3 | MIT | yes |
| concat-map | 0.0.1 | MIT |  |
| console-table-printer | 2.12.1 | MIT | yes |
| convert-source-map | 1.9.0 | MIT | yes |
| convert-source-map | 2.0.0 | MIT | yes |
| cosmiconfig | 7.1.0 | MIT | yes |
| croner | 10.0.1 | MIT | yes |
| cross-env | 7.0.3 | MIT | yes |
| cross-spawn | 7.1.2 | MIT | yes |
| crypt | 0.0.2 | BSD-3-Clause | yes |
| css-tree | 3.2.1 | MIT |  |
| cssfilter | 0.0.10 | MIT | yes |
| cssstyle | 5.3.7 | MIT |  |
| csstype | 3.1.3 | MIT | yes |
| csstype | 3.2.4 | MIT | yes |
| damerau-levenshtein | 1.0.8 | BSD-2-Clause |  |
| data-uri-to-buffer | 4.0.1 | MIT | yes |
| data-urls | 7.0.0 | MIT |  |
| data-view-buffer | 1.0.2 | MIT |  |
| data-view-byte-length | 1.0.2 | MIT |  |
| data-view-byte-offset | 1.0.1 | MIT |  |
| dataloader | 2.2.3 | MIT | yes |
| date-fns | 3.6.0 | MIT | yes |
| date-fns | 4.1.0 | MIT | yes |
| dateformat | 4.6.3 | MIT | yes |
| debug | 3.2.7 | MIT |  |
| debug | 4.4.3 | MIT | yes |
| decimal.js | 10.6.0 | MIT |  |
| decode-named-character-reference | 1.3.0 | MIT | yes |
| deep-is | 0.1.4 | MIT |  |
| define-data-property | 1.1.4 | MIT |  |
| define-properties | 1.2.1 | MIT |  |
| dequal | 2.0.3 | MIT | yes |
| detect-libc | 2.0.2 | Apache-2.0 | yes |
| detect-libc | 2.1.2 | Apache-2.0 | yes |
| devlop | 1.1.0 | MIT | yes |
| doctrine | 2.1.0 | Apache-2.0 |  |
| dom-accessibility-api | 0.5.16 | MIT |  |
| dom-helpers | 5.2.1 | MIT | yes |
| dompurify | 3.4.17 | (MPL-2.0 OR Apache-2.0) | yes |
| dotenv | 16.4.7 | BSD-2-Clause | yes |
| drizzle-kit | 0.31.7 | MIT | yes |
| drizzle-orm | 0.45.2 | Apache-2.0 | yes |
| dunder-proto | 1.0.1 | MIT | yes |
| electron-to-chromium | 1.5.514 | ISC | yes |
| emoji-regex | 9.2.2 | MIT |  |
| end-of-stream | 1.4.5 | MIT | yes |
| entities | 7.0.1 | BSD-2-Clause | yes |
| entities | 9.0.0 | BSD-2-Clause |  |
| error-ex | 1.3.4 | MIT | yes |
| es-abstract | 1.24.2 | MIT |  |
| es-abstract-get | 1.0.0 | MIT |  |
| es-define-property | 1.0.1 | MIT | yes |
| es-errors | 1.3.0 | MIT | yes |
| es-iterator-helpers | 1.4.0 | MIT |  |
| es-module-lexer | 1.7.0 | MIT |  |
| es-object-atoms | 1.1.2 | MIT | yes |
| es-set-tostringtag | 2.1.0 | MIT |  |
| es-shim-unscopables | 1.1.0 | MIT |  |
| es-to-primitive | 1.3.4 | MIT |  |
| esbuild | 0.18.20 | MIT | yes |
| esbuild | 0.25.12 | MIT | yes |
| esbuild | 0.28.2 | MIT | yes |
| esbuild-register | 3.6.0 | MIT | yes |
| escalade | 3.2.0 | MIT | yes |
| escape-html | 1.0.3 | MIT | yes |
| escape-string-regexp | 4.0.0 | MIT | yes |
| eslint | 9.39.5 | MIT |  |
| eslint-config-next | 16.4.6 | MIT |  |
| eslint-import-resolver-node | 0.3.10 | MIT |  |
| eslint-import-resolver-typescript | 3.10.1 | ISC |  |
| eslint-module-utils | 2.14.0 | MIT |  |
| eslint-plugin-import | 2.32.0 | MIT |  |
| eslint-plugin-jsx-a11y | 6.10.2 | MIT |  |
| eslint-plugin-react | 7.37.5 | MIT |  |
| eslint-plugin-react-hooks | 7.1.1 | MIT |  |
| eslint-scope | 8.4.0 | BSD-2-Clause |  |
| eslint-visitor-keys | 3.4.3 | Apache-2.0 |  |
| eslint-visitor-keys | 4.2.1 | Apache-2.0 |  |
| eslint-visitor-keys | 5.0.1 | Apache-2.0 |  |
| espree | 10.4.0 | BSD-2-Clause |  |
| esquery | 1.7.0 | BSD-3-Clause |  |
| esrecurse | 4.3.0 | BSD-2-Clause |  |
| estraverse | 5.3.0 | BSD-2-Clause |  |
| estree-util-is-identifier-name | 3.0.0 | MIT | yes |
| estree-util-visit | 2.0.0 | MIT | yes |
| estree-walker | 3.0.3 | MIT |  |
| esutils | 2.0.3 | BSD-2-Clause |  |
| expect-type | 1.4.0 | Apache-2.0 |  |
| fast-copy | 3.1.0 | MIT | yes |
| fast-deep-equal | 3.1.3 | MIT | yes |
| fast-glob | 3.3.1 | MIT |  |
| fast-json-stable-stringify | 2.1.0 | MIT |  |
| fast-levenshtein | 2.0.6 | MIT |  |
| fast-safe-stringify | 2.1.1 | MIT | yes |
| fast-uri | 3.1.9 | BSD-3-Clause | yes |
| fastq | 1.20.5 | ISC | yes |
| fdir | 6.5.0 | MIT | yes |
| fetch-blob | 3.2.0 | MIT | yes |
| file-entry-cache | 8.0.0 | MIT |  |
| file-type | 21.3.4 | MIT | yes |
| fill-range | 7.1.1 | MIT | yes |
| find-root | 1.1.0 | MIT | yes |
| find-up | 5.0.0 | MIT |  |
| flat-cache | 4.0.1 | MIT |  |
| flatted | 3.6.1 | ISC |  |
| focus-trap | 7.5.4 | MIT | yes |
| for-each | 0.3.5 | MIT |  |
| formdata-polyfill | 4.0.10 | MIT | yes |
| function-bind | 1.1.2 | MIT | yes |
| function.prototype.name | 1.2.0 | MIT |  |
| functions-have-names | 1.2.3 | MIT |  |
| generator-function | 2.0.1 | MIT |  |
| gensync | 1.0.0-beta.2 | MIT | yes |
| get-intrinsic | 1.3.0 | MIT | yes |
| get-proto | 1.0.1 | MIT | yes |
| get-symbol-description | 1.1.0 | MIT |  |
| get-tsconfig | 4.14.8 | MIT | yes |
| get-tsconfig | 4.8.1 | MIT | yes |
| glob-parent | 5.1.2 | ISC | yes |
| glob-parent | 6.0.2 | ISC |  |
| globals | 14.0.0 | MIT |  |
| globals | 16.4.0 | MIT |  |
| globalthis | 1.0.4 | MIT |  |
| globrex | 0.1.2 | MIT |  |
| gopd | 1.2.0 | MIT | yes |
| graphql | 16.15.0 | MIT | yes |
| graphql-http | 1.23.3 | MIT | yes |
| graphql-playground-html | 1.6.30 | MIT | yes |
| graphql-scalars | 1.22.2 | MIT | yes |
| happy-dom | 20.14.6 | MIT | yes |
| has-bigints | 1.1.0 | MIT |  |
| has-flag | 4.0.0 | MIT | yes |
| has-property-descriptors | 1.0.2 | MIT |  |
| has-proto | 1.2.0 | MIT |  |
| has-symbols | 1.1.0 | MIT | yes |
| has-tostringtag | 1.0.2 | MIT |  |
| hasown | 2.0.4 | MIT | yes |
| help-me | 5.0.0 | MIT | yes |
| hermes-estree | 0.25.1 | MIT |  |
| hermes-parser | 0.25.1 | MIT |  |
| hoist-non-react-statics | 3.3.2 | BSD-3-Clause | yes |
| html-encoding-sniffer | 6.0.0 | MIT |  |
| http-proxy-agent | 7.0.2 | MIT |  |
| http-status | 2.1.0 | BSD-3-Clause | yes |
| https-proxy-agent | 7.0.6 | MIT |  |
| ieee754 | 1.2.1 | BSD-3-Clause | yes |
| ignore | 5.3.2 | MIT |  |
| ignore | 7.0.18 | MIT |  |
| image-dimensions | 2.5.1 | MIT | yes |
| immutable | 4.3.9 | MIT | yes |
| import-fresh | 3.3.1 | MIT | yes |
| imurmurhash | 0.1.4 | MIT | yes |
| internal-slot | 1.1.0 | MIT |  |
| ipaddr.js | 2.2.0 | MIT | yes |
| is-alphabetical | 2.0.1 | MIT | yes |
| is-alphanumerical | 2.0.1 | MIT | yes |
| is-array-buffer | 3.0.5 | MIT |  |
| is-arrayish | 0.2.1 | MIT | yes |
| is-async-function | 2.1.1 | MIT |  |
| is-bigint | 1.1.0 | MIT |  |
| is-binary-path | 2.1.0 | MIT | yes |
| is-boolean-object | 1.2.2 | MIT |  |
| is-buffer | 1.1.6 | MIT | yes |
| is-bun-module | 2.0.0 | MIT |  |
| is-callable | 1.2.7 | MIT |  |
| is-core-module | 2.19.0 | MIT | yes |
| is-data-view | 1.0.3 | MIT |  |
| is-date-object | 1.1.0 | MIT |  |
| is-decimal | 2.0.1 | MIT | yes |
| is-document.all | 1.0.0 | MIT |  |
| is-extglob | 2.1.1 | MIT | yes |
| is-finalizationregistry | 1.1.1 | MIT |  |
| is-generator-function | 1.1.2 | MIT |  |
| is-glob | 4.0.3 | MIT | yes |
| is-hexadecimal | 2.0.1 | MIT | yes |
| is-map | 2.0.3 | MIT |  |
| is-negative-zero | 2.0.3 | MIT |  |
| is-number | 7.0.0 | MIT | yes |
| is-number-object | 1.1.1 | MIT |  |
| is-potential-custom-element-name | 1.0.1 | MIT |  |
| is-regex | 1.2.1 | MIT |  |
| is-set | 2.0.3 | MIT |  |
| is-shared-array-buffer | 1.0.4 | MIT |  |
| is-string | 1.1.1 | MIT |  |
| is-symbol | 1.1.1 | MIT |  |
| is-typed-array | 1.1.15 | MIT |  |
| is-weakmap | 2.0.2 | MIT |  |
| is-weakref | 1.1.1 | MIT |  |
| is-weakset | 2.0.4 | MIT |  |
| isarray | 2.0.5 | MIT |  |
| isexe | 2.0.0 | ISC | yes |
| isomorphic.js | 0.2.5 | MIT | yes |
| iterator.prototype | 1.1.5 | MIT |  |
| jose | 5.10.0 | MIT | yes |
| joycon | 3.1.1 | MIT | yes |
| js-base64 | 3.9.11 | BSD-3-Clause | yes |
| js-tokens | 4.0.0 | MIT | yes |
| js-yaml | 4.3.3 | MIT | yes |
| jsdom | 28.0.0 | MIT |  |
| jsesc | 3.1.0 | MIT | yes |
| json-buffer | 3.0.1 | MIT |  |
| json-parse-even-better-errors | 2.3.1 | MIT | yes |
| json-schema-to-typescript | 15.0.3 | MIT | yes |
| json-schema-traverse | 0.4.1 | MIT |  |
| json-schema-traverse | 1.0.0 | MIT | yes |
| json-stable-stringify-without-jsonify | 1.0.1 | MIT |  |
| json5 | 1.0.2 | MIT |  |
| json5 | 2.2.3 | MIT | yes |
| jsox | 1.2.121 | MIT | yes |
| jsx-ast-utils | 3.3.5 | MIT |  |
| keyv | 4.5.4 | MIT |  |
| kleur | 3.0.3 | MIT | yes |
| language-subtag-registry | 0.3.23 | CC0-1.0 |  |
| language-tags | 1.0.9 | MIT |  |
| levn | 0.4.1 | MIT |  |
| lexical | 0.50.0 | MIT | yes |
| lib0 | 0.2.121 | MIT | yes |
| libsql | 0.4.7 | MIT | yes |
| lines-and-columns | 1.2.4 | MIT | yes |
| locate-path | 6.0.0 | MIT |  |
| lodash | 4.18.1 | MIT | yes |
| lodash.merge | 4.6.2 | MIT |  |
| longest-streak | 3.1.0 | MIT | yes |
| loose-envify | 1.4.0 | MIT | yes |
| lru-cache | 11.6.4 | BlueOak-1.0.0 | yes |
| lru-cache | 5.1.1 | ISC | yes |
| lz-string | 1.5.0 | MIT |  |
| magic-string | 0.30.21 | MIT |  |
| marked | 14.0.0 | MIT | yes |
| math-intrinsics | 1.1.0 | MIT | yes |
| md5 | 2.3.0 | BSD-3-Clause | yes |
| mdast-util-from-markdown | 2.0.2 | MIT | yes |
| mdast-util-mdx-jsx | 3.1.3 | MIT | yes |
| mdast-util-phrasing | 4.1.0 | MIT | yes |
| mdast-util-to-markdown | 2.2.6 | MIT | yes |
| mdast-util-to-string | 4.0.0 | MIT | yes |
| mdn-data | 2.27.1 | CC0-1.0 |  |
| memoize-one | 6.0.0 | MIT | yes |
| merge2 | 1.4.1 | MIT | yes |
| micromark | 4.0.3 | MIT | yes |
| micromark-core-commonmark | 2.0.4 | MIT | yes |
| micromark-extension-mdx-jsx | 3.0.1 | MIT | yes |
| micromark-factory-destination | 2.0.1 | MIT | yes |
| micromark-factory-label | 2.0.1 | MIT | yes |
| micromark-factory-mdx-expression | 2.0.3 | MIT | yes |
| micromark-factory-space | 2.1.0 | MIT | yes |
| micromark-factory-title | 2.0.1 | MIT | yes |
| micromark-factory-whitespace | 2.0.1 | MIT | yes |
| micromark-util-character | 2.1.1 | MIT | yes |
| micromark-util-chunked | 2.0.1 | MIT | yes |
| micromark-util-classify-character | 2.0.1 | MIT | yes |
| micromark-util-combine-extensions | 2.0.1 | MIT | yes |
| micromark-util-decode-numeric-character-reference | 2.0.2 | MIT | yes |
| micromark-util-decode-string | 2.0.1 | MIT | yes |
| micromark-util-edit-map | 1.0.0 | MIT | yes |
| micromark-util-encode | 2.0.1 | MIT | yes |
| micromark-util-events-to-acorn | 2.0.3 | MIT | yes |
| micromark-util-html-tag-name | 2.0.1 | MIT | yes |
| micromark-util-normalize-identifier | 2.0.1 | MIT | yes |
| micromark-util-resolve-all | 2.0.1 | MIT | yes |
| micromark-util-sanitize-uri | 2.0.1 | MIT | yes |
| micromark-util-subtokenize | 2.1.0 | MIT | yes |
| micromark-util-symbol | 2.0.1 | MIT | yes |
| micromark-util-types | 2.0.3 | MIT | yes |
| micromatch | 4.0.8 | MIT | yes |
| minimatch | 11.0.21 | BlueOak-1.0.0 | yes |
| minimatch | 3.1.5 | ISC |  |
| minimist | 1.2.8 | MIT | yes |
| monaco-editor | 0.58.0 | MIT | yes |
| ms | 2.1.3 | MIT | yes |
| nanoid | 3.3.20 | MIT | yes |
| napi-postinstall | 0.3.8 | MIT |  |
| natural-compare | 1.4.0 | MIT |  |
| next | 16.4.6 | MIT | yes |
| node-domexception | 1.0.0 | MIT | yes |
| node-exports-info | 1.6.2 | MIT |  |
| node-fetch | 3.3.2 | MIT | yes |
| node-releases | 2.0.70 | MIT | yes |
| normalize-path | 3.0.0 | MIT | yes |
| object-assign | 4.1.1 | MIT | yes |
| object-inspect | 1.14.0 | MIT | yes |
| object-keys | 1.1.1 | MIT |  |
| object-to-formdata | 4.5.1 | MIT | yes |
| object.assign | 4.1.7 | MIT |  |
| object.entries | 1.1.9 | MIT |  |
| object.fromentries | 2.0.8 | MIT |  |
| object.groupby | 1.0.3 | MIT |  |
| object.values | 1.2.1 | MIT |  |
| obug | 2.2.1 | MIT |  |
| on-exit-leak-free | 2.1.2 | MIT | yes |
| once | 1.4.0 | ISC | yes |
| optionator | 0.9.4 | MIT |  |
| own-keys | 1.0.2 | MIT |  |
| p-limit | 3.1.0 | MIT |  |
| p-locate | 5.0.0 | MIT |  |
| parent-module | 1.0.1 | MIT | yes |
| parse-entities | 4.0.2 | MIT | yes |
| parse-json | 5.2.0 | MIT | yes |
| parse5 | 8.1.1 | MIT |  |
| path-exists | 4.0.0 | MIT |  |
| path-key | 3.1.1 | MIT | yes |
| path-parse | 1.0.7 | MIT | yes |
| path-to-regexp | 6.3.0 | MIT | yes |
| path-type | 4.0.0 | MIT | yes |
| pathe | 2.0.3 | MIT | yes |
| payload | 3.97.0 | MIT | yes |
| pg | 8.20.0 | MIT | yes |
| pg-cloudflare | 1.4.1 | MIT | yes |
| pg-connection-string | 2.14.1 | MIT | yes |
| pg-int8 | 1.0.1 | ISC | yes |
| pg-pool | 3.14.0 | MIT | yes |
| pg-protocol | 1.16.1 | MIT | yes |
| pg-types | 2.2.0 | MIT | yes |
| pgpass | 1.0.5 | MIT | yes |
| picocolors | 1.1.1 | ISC | yes |
| picomatch | 2.3.2 | MIT | yes |
| picomatch | 4.0.7 | MIT | yes |
| pino | 9.14.0 | MIT | yes |
| pino-abstract-transport | 2.0.0 | MIT | yes |
| pino-pretty | 13.1.2 | MIT | yes |
| pino-std-serializers | 7.1.0 | MIT | yes |
| playwright | 1.63.0 | Apache-2.0 |  |
| playwright-core | 1.63.0 | Apache-2.0 |  |
| pluralize | 8.0.0 | MIT | yes |
| possible-typed-array-names | 1.1.0 | MIT |  |
| postcss | 8.5.23 | MIT | yes |
| postcss | 8.5.35 | MIT |  |
| postgres-array | 2.0.0 | MIT | yes |
| postgres-bytea | 1.0.1 | MIT | yes |
| postgres-date | 1.0.7 | MIT | yes |
| postgres-interval | 1.2.0 | MIT | yes |
| prelude-ls | 1.2.1 | MIT |  |
| prettier | 3.10.3 | MIT | yes |
| pretty-format | 27.5.1 | MIT |  |
| process-warning | 5.1.1 | MIT | yes |
| promise-limit | 2.7.0 | ISC | yes |
| prompts | 2.4.2 | MIT | yes |
| prop-types | 15.8.1 | MIT | yes |
| pump | 3.0.4 | MIT | yes |
| punycode | 2.3.1 | MIT |  |
| qs-esm | 8.0.1 | BSD-3-Clause | yes |
| queue-microtask | 1.2.3 | MIT | yes |
| quick-format-unescaped | 4.0.4 | MIT | yes |
| range-parser | 1.2.1 | MIT | yes |
| react | 19.2.9 | MIT | yes |
| react-datepicker | 7.6.0 | MIT | yes |
| react-dom | 19.2.9 | MIT | yes |
| react-error-boundary | 4.1.2 | MIT | yes |
| react-image-crop | 10.1.8 | ISC | yes |
| react-is | 16.13.1 | MIT | yes |
| react-is | 17.0.2 | MIT |  |
| react-refresh | 0.17.0 | MIT |  |
| react-select | 5.9.0 | MIT | yes |
| react-transition-group | 4.4.5 | BSD-3-Clause | yes |
| readdirp | 3.6.0 | MIT | yes |
| real-require | 0.2.0 | MIT | yes |
| reflect.getprototypeof | 1.0.10 | MIT |  |
| regexp.prototype.flags | 1.5.4 | MIT |  |
| require-from-string | 2.0.2 | MIT | yes |
| resolve | 1.22.14 | MIT | yes |
| resolve | 2.0.0-next.7 | MIT |  |
| resolve-from | 4.0.0 | MIT | yes |
| resolve-pkg-maps | 1.0.0 | MIT | yes |
| reusify | 1.1.0 | MIT | yes |
| rollup | 4.71.1 | MIT |  |
| run-parallel | 1.2.0 | MIT | yes |
| safe-array-concat | 1.1.4 | MIT |  |
| safe-push-apply | 1.0.0 | MIT |  |
| safe-regex-test | 1.1.0 | MIT |  |
| safe-stable-stringify | 2.5.0 | MIT | yes |
| sanitize-filename | 1.6.3 | WTFPL OR ISC | yes |
| sass | 1.77.4 | MIT | yes |
| sax | 1.6.1 | BlueOak-1.0.0 | yes |
| saxes | 6.0.0 | ISC |  |
| scheduler | 0.25.0 | MIT | yes |
| scheduler | 0.27.0 | MIT | yes |
| secure-json-parse | 4.1.1 | BSD-3-Clause | yes |
| semver | 6.3.2 | ISC | yes |
| semver | 7.8.6 | ISC | yes |
| set-function-length | 1.2.2 | MIT |  |
| set-function-name | 2.0.2 | MIT |  |
| set-proto | 1.0.0 | MIT |  |
| sharp | 0.35.4 | Apache-2.0 | yes |
| sharp | 0.35.6 | Apache-2.0 | yes |
| shebang-command | 2.0.0 | MIT | yes |
| shebang-regex | 3.0.0 | MIT | yes |
| side-channel | 1.1.1 | MIT | yes |
| side-channel-list | 1.0.1 | MIT | yes |
| side-channel-map | 1.0.1 | MIT | yes |
| side-channel-weakmap | 1.0.2 | MIT | yes |
| siginfo | 2.0.0 | ISC |  |
| simple-wcswidth | 1.2.0 | MIT | yes |
| sisteransi | 1.0.5 | MIT | yes |
| sonic-boom | 4.2.1 | MIT | yes |
| sonner | 1.7.4 | MIT | yes |
| source-map | 0.5.7 | BSD-3-Clause | yes |
| source-map | 0.6.1 | BSD-3-Clause | yes |
| source-map-js | 1.3.0 | BSD-3-Clause | yes |
| source-map-support | 0.5.21 | MIT | yes |
| split2 | 4.2.0 | ISC | yes |
| stable-hash | 0.0.5 | MIT |  |
| stackback | 0.0.2 | MIT |  |
| state-local | 1.0.7 | MIT | yes |
| std-env | 3.10.0 | MIT |  |
| stop-iteration-iterator | 1.1.0 | MIT |  |
| streamsearch | 1.1.0 | MIT | yes |
| string.prototype.includes | 2.0.1 | MIT |  |
| string.prototype.matchall | 4.1.0 | MIT |  |
| string.prototype.repeat | 1.0.0 | MIT |  |
| string.prototype.trim | 1.2.11 | MIT |  |
| string.prototype.trimend | 1.0.10 | MIT |  |
| string.prototype.trimstart | 1.0.8 | MIT |  |
| stringify-entities | 4.0.5 | MIT | yes |
| strip-bom | 3.0.0 | MIT |  |
| strip-json-comments | 3.1.1 | MIT |  |
| strip-json-comments | 5.1.0 | MIT | yes |
| strtok3 | 10.10.1 | MIT | yes |
| styled-jsx | 5.1.6 | MIT | yes |
| stylis | 4.2.0 | MIT | yes |
| supports-color | 7.2.0 | MIT | yes |
| supports-preserve-symlinks-flag | 1.0.0 | MIT | yes |
| symbol-tree | 3.2.4 | MIT |  |
| tabbable | 6.5.3 | MIT | yes |
| thread-stream | 3.2.0 | MIT | yes |
| tinybench | 2.9.0 | MIT |  |
| tinyexec | 1.6.0 | MIT |  |
| tinyglobby | 0.2.17 | MIT | yes |
| tinyrainbow | 3.2.1 | MIT |  |
| tldts | 7.6.10 | MIT |  |
| tldts-core | 7.6.10 | MIT |  |
| to-no-case | 1.0.2 | MIT | yes |
| to-regex-range | 5.0.1 | MIT | yes |
| to-snake-case | 1.0.0 | MIT | yes |
| to-space-case | 1.0.0 | MIT | yes |
| token-types | 6.2.1 | MIT | yes |
| tough-cookie | 6.1.1 | BSD-3-Clause |  |
| tr46 | 6.0.0 | MIT |  |
| truncate-utf8-bytes | 1.0.2 | WTFPL | yes |
| ts-api-utils | 2.5.0 | MIT |  |
| ts-essentials | 10.0.3 | MIT | yes |
| tsconfck | 3.1.6 | MIT |  |
| tsconfig-paths | 3.15.0 | MIT |  |
| tslib | 2.9.1 | 0BSD | yes |
| tsx | 4.23.15 | MIT | yes |
| type-check | 0.4.0 | MIT |  |
| typed-array-buffer | 1.0.3 | MIT |  |
| typed-array-byte-length | 1.0.3 | MIT |  |
| typed-array-byte-offset | 1.0.5 | MIT |  |
| typed-array-length | 1.0.8 | MIT |  |
| typescript | 5.7.3 | Apache-2.0 |  |
| typescript-eslint | 8.77.0 | MIT |  |
| uint8array-extras | 1.6.0 | MIT | yes |
| unbox-primitive | 1.1.0 | MIT |  |
| undici | 7.30.1 | MIT | yes |
| undici | 7.30.5 | MIT |  |
| undici-types | 6.21.0 | MIT | yes |
| unist-util-is | 6.0.1 | MIT | yes |
| unist-util-position-from-estree | 2.0.0 | MIT | yes |
| unist-util-stringify-position | 4.0.0 | MIT | yes |
| unist-util-visit | 5.2.0 | MIT | yes |
| unist-util-visit-parents | 6.1.0 | MIT | yes |
| unrs-resolver | 1.13.0 | MIT |  |
| update-browserslist-db | 1.4.0 | MIT | yes |
| uri-js | 4.4.1 | BSD-2-Clause |  |
| use-context-selector | 2.0.0 | MIT | yes |
| use-isomorphic-layout-effect | 1.2.1 | MIT | yes |
| utf8-byte-length | 1.0.5 | (WTFPL OR MIT) | yes |
| uuid | 13.0.2 | MIT | yes |
| vfile-message | 4.0.4 | MIT | yes |
| vite | 7.3.8 | MIT |  |
| vite-tsconfig-paths | 6.0.5 | MIT |  |
| vitest | 4.0.18 | MIT |  |
| w3c-xmlserializer | 5.0.0 | MIT |  |
| web-streams-polyfill | 3.3.3 | MIT | yes |
| webidl-conversions | 8.0.1 | BSD-2-Clause |  |
| whatwg-mimetype | 3.0.0 | MIT | yes |
| whatwg-mimetype | 5.0.0 | MIT |  |
| whatwg-url | 16.0.1 | MIT |  |
| which | 2.0.2 | ISC | yes |
| which-boxed-primitive | 1.1.1 | MIT |  |
| which-builtin-type | 1.2.1 | MIT |  |
| which-collection | 1.0.2 | MIT |  |
| which-typed-array | 1.1.24 | MIT |  |
| why-is-node-running | 2.3.0 | MIT |  |
| word-wrap | 1.2.5 | MIT |  |
| wrappy | 1.0.2 | ISC | yes |
| ws | 8.23.4 | MIT | yes |
| xml-name-validator | 5.0.0 | Apache-2.0 |  |
| xmlchars | 2.2.0 | MIT |  |
| xss | 1.0.17 | MIT | yes |
| xtend | 4.0.2 | MIT | yes |
| yallist | 3.1.1 | ISC | yes |
| yaml | 1.10.3 | ISC | yes |
| yjs | 13.6.33 | MIT | yes |
| yocto-queue | 0.1.0 | MIT |  |
| zod | 4.6.7 | MIT |  |
| zod-validation-error | 4.0.2 | MIT |  |
| zwitch | 2.0.4 | MIT | yes |

## MODNet portrait matting (captions behind the speaker)

- Model: MODNet, Apache-2.0, https://github.com/ZHKKKe/MODNet (Ke et al., "MODNet: Real-Time Trimap-Free Portrait Matting via Objective Decomposition", AAAI 2022).
- ONNX file: Hugging Face `Xenova/modnet`, revision 7aaa8a27c987ae9452a60443a7afeb6b2a52843a, `onnx/model.onnx`, 25,888,640 bytes,
  sha256 07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9. Not committed; `scripts/fetch_modnet.sh` downloads and verifies it.
- Runtime: tract-onnx (MIT OR Apache-2.0), pure Rust.

## MODNet portrait matting (captions behind the speaker)

- Model: MODNet, Apache-2.0, https://github.com/ZHKKKe/MODNet (Ke et al., "MODNet: Real-Time Trimap-Free Portrait Matting via Objective Decomposition", AAAI 2022).
- ONNX file: Hugging Face `Xenova/modnet`, revision 7aaa8a27c987ae9452a60443a7afeb6b2a52843a, `onnx/model.onnx`, 25,888,640 bytes,
  sha256 07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9. Not committed; `scripts/fetch_modnet.sh` downloads and verifies it.
- Runtime: tract-onnx (MIT OR Apache-2.0), pure Rust.
## IndicVoices (code-mixed lexicon data)

- `engine/crates/vaakya-core/src/translit/mined/*` are derived word lists (native spelling to English spelling, and
  frequent native words) computed from the transcript tags of AI4Bharat IndicVoices train
  (https://huggingface.co/datasets/ai4bharat/IndicVoices), CC BY 4.0. Javed et al., "IndicVoices: Towards building an
  Inclusive Multilingual Speech Dataset for Indian Languages", Findings of ACL 2024. No audio is redistributed.
- Evaluation only (not shipped): IndicVoices valid (CC BY 4.0) and MUCS 2021 sub-task 2 test (OpenSLR SLR104, CC BY-SA 4.0).
