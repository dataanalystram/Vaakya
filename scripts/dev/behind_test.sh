# behind-speaker render tests with the real MODNet model (one rustc job: tract-core OOMs with 2)
source /workspace/.vaakya-env.sh
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/tmp/vt} CARGO_BUILD_JOBS=1
export VAAKYA_MATTE_MODEL=${VAAKYA_MATTE_MODEL:-/workspace/work/models/modnet/model.onnx}
export VAAKYA_MATTE_PHOTO=${VAAKYA_MATTE_PHOTO:-/workspace/work/models/modnet/photos/bearded.jpg}
cd "$(dirname "$0")/../../engine"
cargo test -q --release -p vaakya-render --features matte --test behind_subject -- --nocapture 2>&1 | grep -E "^error|test result|pixels changed|timeline behind|panicked|behind=" -A3 | head -40
