# Captions behind the speaker — plan (2026-12-30)

Branch `feat/behind-speaker` (from `159b963`). Competitors Moonshot, Rescroll, Titro and CapsAI ship
"text behind person"; FluxoCut does not. Goal: a style switch that puts the caption *between* the
background and the person, so big words can sit behind the speaker's head and shoulders.

## Model

* **MODNet** portrait matting (Ke et al., AAAI 2022), code + weights **Apache-2.0**
  (https://github.com/ZHKKKe/MODNet). ONNX export from the Hugging Face copy `Xenova/modnet`, pinned to
  revision `7aaa8a27c987ae9452a60443a7afeb6b2a52843a`, file `onnx/model.onnx` (fp32, 25 888 640 bytes,
  sha256 `07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9`).
* I/O (inspected with `onnx`): input `input` f32 `[batch, 3, height, width]`, output `output` f32
  `[batch, 1, height, width]` (alpha 0..1, sigmoid inside), opset 11. Ops: Conv, BatchNorm,
  InstanceNorm, Clip, Relu, Resize, Slice, Concat, MatMul, Sigmoid, GlobalAveragePool … — all in tract.
* Pre-processing (from the repo's `preprocessor_config.json`): RGB, `x/255`, mean 0.5 / std 0.5 →
  `[-1, 1]`; short side 512, both sides a multiple of 32.
* Rejected: RVM (GPL-3.0), BRIA RMBG (non-commercial).
* Not committed: `scripts/fetch_modnet.sh` downloads + verifies it into `/workspace/work/models/modnet/`.
  `*.onnx` is already in `.gitignore`. Recorded in `docs/THIRD_PARTY.md`.

## Runtime constraint

No root and no system C/C++ toolchain → pure-Rust inference with **tract-onnx** (MIT/Apache-2.0). No
onnxruntime, no libtorch.

## Pipeline

```
decode (ffmpeg → rgb24 at output size, same fit/fps filter as burn-in)
  └─ frame RGB ──┬──────────────────────────────────────────┐
                 │                                          │
           matte (vaakya-matte)                     caption layer (existing draw_frame,
   downscale → short side 512, ×32                   premultiplied RGBA tiny-skia pixmap)
   MODNet (tract) → alpha_small                             │
   bilinear upscale → alpha at frame size                   │
   temporal smoothing: motion-gated EMA                     │
   + small feather (box blur)                               │
                 │                                          │
                 └──── composite: out = person·α + (caption over frame)·(1−α) ───► encode (ffmpeg, rgb24 in)
```

* Captions are composited in Rust only for frames that actually carry a caption; frames without one are
  passed through untouched and the model is not run (big saving on talking-head clips with gaps). The
  smoother resets after a gap so a stale matte never bleeds into the next caption.
* Option off → the existing `overlay` path is used unchanged. Output must be byte-identical to `159b963`.

## Crate `engine/crates/vaakya-matte`

* `Matter::load(path)` — parse the ONNX once; optimised plans are cached per inference size (all video
  frames share one).
* `infer_size(w, h, short)` — scale so the short side is `short` (default 512), round each side to a
  multiple of 32.
* `Matter::matte(rgb, w, h) -> Vec<f32>` — alpha at frame size.
* `Smoother { ema, motion, feather_px }` — `a_t = a_prev·k + cur·(1−k)` where `k = ema·(1 − |cur−prev|/motion)⁺`
  (so moving edges follow the current frame instead of ghosting), then a 2-pass box blur of `feather_px`.
* Pure helpers (`resize_rgb_bilinear`, `resize_alpha_bilinear`, `box_blur`) are unit-tested without the model.

## vaakya-render

* `StyleSpec.behind_subject: bool` (serde default false, skipped when false → preset JSON unchanged).
  Settable through `overrides` (`{"behind_subject": true}`) like any other style field.
* `RenderRequest.matte_model: Option<PathBuf>`, falling back to env `VAAKYA_MATTE_MODEL`. If neither is
  set, the render still succeeds with captions on top and says so in the report notes (`clamped`).
* `composite_behind(frame_rgb, caption_pixmap, alpha)` — the one compositing function, used by the video
  path and by `still_behind_png` (editor preview + proof frames).
* Applies to `Output::Mp4` with a video input. Captions-only / alpha outputs ignore it (no person).

## Test plan

1. **Golden (option off)** — written *before* the render change and run on the unmodified code: sha256 of
   (a) every preset's JSON, (b) `still_png` for several presets, (c) raw `draw_frame` bytes over a time
   sweep, (d) a real burn-in MP4 (checked deterministic across two runs first). Same hashes after the change.
2. **Unit (no model)** — size rounding, resize, blur, smoother maths, `composite_behind` on synthetic data
   (α=1 → frame pixel, α=0 → caption-over-frame, caption-free → frame unchanged).
3. **Model-gated** (`VAAKYA_MATTE_MODEL`, skipped when unset) on 5 CC0 Wikimedia Commons portraits (URLs in
   `engine/crates/vaakya-matte/tests/data/SOURCES.md`): per photo, hand-labelled person-core boxes and
   background boxes → mean α in each, accuracy and IoU of thresholded α (0.5) vs that labelling. Gates:
   person mean ≥ 0.85, background mean ≤ 0.15.
4. **Speed** — ms/frame at 512 short side (and 320) on this 2-vCPU box.
5. **Flicker** — a static 12-frame sequence from a photo with per-frame sensor noise + ±3 % brightness (true
   matte constant, so any change is flicker): mean |α_t − α_{t−1}| raw vs smoothed. Gate: smoothed < raw.
6. **Proof frames** — 2–3 PNGs in `reports/behind_speaker/` with big caption text crossing behind a person,
   inspected by eye; plus one frame pulled from a real `render()` MP4 with `behind_subject: true`.

## Out of scope (follow-ups)

Web/editor UI toggle, server/MCP field docs, quantized model, matting stride (every Nth frame), alpha
MOV holdout, GPU.
