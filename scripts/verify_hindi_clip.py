#!/usr/bin/env python3
"""OFFLINE (not shipped). Checks what benchmark_inputs/hindi_test_clip.mp4 says by re-synthesising
candidate texts with espeak-ng (voice hi) and measuring windowed waveform correlation against the
clip's audio (22.05 kHz mono, same as espeak-ng output). corr ~1.0 in a window = sample-identical audio.
Writes reports/data/hindi_clip_reference.json."""
import json, subprocess, wave, pathlib, tempfile
import numpy as np
ROOT = pathlib.Path(__file__).resolve().parent.parent
SR = 22050
def rd(f):
    w = wave.open(str(f)); x = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(float)
    return x / (abs(x).max() + 1e-9)
tmp = pathlib.Path(tempfile.mkdtemp())
subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(ROOT / "benchmark_inputs/hindi_test_clip.mp4"),
                "-ac", "1", "-ar", str(SR), str(tmp / "clip.wav")], check=True)
clip = rd(tmp / "clip.wav")
def windows(text):
    subprocess.run(["espeak-ng", "-v", "hi", "-w", str(tmp / "t.wav"), text], check=True)
    d = rd(tmp / "t.wav"); out = []
    for a in np.arange(0.0, 6.6, 0.4):
        seg = d[int(a * SR):int((a + 0.4) * SR)]
        if len(seg) < 200: continue
        best = -1.0
        for lag in range(-2000, 2001, 4):
            s = int(a * SR) + lag
            if s < 0 or s + len(seg) > len(clip): continue
            w = clip[s:s + len(seg)]
            best = max(best, float(np.dot(seg, w) / np.sqrt(np.dot(seg, seg) * np.dot(w, w) + 1e-9)))
        out.append((round(float(a), 1), round(best, 3)))
    return out, len(d) / SR
cands = {
    "best": "नमस्ते दोस्तों, आज हम एक नया वीडियो बना रहे हैं। तो चलिए शुरू करते हैं, matlab ये बहुत पसंद है",
    "all_devanagari": "नमस्ते दोस्तों, आज हम एक नया वीडियो बना रहे हैं। तो चलिए शुरू करते हैं, मतलब ये बहुत पसंद है",
    "fluxocut_roman_text": "Namaste doston, aaj hum ek naya video bana rahe hain. to chaliye shuru karte hain matlab ye bahut pasand hai",
}
res = {"clip_audio_s": len(clip) / SR, "candidates": {}}
for k, t in cands.items():
    w, dur = windows(t)
    res["candidates"][k] = {"text": t, "synth_s": round(dur, 3), "window_corr": w}
    print(k, dur, w, flush=True)
(ROOT / "reports/data/hindi_clip_reference.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
