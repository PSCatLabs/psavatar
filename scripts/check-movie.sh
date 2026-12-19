#!/bin/bash
# Exercise the local, single-take path separately from the model-free Rust tests.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/setup.sh --movie
work=$(mktemp -d "$PWD/target/take.XXXXXX")
trap 'rm -rf "$work"' EXIT
bin=target/release/psavatar
"$bin" movie companion "$work/first.mp4" --turned --save-clip --delivery skeptical < examples/postcard.txt
"$bin" replay "$work/first" "$work/replay.mp4"
cmp "$work/first.mp4" "$work/replay.mp4"
"$bin" movie machine "$work/second.mp4" < examples/postcard.txt
test ! -e "$work/second"
"$bin" movie lumen "$work/lumen.mp4" --voice awb --delivery dry < examples/lantern.txt
python3 - "$work" <<'PY'
import json, subprocess, sys
from pathlib import Path

work = Path(sys.argv[1])
assert json.loads((work/'first/clip.json').read_text())['view']
events = [json.loads(line) for line in (work/'first/events.jsonl').read_text().splitlines()]
assert events[0]['name'] == 'skeptical'
assert {'MBP', 'rest', 'O'} <= {e['name'] for e in events if e['kind'] == 'viseme'}
for movie in (work/'first.mp4', work/'second.mp4', work/'lumen.mp4'):
    probe = subprocess.check_output(['ffprobe', '-v', 'error', '-show_streams', '-of', 'json', movie])
    video, audio = json.loads(probe)['streams']
    assert video['codec_name'] == 'h264' and audio['codec_name'] == 'aac'
    assert (video['width'], video['height'], video['r_frame_rate']) == (960, 540, '30/1')
    v, a = float(video['duration']), float(audio['duration'])
    assert min(v, a) > 0 and abs(v-a) < 1/30 + .001
    pcm = subprocess.check_output(['ffmpeg', '-v', 'error', '-i', movie, '-f', 's16le', '-'])
    assert any(pcm)
    print(movie.name, 'video', v, 'audio', a)
PY
