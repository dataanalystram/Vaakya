# sandbox helper: release engine with TinyASR + behind-speaker (no C++ whisper build)
source /workspace/.vaakya-env.sh; export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/workspace/.cargo-target/tabench} CARGO_BUILD_JOBS=2
cd "$(dirname "$0")/../../engine"
cargo fmt -p vaakya-server
cargo build -q --release -p vaakya-server --no-default-features --features tinyasr,matte 2>&1 | grep -E "^(error|warning)" -A8 | head -60
ls -la $CARGO_TARGET_DIR/release/vaakya-server && echo BUILD_OK
