#!/bin/sh
# Copy the single product-name constant (engine/crates/vaakya-core/src/config.rs::PRODUCT_NAME)
# into tauri.conf.json productName. build.rs fails the build when they differ.
set -eu
HERE=$(cd "$(dirname "$0")/.." && pwd)
CORE="$HERE/../../engine/crates/vaakya-core/src/config.rs"
NAME=$(sed -n 's/^pub const PRODUCT_NAME: &str = "\(.*\)";/\1/p' "$CORE")
[ -n "$NAME" ] || { echo "PRODUCT_NAME not found in $CORE" >&2; exit 1; }
CONF="$HERE/src-tauri/tauri.conf.json"
tmp=$(mktemp)
sed "s/^  \"productName\": \".*\",/  \"productName\": \"$NAME\",/" "$CONF" > "$tmp" && mv "$tmp" "$CONF"
echo "productName = $NAME"
