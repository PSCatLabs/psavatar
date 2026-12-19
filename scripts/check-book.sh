#!/bin/bash
# Run ArtColony's own binder in isolation. Supply a trusted checkout, never a user page.
set -euo pipefail
cd "$(dirname "$0")/.."
book=$(cd "${1:-../childrens_book}" && pwd)
mkdir -p target
scratch=$(mktemp -d "$PWD/target/book-check.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
stage="$scratch/pip"
python3 scripts/package.py companion "$stage"
mkdir -p "$stage"/{scripts,pages}
cp "$book/scripts/book.sh" "$stage/scripts/"
cp "$book/.pscat-version" "$stage/"
cp "$book"/lib/cb_*.ps "$stage/lib/"
cp examples/book-page.ps "$stage/pages/01.ps"
(
  cd "$stage"
  TMPDIR="$stage" bash scripts/book.sh pages preview.pdf
  pscat --png preview.png pages/01.ps
)
mv "$stage/preview.pdf" target/book-page.pdf
mv "$stage/preview.png" target/book-page.png
echo 'Review target/book-page.pdf and target/book-page.png'
