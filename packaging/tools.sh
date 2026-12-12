#!/usr/bin/env bash
# Download the pinned packaging utilities into an isolated directory.
set -euo pipefail
mkdir -p "$1"
cd "$1"
gh release download v2.49.2 -R goreleaser/nfpm -p nfpm_2.49.2_Linux_x86_64.tar.gz --skip-existing
gh release download continuous -R AppImage/type2-runtime -p runtime-x86_64 --skip-existing
sha256sum -c <<'CHECK'
494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15  nfpm_2.49.2_Linux_x86_64.tar.gz
617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  runtime-x86_64
CHECK
tar -xzf nfpm_2.49.2_Linux_x86_64.tar.gz nfpm
