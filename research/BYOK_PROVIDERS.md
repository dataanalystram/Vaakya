# BYOK speech-to-text providers — free tiers and per-minute prices (for UI + website reuse)

Fetched 2026-12-23 ~23:30 GMT from each provider's **official** page (linked per row). ₹ at 92.79/USD
(COST_AND_PRICING inputs). Prices exclude taxes. "Verified" = stated on the linked page today; anything else is
marked. Re-check before publishing on the website — vendors change these often (Deepgram's are labelled "promo").

| provider (BYOK id) | model for captions | price / audio minute | ≈ ₹/min | free tier / free credits | word timestamps | source |
|---|---|---|---|---|---|---|
| Groq (`groq`) | whisper-large-v3-turbo · whisper-large-v3 | $0.04/h = **$0.00067** · $0.111/h = $0.00185 (min. billed 10 s/request) | 0.062 · 0.17 | Free/base limits for both Whisper models: **7,200 audio-seconds/day (2 h/day), 1,800/h, 10 RPM**; 25 MB file limit on free tier (100 MB dev). Page wording ("base limits for the Developer plan") is ambiguous — confirm in your console | yes (`timestamp_granularities=word`) — verified | https://console.groq.com/docs/speech-to-text · https://console.groq.com/docs/rate-limits |
| Google Gemini API (`gemini`) | `gemini-transcribe-1` (93 languages, up to 8 h audio) | **≈ $0.0032** blended ($0.0019 in + $0.0013 out) | 0.30 | **Free tier: input & output free of charge** (Google may use content to improve products on Free; not on Paid) | yes (word-level) — verified | https://ai.google.dev/gemini-api/docs/pricing |
| Deepgram (`deepgram`) | Nova-3 Multilingual | **$0.0058** PAYG (promo; FAQ says pre-recorded runs lower) · Nova-3 Monolingual $0.0048 | 0.54 | **$200 free credit, no card, never expires** (Deepgram: ≈43,000 min of Nova-3) | not re-verified today | https://deepgram.com/pricing |
| ElevenLabs (`elevenlabs`) | Scribe v3 / v2 (batch, 90+ languages) | $0.20/h = **$0.0033** | 0.31 | **Free plan: 4.5 h Scribe batch** (+2.5 h realtime) | not re-verified for batch (realtime lists "precise word-level timestamps") | https://elevenlabs.io/pricing/api |
| AssemblyAI (`assemblyai`) | Universal-2 (99 langs) · STT-3.7 (32 langs) | $0.15/h = **$0.0025** · $0.21/h = $0.0035 | 0.23 · 0.32 | **Free tier: up to 185 h pre-recorded** (no card) | yes ("word-level timestamps") — verified | https://www.assemblyai.com/pricing |
| Sarvam (`sarvam`) | STT batch (22 Indic + English; translit/codemix modes) | **₹0.49/min** PAYG (₹0.38 Business) | 0.49 | **₹100 free credits on signup** (≈204 min), credits never expire | not re-verified today | https://www.sarvam.ai/api-pricing |
| OpenAI (`openai`) | gpt-live-transcribe (live) · audio understanding via gpt-6.3-astra | $0.017/min (live) · ≈$0.0096/min input (1,200 tok/min × $8/M) + output | 1.58 · ≥0.89 | **none listed** | not stated | https://platform.openai.com/docs/pricing — note: a batch `whisper-1` price is **not listed** on the page today |
| Ollama, local (`ollama_local`) | any model with `audio` capability, e.g. `gemma4:e2b`; `/v1/audio/transcriptions` | **$0** (user's hardware) | 0 | free, local | WAV input only; segment-level output (no `timestamp_granularities`, per docs/search excerpts — not tested) → we align words | https://docs.ollama.com/capabilities/audio · https://docs.ollama.com/api/openai-compatibility |
| whisper.cpp, local (`whisper_cpp_local`) | ggml tiny…large-v3-turbo (built into Vaakya desktop/mobile) | **$0** | 0 | free, MIT, offline | yes (token timestamps; measured 186–498 ms onset error — ASR_QUALITY §3) | https://github.com/ggml-org/whisper.cpp |

For comparison, Vaakya's own pool minute costs us **₹0.15 at worst** (GPU at 10% util + 10% capped Sarvam fallback +
LLM polish; COST_AND_PRICING §2) and is sold at ₹0.41–1.31/min on the web.

## How the product should present this (UI copy guidance)
- One line per provider: "Free: 2 h/day" (Groq), "Free tier" (Gemini), "$200 credit" (Deepgram), "4.5 h free" (ElevenLabs),
  "185 h free" (AssemblyAI), "₹100 credit" (Sarvam), "Free, runs on your computer" (Ollama / built-in whisper).
- Always show: "Jobs on your own key don't use your Vaakya minutes. The provider bills you directly."
- Indic accuracy differs a lot by provider; show our measured quality badge only where we have measured it
  (today: none of the BYOK providers — NOT TESTED, no paid calls made by rule).
- Free tiers that train on your data (Gemini Free) must be labelled so ("Google may use this audio to improve its products").

## Not verified / open
- Word-timestamp support for Deepgram, ElevenLabs batch, Sarvam was not re-read today (the BYOK adapter must probe
  and fall back to our server/on-device aligner when a provider returns only segments).
- No BYOK provider has been called from our code yet (no keys, by rule) → adapters are NOT TESTED end-to-end.
