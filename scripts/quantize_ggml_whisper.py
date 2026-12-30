#!/usr/bin/env python3
"""OFFLINE (not shipped): quantize a whisper.cpp f16 ggml model to q5_0 in numpy,
following ggml's quantize_row_q5_0_ref and whisper.cpp's quantize rules (2-D tensors
only; conv biases / positional embeddings kept). Streams tensor by tensor.
Usage: quantize_ggml_whisper.py <in-f16.bin> <out-q5_0.bin>"""
import struct, sys, numpy as np

GGML_TYPE = {0: (np.float32, 4), 1: (np.float16, 2)}
Q5_0, FTYPE_Q5_0, QNT = 6, 8, 2 * 1000
SKIP = {"encoder.conv1.bias", "encoder.conv2.bias", "encoder.positional_embedding", "decoder.positional_embedding"}


def q5_0(x):
    x = x.astype(np.float32).reshape(-1, 32)
    idx = np.abs(x).argmax(1)
    mx = x[np.arange(len(x)), idx]
    d = mx / -16.0
    with np.errstate(divide="ignore"):
        idd = np.where(d != 0, 1.0 / d, 0.0).astype(np.float32)
    q = np.minimum(31, (x * idd[:, None] + 16.5).astype(np.int32)).astype(np.uint32)
    lo, hi = q[:, :16], q[:, 16:]
    qs = ((lo & 0x0F) | ((hi & 0x0F) << 4)).astype(np.uint8)
    qh = np.zeros(len(x), np.uint32)
    for j in range(16):
        qh |= ((lo[:, j] & 0x10) >> 4) << j
        qh |= ((hi[:, j] & 0x10) >> 4) << (j + 16)
    out = np.zeros((len(x), 22), np.uint8)
    out[:, 0:2] = d.astype(np.float16).view(np.uint8).reshape(-1, 2)
    out[:, 2:6] = qh.astype("<u4").view(np.uint8).reshape(-1, 4)
    out[:, 6:22] = qs
    return out.tobytes()


fi, fo = open(sys.argv[1], "rb"), open(sys.argv[2], "wb")
hp = list(struct.unpack("12i", fi.read(48)))
assert hp[0] == 0x67676D6C
hp[11] = FTYPE_Q5_0 + QNT
fo.write(struct.pack("12i", *hp))
nm, nf = struct.unpack("ii", fi.read(8)); fo.write(struct.pack("ii", nm, nf)); fo.write(fi.read(4 * nm * nf))
nv = struct.unpack("i", fi.read(4))[0]; fo.write(struct.pack("i", nv))
for _ in range(nv):
    l = struct.unpack("i", fi.read(4))[0]; fo.write(struct.pack("i", l)); fo.write(fi.read(l))
nq = 0
while True:
    h = fi.read(12)
    if len(h) < 12:
        break
    nd, ln, tt = struct.unpack("iii", h)
    ne = list(struct.unpack(f"{nd}i", fi.read(4 * nd))); name = fi.read(ln).decode()
    dt, sz = GGML_TYPE[tt]; n = int(np.prod(ne))
    data = np.frombuffer(fi.read(n * sz), dt)
    if nd == 2 and name not in SKIP and ne[0] % 32 == 0:
        fo.write(struct.pack("iii", nd, ln, Q5_0)); fo.write(struct.pack(f"{nd}i", *ne)); fo.write(name.encode())
        fo.write(q5_0(data)); nq += 1
    else:
        fo.write(struct.pack("iii", nd, ln, tt)); fo.write(struct.pack(f"{nd}i", *ne)); fo.write(name.encode())
        fo.write(data.tobytes())
fo.close(); print("quantized", nq, "tensors ->", sys.argv[2])
