#!/bin/bash
# Run PSCat with the exported directory as its only read root.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
tmp=$(mktemp -d "$PWD/target/packages.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
renderer=$(command -v "${PSCAT:-$PWD/target/tools/bin/pscat}")
[[ $renderer == /* ]] || renderer="$PWD/$renderer"
for id in companion concierge machine krampus pebble; do
  python3 scripts/package.py "$id" "$tmp/$id"
  cat > "$tmp/$id/page.ps" <<EOF2
<< /PageSize [192 192] >> setpagedevice
(cast/$id/load.ps) run Avatar begin
actors length 1 ne {unexpectedModel} if
0 0 192 192 /$id /auto << /view 1 /smile .52 /asym .32 /gx -.5 >> draw
end showpage
EOF2
  (
    cd "$tmp/$id"
    "$renderer" --read-root . --lint-strict --png preview.png page.ps
    cmp "cast/$id/preview.png" preview.png
  )
done
sed 's@lib/actors.ps@cast/companion/load.ps@' demos/portrait.ps > "$tmp/companion/portrait.ps"
(cd "$tmp/companion" && "$renderer" --read-root . --lint-strict --transparent --png portrait.png portrait.ps)
cmp gallery/portrait.png "$tmp/companion/portrait.png"
