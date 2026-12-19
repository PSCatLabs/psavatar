#!/bin/bash
# Run ArtColony's own binder in isolation. Supply a trusted checkout, never a user page.
set -euo pipefail
cd "$(dirname "$0")/.."
book=$(cd "${1:-../childrens_book}" && pwd)
mkdir -p target
stage=$(mktemp -d "$PWD/target/book-check.XXXXXX")
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage"/{scripts,pages}
cp "$book/scripts/book.sh" "$stage/scripts/"
cp "$book/.pscat-version" "$stage/"
ln -s "$book/lib" "$stage/lib"
ln -s "$PWD/lib/actors.ps" "$stage/avatar.ps"
cp examples/book-page.ps "$stage/pages/01.ps"
(
  cd "$stage"
  TMPDIR="$stage" bash scripts/book.sh pages preview.pdf
  pscat --png preview.png pages/01.ps
)
mv "$stage/preview.pdf" target/book-page.pdf
mv "$stage/preview.png" target/book-page.png
echo 'Review target/book-page.pdf and target/book-page.png'
