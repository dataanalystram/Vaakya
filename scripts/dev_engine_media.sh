#!/bin/sh
# Prepare an engine media root for local dev/tests: bundled music library (CC0) under library/music.
set -e
ROOT=${1:-${ENGINE_MEDIA_ROOT:-/var/tmp/vaakya-engine-media}}
V=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$ROOT/library/music"
cp "$V"/assets/music/*.m4a "$ROOT/library/music/"
echo "$ROOT"
