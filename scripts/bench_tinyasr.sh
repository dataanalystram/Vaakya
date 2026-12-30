#!/bin/sh
# Reproduce reports/ASR_TINYASR_VS_INDICCONFORMER.md.
#  1. python3 scripts/fleurs_fetch_eval_clips.py      (needs pyarrow + soundfile; writes data/fleurs_eval/<lang>/)
#  2. TINYASR_DIR=<dir with unzipped *.tzf + silero_vad.onnx> sh scripts/bench_tinyasr.sh
set -e
ROOT=$(cd "$(dirname "$0")/.." && pwd); F=${FLEURS_DIR:-$ROOT/data/fleurs_eval}; M=${TINYASR_DIR:?set TINYASR_DIR}
(cd "$ROOT/engine" && cargo build --release -p vaakya-asr --no-default-features --features tinyasr --example tinyasr_bench)
B=${CARGO_TARGET_DIR:-$ROOT/engine/target}/release/examples/tinyasr_bench
mkdir -p "$F/out"
run() { pack=$1; shift; for l in "$@"; do "$B" "$M/$pack.tzf" "$M/silero_vad.onnx" "$l" 4 "$F/$l"/*.wav > "$F/out/$l.jsonl"; done; }
run hi-mr-ur hi mr ur
run ta-te-kn-ml te ta kn ml
run gu-bn-pa-si-or-as bn gu pa or as
FLEURS_DIR=$F VAAKYA_ROOT=$ROOT python3 "$ROOT/scripts/wer_strict.py"
