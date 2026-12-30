# Cost sources (fetched 2026-12-23 ~02:20 GMT via web_fetch)
- Deepgram https://deepgram.com/pricing : Nova-3 Monolingual $0.0048/min PAYG (promo, was $0.0077); Nova-3 Multilingual $0.0058/min (was $0.0092); Growth $0.0042/$0.0050. Billed per second. $200 free credit.
- AssemblyAI https://www.assemblyai.com/pricing : STT-3.7 $0.21/hr (32 langs), Universal-2 $0.15/hr (99 langs), word-level timestamps included; Translation add-on $0.06/hr. LLM gateway: GPT OSS 20B $0.07/$0.30 per 1M; Gemini 2.5 Flash Lite $0.10/$0.40 per 1M.
- OpenAI https://platform.openai.com/docs/pricing : gpt-6-luna $0.10 in / $0.50 out per 1M (Batch $0.05/$0.25); gpt-live-transcribe $0.017/min (live). No batch whisper line shown on page (NOT FOUND on page).
- Sarvam https://www.sarvam.ai/api-pricing : STT batch ₹0.49/min PAYG (₹0.38 Business); Transliterate ₹2.00/1k chars; Translate ₹2.00/1k chars; LLM Sarvam 105B ₹10/₹25 per 1M tokens.
- Razorpay https://razorpay.com/pricing/ : 2% + GST per successful domestic txn (cards/UPI/netbanking); RuPay CC on UPI 2.15%+GST; Subscriptions recurring card 0.9% platform fee (on top); International 3% (+1% chargeback protection, +FX). 0% offer for first 90 days / ₹5L.

## Added 2026-12-23 ~03:55 GMT (web_fetch / web_search)
- Cloudflare R2 pricing (updated 15 Dec 2026): https://developers.cloudflare.com/r2/pricing/ — Standard $0.0185/GB-mo from 1 Jan 2027, Class A $4.50/M, B $0.36/M, egress free; free tier 10 GB-mo, 1M A, 10M B.
- Cloudflare Workers pricing (updated 21 Dec 2026): https://developers.cloudflare.com/workers/platform/pricing/ — Paid $5/mo, 10M req + 30M CPU-ms incl., $0.30/M req, $0.02/M CPU-ms, no egress; Hyperdrive unlimited on Paid; Containers egress $0.025–0.05/GB.
- Payload on Workers: https://blog.cloudflare.com/payload-cms-workers ; https://payloadcms.com/docs/production/deployment ; https://payloadcms.com/docs/upload/storage-adapters (R2 adapter beta; S3 adapter for R2 from Node).
- Apple: https://developer.apple.com/app-store/small-business-program/ ; https://developer.apple.com/app-store/subscriptions/ ; https://developer.apple.com/app-store/review/guidelines/ (3.1.1, 3.1.3(b)).
- Google Play: https://support.google.com/googleplay/android-developer/answer/112622 ; India user-choice billing −4%: https://support.google.com/googleplay/android-developer/answer/13306652
- Sarvam Saaras v4 ₹0.49/min, modes translit/codemix: https://docs.sarvam.ai/api/getting-started/pricing ; https://docs.sarvam.ai/api-reference/speech-to-text/transcribe
- ElevenLabs Scribe v2 $0.20/h: https://elevenlabs.io/pricing/api ; Google STT V2 Chirp 3 $0.016/min: https://cloud.google.com/speech-to-text/pricing ; Deepgram Nova-3 Indic list: https://developers.deepgram.com/docs/models-languages-overview
- IndicConformer-600M (MIT): https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual ; IndicVoices WER table: https://arxiv.org/html/2403.01926 ; Vistaar/IndicWhisper: https://github.com/AI4Bharat/vistaar
- omniASR Apache-2.0: https://huggingface.co/facebook/omniASR-CTC-300M ; Parakeet/Canary langs: https://build.nvidia.com/nvidia/parakeet-1_1b-rnnt-multilingual-asr/modelcard ; https://arxiv.org/abs/2509.14128
- Oracle Always Free A1 2 OCPU/12 GB: https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm
- Phone whisper.cpp data: https://github.com/ggml-org/whisper.cpp/pull/1270 ; https://github.com/carloshpdoc/WhisperMetalKit
- Google Fonts licence folders: https://api.github.com/repos/google/fonts/git/trees/main (listings saved in research/gf_*.txt)

## Added 2026-12-23 ~23:25 GMT (storage / render / BYOK, R12 + R14) — all fetched with web_fetch today
- R2 pricing (updated 15 Dec 2026): https://developers.cloudflare.com/r2/pricing/ — Standard **$0.0185/GB-mo for subscriptions starting on/after 1 Jan 2027**; existing PAYG subs keep **$0.015 until 15 Mar 2027**; IA $0.01/GB-mo (30-day min, $0.01/GB retrieval); Class A $4.50/M (incl. UploadPart, Create/CompleteMultipartUpload), Class B $0.36/M; Delete/AbortMultipartUpload free; egress free; free tier 10 GB-mo, 1M A, 10M B; GB-month = average of daily peak; rounding up to next unit.
- R2 limits (updated 15 Dec 2026): https://developers.cloudflare.com/r2/platform/limits/ — object ≤ 4.995 TiB; single-part ≤ 4.995 GiB; ≤ 10,000 parts; 1 write/s per key; Worker inbound bodies are constrained by Workers request limits.
- R2 object lifecycles (updated 8 Dec 2026): https://developers.cloudflare.com/r2/buckets/object-lifecycles/ — expiry rules by prefix/age (deleted within ~24 h of expiry), default rule aborts multipart uploads 7 days after initiation, ≤1,000 rules.
- Workers limits (updated 22 Dec 2026): https://developers.cloudflare.com/workers/platform/limits/ — request body 100 MB on Free/Pro zones (200 MB Business, ≤5 GB Enterprise) → media must go direct to R2 via presigned multipart; CPU 30 s default, up to 5 min (Paid); 128 MB memory; static asset file ≤ 25 MiB, 100,000 files/version (Paid).
- Workers pricing (updated 21 Dec 2026): https://developers.cloudflare.com/workers/platform/pricing/ — $5/mo; 10M req + 30M CPU-ms incl.; $0.30/M req, $0.02/M CPU-ms; static assets free; no egress; Containers egress $0.025–0.05/GB.
- D1 pricing (updated 30 Oct 2026): https://developers.cloudflare.com/d1/platform/pricing/ — Paid: 25B rows read + 50M rows written + 5 GB incl.; $0.001/M reads, $1.00/M writes, $0.75/GB-mo; no egress.
- D1 limits (updated 23 Dec 2026): https://developers.cloudflare.com/d1/platform/limits/ — **10 GB max per database (cannot be raised)**, 1 TB/account (Paid), 2 MB max row/BLOB, 30 s max query, 50 MB max result, 30-day Time Travel.
- RunPod (updated 15 Dec 2026): https://www.runpod.io/pricing — RTX A5000 pod $0.27/h; L4 $0.69/h; serverless 24 GB tier $0.75/h.
- NVIDIA NVENC App Note 13.1: https://docs.nvidia.com/video-technologies/video-codec-sdk/13.1/nvenc-application-note/index.html — H.264 1080p fps per NVENC (Ampere): P1 868, P3 617, P5 266 (VBR HQ), P7 213.
- Render benchmark MEASURED here: research/render_bench/bench.sh → research/render_bench/results.jsonl (1080p30 multi-track composite 0.268× RT on 2 vCPU under load avg 9.95; 4K run OOM-killed on the shared box).
- BYOK providers (free tiers + prices): see research/BYOK_PROVIDERS.md (Groq, Gemini, Deepgram, ElevenLabs, AssemblyAI, Sarvam, OpenAI, Ollama, whisper.cpp).
- FluxoCut pricing page re-read: https://fluxocut.com/pricing — Editor 2 devices / 10 custom fonts, Pro 3 devices / 20 fonts / 4K+2K, Max 5 devices / 40 fonts / 4K60, all plugins incl. on Free; Week Pass + Feel It 1 device.
