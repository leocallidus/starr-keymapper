#!/usr/bin/env bash
set -euo pipefail
mkdir -p .build/bin
cd .build/bin
file=mdbook-v0.5.4-x86_64-unknown-linux-gnu.tar.gz
if ! [[ -e "$file" ]]; then
  gh release download v0.5.4 -R rust-lang/mdBook -p "$file"
fi
echo "3f28de05dafca9d0f2eab99c662116b0e37b89b1d96a08f8f430b9eeae958cd7  $file" | sha256sum -c
tar -xzf "$file" mdbook
./mdbook --version
