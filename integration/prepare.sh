#!/usr/bin/env bash
# Apply Starr to the exact published DroidLoom source tree.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
upstream="$(realpath "$1")"
# ABI 10 queues stylus frames alongside ordinary input and services widgets.
abi=$(sed -n 's/^pub const PROTOCOL_MAJOR: u16 = \([0-9]*\);$/\1/p' \
    "$upstream/graphics/droidloom-input-protocol/src/lib.rs")
if [[ ! $abi =~ ^(9|10)$ || $abi != "${2:-$abi}" ]]; then
    echo "Unexpected DroidLoom input ABI: $abi" >&2
    exit 1
fi
# The extracted source may sit inside a checkout of Starr. Apply from its own root.
export GIT_CEILING_DIRECTORIES="$(dirname "$upstream")"
patches=("$root/integration/presenter.patch" "$root/integration/input-abi$abi.patch")
git -C "$upstream" apply --check "${patches[@]}"
git -C "$upstream" apply "${patches[@]}"
install -m 644 "$root/integration/starr.rs" "$root/integration/starr_ring.rs" "$root/integration/starr_overlay.rs" "$root/integration/starr_editor.rs" "$root/integration/starr_accessible.rs" "$upstream/graphics/droidloom-wayland/src/"
mkdir -p "$upstream/starr-core"
cp -r "$root/crates/core/." "$upstream/starr-core/"
