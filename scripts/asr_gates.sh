#!/bin/bash
# vaakya-asr gates. Usage: asr_gates.sh [build|e2e|all]
export PATH=/workspace/.cargo/bin:$PATH RUSTUP_HOME=/workspace/.rustup CARGO_HOME=/workspace/.cargo
export CARGO_TARGET_DIR=/workspace/.cache/vaakya-target CARGO_BUILD_JOBS=2
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export ORT_DYLIB_PATH="$ROOT/models/onnxruntime/lib/libonnxruntime.so"
export VAAKYA_INDIC_MODEL_DIR="$ROOT/models/indicconformer-600m"
cd "$ROOT/engine"
mode=${1:-all}
F="indic-onnx,whisper"
if [ "$mode" != e2e ]; then
  echo "== fmt"; cargo fmt -p vaakya-asr -- --check; echo "EXIT_FMT=$?"
  echo "== clippy feat"; cargo clippy -p vaakya-asr --all-targets --features $F -- -D warnings 2>&1 | grep -vE "^\s+(Compiling|Checking)"; echo "EXIT_CLIPPY_FEAT=${PIPESTATUS[0]}"
  echo "== clippy nofeat"; cargo clippy -p vaakya-asr --all-targets --no-default-features -- -D warnings 2>&1 | grep -vE "^\s+(Compiling|Checking)"; echo "EXIT_CLIPPY_NOFEAT=${PIPESTATUS[0]}"
  echo "== test nofeat"; cargo test -p vaakya-asr --no-default-features 2>&1 | grep -E "^test result|FAILED|panicked|error"; echo "EXIT_TEST_NOFEAT=${PIPESTATUS[0]}"
  echo "== test default"; cargo test -p vaakya-asr 2>&1 | grep -E "^test result|FAILED|panicked|error"; echo "EXIT_TEST_DEFAULT=${PIPESTATUS[0]}"
  echo "== test feat build"; cargo test -p vaakya-asr --features $F --no-run 2>&1 | tail -n 3; echo "EXIT_TEST_FEAT_BUILD=${PIPESTATUS[0]}"
fi
if [ "$mode" != build ]; then
  echo "== test feat (+E2E)"; VAAKYA_INDIC_E2E=1 cargo test -p vaakya-asr --features $F 2>&1 | grep -E "^test |^test result|FAILED|panicked|skip"; echo "EXIT_TEST_FEAT_E2E=${PIPESTATUS[0]}"
fi
