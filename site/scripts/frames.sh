#!/usr/bin/env bash
# Usage: from site/ pass an unpacked, clean droidloom-0.1.0-66 source directory.
# All patching happens in a disposable copy.
set -euo pipefail
source_dir=$(realpath "${1:?Pass the extracted droidloom directory}")
test -f "$source_dir/graphics/droidloom-wayland/src/main.rs"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -r "$source_dir" "$work/droidloom"
../integration/prepare.sh "$work/droidloom"
cat scripts/frames.rs >> "$work/droidloom/graphics/droidloom-wayland/src/starr_overlay.rs"
STARR_FRAMES="$work" cargo test --locked --manifest-path "$work/droidloom/Cargo.toml" \
   --target-dir "$PWD/.build/renderer" -p droidloom-wayland export_manual_frames
for raw in "$work"/*.rgba; do
  name=$(basename "$raw" .rgba)
  magick -size 1120x670 -depth 8 "rgba:$raw" -strip -define png:compression-level=9 "media/${name%-*}/${name#*-}.png"
done
node scripts/media.mjs
bash scripts/thumbnails.sh
