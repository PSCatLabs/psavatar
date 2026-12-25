#!/bin/bash
# Build a standalone, allowlisted Pages tree. Run from any directory.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
out=target/pages
tmp=$(mktemp -d target/site.XXXXXX)
mkdir -p "$tmp/gallery" "$tmp/poses"
cp site/{style.css,guide.js,mark.svg} "$tmp/"
mkdir "$tmp/fonts"
cp site/fonts/{dm.woff2,lilita.woff2,DM-Sans-LICENSE.txt,Lilita-One-LICENSE.txt} "$tmp/fonts/"
cp -R site/review "$tmp/review"
touch "$tmp/.nojekyll"
cp gallery/{holiday,story,styles,guest,pairs,krampus,krampus-window,sheet,portrait}.png "$tmp/gallery/"
cargo run --quiet --release --locked -- catalog --gallery | python3 scripts/guide.py "$tmp" > "$tmp/cast"
cp gallery/companion-{dry,skeptical}.mp4 "$tmp/gallery/"
pscat=${PSCAT:-target/tools/bin/pscat}
"$pscat" --png "$tmp/night.png" site/night.ps
# The build restricts IDs to lowercase identifiers and deliveries to known readings.
while read -r actor delivery; do
  cp "gallery/$actor-$delivery.mp4" "gallery/$actor-silent.mp4" "$tmp/gallery/"
  for view in 0 1; do
    for mood in amused doubtful surprised; do
      case "$mood" in
        amused) pose='/expression /happy' ;;
        doubtful) pose='/expression /skeptical /intensity .85 /gx -.55' ;;
        surprised) pose='/expression /surprised' ;;
      esac
      cat > "$tmp/pose.ps" <<EOF
<< /PageSize [640 640] >> setpagedevice
(cast/$actor/load.ps) run Avatar begin
0 0 640 640 /$actor /auto << /view $view $pose >> draw
end showpage
EOF
      "$pscat" --png "$tmp/poses/$actor-$view-$mood.png" "$tmp/pose.ps"
      mv "$tmp/pose.ps" "$tmp/poses/$actor-$view-$mood.ps"
    done
  done
done < "$tmp/cast"
rm "$tmp/cast"
if [[ -e "$out" ]]; then mv "$out" "$tmp.previous"; fi
mv "$tmp" "$out"
rm -rf "$tmp.previous"
echo "Built $out"
