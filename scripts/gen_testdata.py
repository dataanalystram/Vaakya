#!/usr/bin/env python3
"""OFFLINE test-data generator (not part of the product).
Synthesises speech with espeak-ng (GPL tool, used only to make test audio) and
builds Auto-Trim fixtures with known ground truth. Output: data/speech/."""
import json, subprocess, pathlib, wave, struct

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "data" / "speech"
OUT.mkdir(parents=True, exist_ok=True)
SR = 16000

SENTENCES = {
    "en": "Today we are going to talk about captions. Good captions make short videos easier to follow.",
    "hi": "आज मौसम बहुत अच्छा है। मैं घर जा रहा हूँ।",
    "mr": "मला माहित नाही. आपण उद्या भेटू.",
    "bn": "তুমি কেমন আছো। আমি বাড়ি যাচ্ছি।",
    "pa": "ਕੀ ਹਾਲ ਹੈ। ਮੈਂ ਠੀਕ ਹਾਂ।",
    "gu": "કેમ છો. હું મજામાં છું.",
    "or": "ମୁଁ ଭଲ ଅଛି। ତୁମ ନାଁ କଣ।",
    "ta": "நான் வீட்டுக்கு போறேன். ரொம்ப நல்லா இருக்கு.",
    "te": "నేను ఇంటికి వెళ్తున్నాను. చాలా బాగుంది.",
    "kn": "ನಾನು ಚೆನ್ನಾಗಿದ್ದೀನಿ. ಊಟ ಆಯ್ತಾ.",
    "ml": "എനിക്ക് അറിയില്ല. ഞാൻ വരാം.",
    "ur": "آپ کیسے ہیں۔ میں ٹھیک ہوں۔",
}
VOICE = {"en": "en-us"}

def tts(text, lang, path, speed=150):
    raw = path.with_suffix(".raw.wav")
    subprocess.run(["espeak-ng", "-v", VOICE.get(lang, lang), "-s", str(speed), "-w", str(raw), text], check=True)
    subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-i", str(raw), "-ac", "1", "-ar", str(SR), str(path)], check=True)
    raw.unlink()

def read(path):
    with wave.open(str(path)) as w:
        return list(struct.unpack("<%dh" % w.getnframes(), w.readframes(w.getnframes())))

def write(path, samples):
    with wave.open(str(path), "w") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
        w.writeframes(struct.pack("<%dh" % len(samples), *samples))

refs = {}
for lang, text in SENTENCES.items():
    p = OUT / f"espeak_{lang}.wav"
    tts(text, lang, p)
    refs[p.name] = {"lang": lang, "text": text, "source": "espeak-ng synthetic"}

# Auto-trim fixture: known pauses, a filler and a repeated take, English.
parts = [
    ("speech", "Welcome back to the channel."),
    ("silence", 1.6),
    ("speech", "Um"),
    ("silence", 0.3),
    ("speech", "today I want to show you"),
    ("silence", 0.4),
    ("speech", "today I want to show you a quick editing trick."),
    ("silence", 2.0),
    ("speech", "Let's get started."),
]
samples, truth, t = [], {"silences": [], "filler": None, "repeat": None, "segments": []}, 0.0
for i, (kind, val) in enumerate(parts):
    if kind == "silence":
        n = int(val * SR); samples += [0] * n
        truth["silences"].append([round(t, 3), round(t + val, 3)]); t += val
    else:
        tmp = OUT / f"_part{i}.wav"; tts(val, "en", tmp)
        s = read(tmp); tmp.unlink()
        dur = len(s) / SR
        truth["segments"].append({"text": val, "start": round(t, 3), "end": round(t + dur, 3)})
        if val == "Um": truth["filler"] = [round(t, 3), round(t + dur, 3)]
        if val == "today I want to show you": truth["repeat"] = [round(t, 3), round(t + dur, 3)]
        samples += s; t += dur
write(OUT / "trim_fixture_en.wav", samples)
truth["duration"] = round(t, 3)
truth["reference_text"] = "Welcome back to the channel. Um today I want to show you today I want to show you a quick editing trick. Let's get started."
refs["trim_fixture_en.wav"] = {"lang": "en", "text": truth["reference_text"], "source": "espeak-ng synthetic", "trim_truth": truth}
(OUT / "refs.json").write_text(json.dumps(refs, ensure_ascii=False, indent=1))
print("wrote", len(refs), "clips")
