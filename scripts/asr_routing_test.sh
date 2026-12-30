#!/bin/bash
cd "$(dirname "$0")/.." && . scripts/eng_env.sh && cd engine
L=../logs/asr_routing_test.log
echo "=== $(date -u +%H:%M:%S) start" > $L
cargo test -j2 -p vaakya-providers >> $L 2>&1; echo "PROVIDERS EXIT=$?" >> $L
cargo test -j2 -p vaakya-server --test byok >> $L 2>&1; echo "SERVER_BYOK EXIT=$?" >> $L
cargo clippy -j2 -p vaakya-providers -p vaakya-server --all-targets -- -D warnings >> $L 2>&1; echo "CLIPPY EXIT=$?" >> $L
echo "=== $(date -u +%H:%M:%S) done" >> $L
