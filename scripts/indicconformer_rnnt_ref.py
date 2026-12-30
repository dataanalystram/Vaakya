#!/usr/bin/env python3
"""OFFLINE reference (not shipped): CTC vs RNNT greedy for IndicConformer on wav files.
Usage: indicconformer_rnnt_ref.py <lang> <wav>..."""
import sys, json, time, numpy as np, onnxruntime as ort, soundfile as sf, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).parent))
M = pathlib.Path(__file__).resolve().parent.parent / "models/indicconformer-600m"
import importlib.util
spec = importlib.util.spec_from_file_location("ref", pathlib.Path(__file__).parent / "indicconformer_ref.py")
src = (pathlib.Path(__file__).parent / "indicconformer_ref.py").read_text().replace("\nmain()\n", "\n")
ns = {"__file__": str(pathlib.Path(__file__).parent / "indicconformer_ref.py")}; exec(src, ns); features = ns["features"]
so = ort.SessionOptions(); so.intra_op_num_threads = 2
S = {n: ort.InferenceSession(str(M / f"{n}.onnx"), so) for n in ["ctc_decoder", "rnnt_decoder", "joint_enc", "joint_pred", "joint_pre_net"]}
S["encoder"] = ort.InferenceSession(str(M / "encoder.int8.onnx"), so)
lang = sys.argv[1]; S["post"] = ort.InferenceSession(str(M / f"joint_post_net_{lang}.onnx"), so)
mask = np.array(json.load(open(M / "language_masks.json"))[lang]); vocab = json.load(open(M / "vocab.json"))[lang]
def lsm(x): x = x - x.max(-1, keepdims=True); return x - np.log(np.exp(x).sum(-1, keepdims=True))
for w in sys.argv[2:]:
    x, _ = sf.read(w, dtype="float32"); f, L = features(x)
    enc, el = S["encoder"].run(["outputs", "encoded_lengths"], {"audio_signal": f[None], "length": np.array([L], np.int64)})
    lp = S["ctc_decoder"].run(["logprobs"], {"encoder_output": enc})[0][0][:, mask]
    ids = lp.argmax(1); prev = -1; t = []
    for i in ids:
        if i != prev and i != 256: t.append(vocab[i])
        prev = i
    ctc = "".join(t).replace("▁", " ").strip()
    t0 = time.time()
    je = S["joint_enc"].run(["output"], {"input": enc.transpose(0, 2, 1)})[0]
    hyp = [256]; st = (np.zeros((2, 1, 640), np.float32), np.zeros((2, 1, 640), np.float32))
    g = None
    for ti in range(je.shape[1]):
        for _ in range(10):
            go, _, s0, s1 = S["rnnt_decoder"].run(["outputs", "prednet_lengths", "states", "162"], {"targets": np.array([[hyp[-1] if hyp[-1] != 256 else 5632]], np.int32) if False else np.array([[hyp[-1]]], np.int32), "target_length": np.array([1], np.int32), "states.1": st[0], "onnx::Slice_3": st[1]})
            gp = S["joint_pred"].run(["output"], {"input": go.transpose(0, 2, 1)})[0]
            j = S["joint_pre_net"].run(["output"], {"input": je[:, ti:ti+1, :] + gp})[0]
            k = int(S["post"].run(["output"], {"input": j})[0].argmax())
            if k == 256: break
            hyp.append(k); st = (s0, s1)
    rnnt = "".join(vocab[k] for k in hyp[1:]).replace("▁", " ").strip()
    print(json.dumps({"wav": w, "ctc": ctc, "rnnt": rnnt, "rnnt_s": round(time.time() - t0, 2)}, ensure_ascii=False))
