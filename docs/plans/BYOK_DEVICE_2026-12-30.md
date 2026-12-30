# Own key that never leaves the device (ElevenLabs Scribe), 30 Dec 2026

Ram: "build an option where users bring their API key, it is never shown to us, and they pay for their own credits."

## Design
- Key storage: browser IndexedDB, encrypted with AES-GCM under a non-extractable WebCrypto key (`web/src/lib/device-key.ts`).
- The browser calls `POST https://api.elevenlabs.io/v1/speech-to-text` directly (CORS is open: `access-control-allow-origin: *`,
  checked 30 Dec 2026), model `scribe_v2` (falls back to `scribe_v1`), word timestamps, language hint.
- Only Scribe's reply goes to Vaakya: `POST /api/engine/projects/:id/transcribe {device_transcript}`. The server keeps only
  words, times, logprob and language (`checkDeviceTranscript`) and passes it to the engine.
- Engine: `JobRequest.device_transcript {provider, raw}` -> `byok::DeviceAsr` (no ASR runs), then the normal pipeline:
  segmentation, Roman script, Auto Trim (VAD on the uploaded media), export. `asr_provider = "device:elevenlabs"`, `byok = true`
  (own-key fair-use meter, no pool minutes).
- UI: Settings -> Use your own AI -> "Key that never leaves your device" card (save, test, remove). New project: a
  "Use my ElevenLabs key on this device" checkbox, on by default once a key is saved.

## Price (elevenlabs.io/pricing/api, read 30 Dec 2026)
Scribe v3 / v2 batch $0.20 per audio hour, billed per second; free tier 4.5 h of Scribe batch.

## Proven
- Engine: `cargo test -p vaakya-server --test byok` 8/8 (new: device transcript skips ASR, Roman captions spell `mobile`,
  Auto Trim still runs, unsupported provider / empty words fail with `bad_device_transcript`).
- Web: `tsc --noEmit` 0; `tests/int/device-key.int.spec.ts` 5/5 (form fields, key never a form field, masking, reply checks,
  server keeps only words).

## Not yet
- A live call to ElevenLabs with a real key (no ElevenLabs account here).
- Playwright run of the settings card and new-project flow in a browser (IndexedDB + WebCrypto).
- Desktop app (Tauri): store the key in the OS keychain instead of IndexedDB.
