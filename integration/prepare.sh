#!/usr/bin/env bash
# Apply Starr to the exact published DroidLoom source tree.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
upstream="$(realpath "$1")"
git -C "$upstream" apply --check "$root/integration/presenter.patch"
git -C "$upstream" apply "$root/integration/presenter.patch"
install -m 644 "$root/integration/starr.rs" "$root/integration/starr_ring.rs" "$root/integration/starr_overlay.rs" "$root/integration/starr_editor.rs" "$root/integration/starr_accessible.rs" "$upstream/graphics/droidloom-wayland/src/"
mkdir -p "$upstream/starr-core"
cp -r "$root/crates/core/." "$upstream/starr-core/"
