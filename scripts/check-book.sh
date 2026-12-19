#!/bin/bash
# Run ArtColony's own binder in isolation. Supply a trusted checkout, never a user page.
set -euo pipefail
cd "$(dirname "$0")/.."
book=$(cd "${1:-../childrens_book}" && pwd)
mkdir -p target
scratch=$(mktemp -d "$PWD/target/book-check.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
stage_book() {
  local dir="$scratch/$1"
  python3 scripts/package.py "$1" "$dir"
  mkdir -p "$dir"/{scripts,pages}
  cp "$book/scripts/book.sh" "$dir/scripts/"
  cp "$book/.pscat-version" "$dir/"
  cp "$book"/lib/cb_*.ps "$dir/lib/"
}

stage_book companion
cp examples/book-page.ps "$scratch/companion/pages/01.ps"
(
  cd "$scratch/companion"
  TMPDIR="$PWD" bash scripts/book.sh pages preview.pdf
  pscat --lint-strict --png preview.png pages/01.ps
)
mv "$scratch/companion/preview.pdf" target/book-page.pdf
mv "$scratch/companion/preview.png" target/book-page.png

stage_book lumen
cp examples/river-lights/*.ps "$scratch/lumen/"
cp examples/river-lights/pages/*.ps "$scratch/lumen/pages/"
(
  cd "$scratch/lumen"
  TMPDIR="$PWD" bash scripts/book.sh pages river-lights.pdf
  for page in pages/*.ps; do
    pscat --lint-strict --png "river-lights-$(basename "$page" .ps).png" "$page"
  done
)
mv "$scratch/lumen"/river-lights* target/
echo 'Review target/book-page.pdf and target/river-lights.pdf and their PNG previews'
