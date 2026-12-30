#!/usr/bin/env bash
# Fetch the MODNet portrait-matting ONNX model (Apache-2.0, https://github.com/ZHKKKe/MODNet)
# from the Hugging Face copy Xenova/modnet, pinned to one revision, and verify its sha256.
# The model is NOT committed (see .gitignore and docs/THIRD_PARTY.md).
#
#   scripts/fetch_modnet.sh [dest_dir]      (default: /workspace/work/models/modnet)
#   export VAAKYA_MATTE_MODEL=<dest_dir>/model.onnx
set -euo pipefail
DEST="${1:-/workspace/work/models/modnet}"
REV=7aaa8a27c987ae9452a60443a7afeb6b2a52843a
URL="https://huggingface.co/Xenova/modnet/resolve/${REV}/onnx/model.onnx"
SHA256=07c308cf0fc7e6e8b2065a12ed7fc07e1de8febb7dc7839d7b7f15dd66584df9
mkdir -p "$DEST"
OUT="$DEST/model.onnx"
if [ ! -f "$OUT" ]; then
  curl -fL --retry 3 ${SSL_CERT_FILE:+--cacert "$SSL_CERT_FILE"} -o "$OUT.part" "$URL"
  mv "$OUT.part" "$OUT"
fi
GOT=$(sha256sum "$OUT" | cut -d' ' -f1)
if [ "$GOT" != "$SHA256" ]; then
  echo "sha256 mismatch for $OUT: got $GOT want $SHA256" >&2
  exit 1
fi
echo "ok $OUT ($GOT)"
echo "export VAAKYA_MATTE_MODEL=$OUT"
