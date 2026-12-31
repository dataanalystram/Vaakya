#!/usr/bin/env bash
# Fetch the static ffmpeg 8.1 build the engine is tested against (BtbN FFmpeg-Builds, GPL) and put
# ffmpeg + ffprobe in $1 (default ./ffmpeg-bin). Same build in CI, demos and the engine image, so
# results do not depend on whatever ffmpeg a distro ships (Ubuntu 24.04 has 6.1).
set -euo pipefail
dest="${1:-./ffmpeg-bin}"
arch="$(uname -m)"; case "$arch" in x86_64) a=linux64 ;; aarch64|arm64) a=linuxarm64 ;; *) echo "unsupported arch $arch" >&2; exit 1 ;; esac
url="https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest/ffmpeg-n8.1-latest-${a}-gpl-8.1.tar.xz"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
curl -fsSL --retry 3 -o "$tmp/ff.tar.xz" "$url"
tar -xJf "$tmp/ff.tar.xz" -C "$tmp"
mkdir -p "$dest"; cp "$tmp"/ffmpeg-*/bin/ffmpeg "$tmp"/ffmpeg-*/bin/ffprobe "$dest/"
v="$("$dest/ffmpeg" -version | head -1)"; echo "$v"
case "$v" in *"version n8.1"*) ;; *) echo "expected ffmpeg n8.1, got: $v" >&2; exit 1 ;; esac
