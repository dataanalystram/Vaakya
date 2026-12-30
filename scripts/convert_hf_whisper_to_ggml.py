#!/usr/bin/env python3
"""OFFLINE (not shipped): convert a Hugging Face Whisper fine-tune (safetensors) to the
whisper.cpp ggml format without torch. Port of whisper.cpp models/convert-h5-to-ggml.py
(MIT) using `safetensors` numpy loading. Mel filters: openai/whisper assets (MIT).
Usage: convert_hf_whisper_to_ggml.py <hf_dir> <mel_filters.npz> <out.bin>"""
import json, struct, sys, pathlib, numpy as np


def iter_safetensors(path):
    """Minimal safetensors reader (handles BF16, which numpy lacks)."""
    with open(path, "rb") as fh:
        n = struct.unpack("<Q", fh.read(8))[0]
        hdr = json.loads(fh.read(n)); base = 8 + n
        for name, meta in hdr.items():
            if name == "__metadata__":
                continue
            a, b = meta["data_offsets"]; fh.seek(base + a); raw = fh.read(b - a)
            dt = meta["dtype"]
            if dt == "BF16":
                arr = (np.frombuffer(raw, np.uint16).astype(np.uint32) << 16).view(np.float32)
            else:
                arr = np.frombuffer(raw, {"F16": np.float16, "F32": np.float32}[dt])
            yield name, arr.reshape(meta["shape"])

conv_map = {
    'self_attn.k_proj': 'attn.key', 'self_attn.q_proj': 'attn.query', 'self_attn.v_proj': 'attn.value',
    'self_attn.out_proj': 'attn.out', 'self_attn_layer_norm': 'attn_ln',
    'encoder_attn.q_proj': 'cross_attn.query', 'encoder_attn.v_proj': 'cross_attn.value',
    'encoder_attn.out_proj': 'cross_attn.out', 'encoder_attn_layer_norm': 'cross_attn_ln',
    'fc1': 'mlp.0', 'fc2': 'mlp.2', 'final_layer_norm': 'mlp_ln',
    'encoder.layer_norm.bias': 'encoder.ln_post.bias', 'encoder.layer_norm.weight': 'encoder.ln_post.weight',
    'encoder.embed_positions.weight': 'encoder.positional_embedding',
    'decoder.layer_norm.bias': 'decoder.ln.bias', 'decoder.layer_norm.weight': 'decoder.ln.weight',
    'decoder.embed_positions.weight': 'decoder.positional_embedding',
    'decoder.embed_tokens.weight': 'decoder.token_embedding.weight', 'proj_out.weight': 'decoder.proj.weight',
}

def bytes_to_unicode():
    bs = list(range(ord("!"), ord("~") + 1)) + list(range(ord("¡"), ord("¬") + 1)) + list(range(ord("®"), ord("ÿ") + 1))
    cs = bs[:]; n = 0
    for b in range(2**8):
        if b not in bs:
            bs.append(b); cs.append(2**8 + n); n += 1
    return dict(zip(bs, [chr(c) for c in cs]))

d = pathlib.Path(sys.argv[1]); mel = np.load(sys.argv[2]); out = pathlib.Path(sys.argv[3])
hp = json.load(open(d / "config.json"))
max_length = hp.get("max_length") or hp.get("max_target_positions", 448)
filters = mel[f"mel_{hp['num_mel_bins']}"]
tokens = json.load(open(d / "vocab.json", encoding="utf8"))
f = open(out, "wb")
for v in [0x67676d6c, hp["vocab_size"], hp["max_source_positions"], hp["d_model"], hp["encoder_attention_heads"],
          hp["encoder_layers"], int(max_length), hp["d_model"], hp["decoder_attention_heads"], hp["decoder_layers"],
          hp["num_mel_bins"], 1]:
    f.write(struct.pack("i", v))
f.write(struct.pack("ii", *filters.shape)); f.write(filters.astype(np.float32).tobytes())
bd = {v: k for k, v in bytes_to_unicode().items()}
f.write(struct.pack("i", len(tokens)))
for key, _ in sorted(tokens.items(), key=lambda x: x[1]):
    t = bytearray([bd[c] for c in key]); f.write(struct.pack("i", len(t))); f.write(t)
files = sorted(d.glob("*.safetensors"))
for fn in files:
    if True:
        for name, tensor in iter_safetensors(fn):
            if name == "proj_out.weight":
                continue
            nn = name.split(".")
            if nn[0] == "model":
                nn = nn[1:]
            if nn[1] == "layers":
                nn[1] = "blocks"
                mid = ".".join(nn[3:-1])
                mapped = ("attn.key" if nn[0] == "encoder" else "cross_attn.key") if mid == "encoder_attn.k_proj" else \
                    ("attn.key" if mid == "self_attn.k_proj" else conv_map[mid])
                gname = ".".join(nn[:3] + [mapped] + nn[-1:])
            else:
                gname = ".".join(nn); gname = conv_map.get(gname, gname)
            data = np.squeeze(tensor).astype(np.float16)
            if gname in ("encoder.conv1.bias", "encoder.conv2.bias"):
                data = data.reshape(data.shape[0], 1)
            ftype = 1
            if data.ndim < 2 or gname in ("encoder.conv1.bias", "encoder.conv2.bias",
                                          "encoder.positional_embedding", "decoder.positional_embedding"):
                data = data.astype(np.float32); ftype = 0
            s = gname.encode()
            f.write(struct.pack("iii", data.ndim, len(s), ftype))
            for i in range(data.ndim):
                f.write(struct.pack("i", data.shape[data.ndim - 1 - i]))
            f.write(s); f.write(np.ascontiguousarray(data).tobytes())
f.close(); print("wrote", out)
