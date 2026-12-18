#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
for f in gallery/*.mp4; do
  v=$(ffprobe -v error -select_streams v:0 -show_entries stream=duration -of csv=p=0 "$f")
  a=$(ffprobe -v error -select_streams a:0 -show_entries stream=duration -of csv=p=0 "$f")
  echo "$f video=$v audio=$a"
  case "$f" in
    *-silent.mp4) test -z "$a" && test "$v" = 12.000000 || exit 1 ;;
    *) test -n "$a"
       awk -v a="$a" -v v="$v" 'BEGIN {exit !(v>0 && a>0 && (a-v)^2 < (1/30+0.001)^2)}' ;;
  esac
done
