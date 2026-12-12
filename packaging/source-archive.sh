#!/usr/bin/env bash
set -euo pipefail

ref=${1:?expected a release tag or commit}
version=${2:?expected a version without v}
output=${3:?expected the archive path}
paths=(Cargo.toml Cargo.lock crates integration assets/icons packaging LICENSE README.md)

# Older tags use the Russian README by default. Keep their source archives reproducible.
if git cat-file -e "$ref:README.ru.md" 2>/dev/null; then
  paths+=(README.ru.md site/media/{en,ru}/{apps,preview}.png)
else
  paths+=(README.en.md)
fi

git archive --format=tar.gz --prefix="starr-keymapper-$version/" \
  -o "$output" "$ref" "${paths[@]}"
