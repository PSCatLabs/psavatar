#!/bin/bash
# Run PSCat with the exported directory as its only read root.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
tmp=$(mktemp -d "$PWD/target/packages.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
renderer=$(command -v "${PSCAT:-$PWD/target/tools/bin/pscat}")
[[ $renderer == /* ]] || renderer="$PWD/$renderer"
ids=$(python3 -c 'import json; print(*json.load(open("cast/approved.json")))')
for id in $ids; do
  python3 scripts/package.py "$id" "$tmp/$id"
  (
    cd "$tmp/$id"
    test -s README.md
    test -s API.md
    test -s avatar.schema.json
    test ! -e "cast/$id/profile.json"
    "$renderer" --read-root . --lint-strict --png preview.png example.ps
    echo '(example.ps) run Avatar /actors get length 1 ne {unexpectedModel} if' |
      "$renderer" --read-root . --headless -
    cmp "cast/$id/preview.png" preview.png
  )
done
sed 's@lib/actors.ps@cast/companion/load.ps@' demos/portrait.ps > "$tmp/companion/portrait.ps"
(cd "$tmp/companion" && "$renderer" --read-root . --lint-strict --transparent --png portrait.png portrait.ps)
cmp gallery/portrait.png "$tmp/companion/portrait.png"
python3 scripts/package.py --starter draft_portrait "$tmp/starter"
(cd "$tmp/starter" && "$renderer" --read-root . --lint-strict --png proof.png example.ps)
cmp cast/pebble/preview.png "$tmp/starter/proof.png"
