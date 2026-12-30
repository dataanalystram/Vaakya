#!/bin/sh
# usage: bg.sh <logname> <command...>  — run detached, log to logs/<logname>.log
V=$(cd "$(dirname "$0")" && pwd)
export RUSTUP_HOME=/workspace/.rustup CARGO_HOME=/workspace/.cargo PATH=/workspace/.cargo/bin:$PATH CARGO_TARGET_DIR=/workspace/.cargo-target/vaakya LIBCLANG_PATH=/usr/lib/llvm-19/lib CARGO_PROFILE_DEV_DEBUG=0 CMAKE_BUILD_PARALLEL_LEVEL=1 NUM_JOBS=1
name=$1; shift
setsid nohup sh -c "cd $V/engine && $* ; echo EXIT=\$?" > $V/logs/$name.log 2>&1 < /dev/null &
echo started $name
