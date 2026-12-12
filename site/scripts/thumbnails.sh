#!/usr/bin/env bash
set -euo pipefail
for lang in ru en; do
    mkdir -p "public/thumbs/$lang"
    for width in 480 800; do
        magick "media/$lang/tap.png" -resize "${width}x" -strip -define webp:lossless=true "public/thumbs/$lang/tap-$width.webp"
    done
done
