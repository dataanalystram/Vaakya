#!/usr/bin/env python3
"""OFFLINE reference (not shipped): numpy re-implementation of the IndicConformer
TorchScript preprocessor + onnxruntime encoder/CTC, used only to check the Rust
backend for parity. Usage: indicconformer_ref.py <wav16k> <lang> [dump.npy]"""
import sys, json, time, numpy as np, onnxruntime as ort, soundfile as sf, pathlib
M = pathlib.Path(__file__).resolve().parent.parent / "models/indicconformer-600m"

def features(x):
    x = x.astype(np.float32)
    n = len(x)
    x = np.concatenate([[x[0]], x[1:] - 0.97 * x[:-1]]).astype(np.float32)
    x = np.pad(x, (256, 256), mode="reflect")
    win = np.fromfile(M / "window400.f32", np.float32)
    w = np.zeros(512, np.float32); w[56:456] = win
    T = (len(x) - 512) // 160 + 1
    fr = np.stack([x[i*160:i*160+512] * w for i in range(T)])
    spec = np.abs(np.fft.rfft(fr, axis=1)) ** 2  # T x 257
    fb = np.fromfile(M / "melfb_257x80.f32", np.float32).reshape(257, 80)
    f = np.log(spec @ fb + 2**-24).T  # 80 x T
    L = n // 160 + 1
    f = f[:, :T]; f[:, L:] = 0
    mean = f[:, :L].sum(1, keepdims=True) / L
    d = f - mean; d[:, L:] = 0
    std = np.sqrt(np.clip((d[:, :L]**2).sum(1, keepdims=True) / (L - 1), 2**-24, None))
    out = d / (std + 1e-5); out[:, L:] = 0
    return out.astype(np.float32), L

def main():
    x, sr = sf.read(sys.argv[1], dtype="float32"); assert sr == 16000
    lang = sys.argv[2]
    f, L = features(x)
    so = ort.SessionOptions(); so.intra_op_num_threads = 2
    t0 = time.time()
    enc = ort.InferenceSession(str(M / "encoder.int8.onnx"), so)
    ctc = ort.InferenceSession(str(M / "ctc_decoder.onnx"), so)
    t1 = time.time()
    print([(i.name, i.shape, i.type) for i in enc.get_inputs()], [o.name for o in enc.get_outputs()], file=sys.stderr)
    out, olen = enc.run(["outputs", "encoded_lengths"], {"audio_signal": f[None], "length": np.array([L], np.int64)})
    lp = ctc.run(["logprobs"], {"encoder_output": out})[0][0]
    t2 = time.time()
    mask = np.array(json.load(open(M / "language_masks.json"))[lang]); vocab = json.load(open(M / "vocab.json"))[lang]
    lp = lp[:, mask]
    ids = lp.argmax(1); prev = -1; toks = []
    for i in ids:
        if i != prev and i != 256: toks.append(vocab[i])
        prev = i
    print("".join(toks).replace("▁", " ").strip())
    print(f"load {t1-t0:.1f}s infer {t2-t1:.2f}s audio {len(x)/16000:.2f}s frames {lp.shape}", file=sys.stderr)
    if len(sys.argv) > 3: np.save(sys.argv[3], f)

main()
