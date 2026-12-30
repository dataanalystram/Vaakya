# Captions behind the speaker: matte proof (30 Dec 2026)

Model: MODNet (Apache-2.0), ONNX from Hugging Face Xenova/modnet rev 7aaa8a27c987ae9452a60443a7afeb6b2a52843a,
sha256 07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9 (fetch: scripts/fetch_modnet.sh).
Inference: pure Rust, tract-onnx 0.23.12, release build, 2 vCPU sandbox (shared with other builds, so timings are pessimistic).

Run: `VAAKYA_MATTE_MODEL=... VAAKYA_MATTE_PHOTOS=... VAAKYA_MATTE_OUT=... cargo test --release -p vaakya-matte --test real_photos -- --nocapture`

| Photo (720p frame) | 512 infer ms | 320 infer ms | 320 vs 512 agree | person box alpha | corner alpha | flicker raw → smoothed |
|---|---|---|---|---|---|---|
| bearded | 1210 | 412 | 0.993 | 1.000 | 0.000 | 0.0030 → 0.0016 |
| glasses (crowd behind) | 1429 | 499 | 0.996 | 0.995 | 0.000 | 0.0025 → 0.0013 |
| headphones (street) | 1466 | 476 | 0.999 | 0.996 | 0.000 | 0.0021 → 0.0011 |
| shainu | 904 | 330 | 0.996 | 0.999 | 0.000 | 0.0037 → 0.0020 |
| sitting | 1313 | 434 | 0.997 | 0.976 | 0.000 | 0.0026 → 0.0014 |
| tan | 1558 | 399 | 0.999 | 0.966 | 0.000 | 0.0034 → 0.0018 |

6/6 pass (person box > 0.8, corners < 0.2, smoothing never increases flicker, 320 agrees with 512 on > 95 % of pixels).
Smoothing (EMA k=0.6, snap on scene cut) halves frame-to-frame alpha jitter.
The *-behind.jpg files show a solid caption bar composited with the same rule the renderer uses (caption alpha × (1 − person alpha)).

Photos (CC0, Wikimedia Commons, not committed): "Black bearded man smiling, 2442565.jpg", "Stockholm man with headphones (Unsplash).jpg",
"Sitting And Smiling (Unsplash).jpg", "Shainu R. S. in 2025.jpg", "Tan-Kin-Lian-wearing-orchid-shirt.jpg",
"Street portrait of a smiling man with glasses, São Paulo.jpg".

Limits: still photos with synthetic jitter, not real talking-head video yet; ~0.4 s per matted frame at 320 on 2 vCPU,
so the renderer mattes only frames that carry a caption and every 2nd frame by default.

## End to end through the renderer (tests/behind_subject.rs, `--features matte`)

2 s clip made from glasses.jpg with a slow drift, 720x900 (4:5), 30 fps, caption "BEHIND THE SPEAKER" across the face:
- off: 60 frames, 56 with captions, 0 matted, 1.6 s render.
- on: 60 frames, 56 with captions, 28 matted (every 2nd captioned frame), 17.2 s render on 2 shared vCPU.
- At t = 1 s, 9,736 pixels changed (1.5 % of the frame) and 98.6 % of them lie on the person matte. render-behind-off.jpg / render-behind-on.jpg.
- Option off is byte-identical to before: golden hashes (presets JSON, 5 preset stills, raw frames, decoded burn-in MP4) recorded before the change and still pass.

Known limit: every person in frame is "in front" (the woman behind the speaker also covers part of "THE"); a main-subject-only mode
(largest connected matte region) is a follow-up.
