#!/bin/bash
# Build a standalone, allowlisted Pages tree. Run from any directory.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
out=target/pages
tmp=$(mktemp -d target/site.XXXXXX)
mkdir -p "$tmp/gallery" "$tmp/poses"
cp site/{index.html,style.css,guide.js,mark.svg} "$tmp/"
mkdir "$tmp/fonts"
cp site/fonts/{dm.woff2,lilita.woff2,DM-Sans-LICENSE.txt,Lilita-One-LICENSE.txt} "$tmp/fonts/"
touch "$tmp/.nojekyll"
cp gallery/{holiday,story,styles,guest,pairs,krampus,krampus-window,sheet,portrait}.png "$tmp/gallery/"
for clip in companion-{happy,dry,skeptical,silent} concierge-{dry,silent} machine-{skeptical,silent} krampus-{deadpan,silent}; do
  cp "gallery/$clip.mp4" "$tmp/gallery/"
done
pscat=${PSCAT:-target/tools/bin/pscat}
"$pscat" --png "$tmp/night.png" site/night.ps
# All inputs here are literals from this checkout.
for actor in companion concierge machine krampus; do
  for view in 0 1; do
    for mood in amused doubtful surprised; do
      case "$mood" in
        amused) pose='/smile .95 /jaw .6 /tilt -.23 /brow .25' ;;
        doubtful) pose='/asym .85 /smile .24 /gx -.55 /lid -.38 /tilt .4' ;;
        surprised) pose='/jaw .95 /roundness .8 /lid .65 /brow .82' ;;
      esac
      cat > "$tmp/pose.ps" <<EOF
<< /PageSize [640 640] >> setpagedevice
(lib/actors.ps) run Avatar begin
0 0 640 640 /$actor /auto << /view $view $pose >> draw
end showpage
EOF
      "$pscat" --png "$tmp/poses/$actor-$view-$mood.png" "$tmp/pose.ps"
      mv "$tmp/pose.ps" "$tmp/poses/$actor-$view-$mood.ps"
    done
  done
done
if [[ -e "$out" ]]; then mv "$out" "$tmp.previous"; fi
mv "$tmp" "$out"
rm -rf "$tmp.previous"
echo "Built $out"
