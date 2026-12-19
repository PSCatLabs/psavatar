#!/bin/bash
# Rebuild a reversed catalog with an optional live profile for the guest.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
work=$(mktemp -d "$PWD/target/alternate.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp -R Cargo.toml Cargo.lock build.rs lib cast src tests demos examples mac scripts "$work/"
ln -s "$PWD/gallery" "$work/gallery"
export CARGO_TARGET_DIR="$PWD/target/alternate-build"
mkdir "$work/target"
ln -s "$CARGO_TARGET_DIR/release" "$work/target/release"
if [[ -x target/flite/bin/flite && ! -e "$work/target/flite" ]]; then
  ln -s "$PWD/target/flite" "$work/target/flite"
fi
cd "$work"
python3 - <<'PY'
from pathlib import Path
import json
ids = Path('cast/approved.json')
ids.write_text(json.dumps(json.loads(ids.read_text())[::-1]))
file = Path('cast/pebble/avatar.json')
data = json.loads(file.read_text())
data['profile'] = 'profile.json'
file.write_text(json.dumps(data))
PY
cat > cast/pebble/profile.json <<'PROFILE'
{
  "voice": "slt", "delivery": "dry", "modulate": true, "intent": "explain",
  "persona": "Pebble, an inquisitive pocket radio",
  "script": "Tuning in to {word}. The signal is clear."
}
PROFILE
cargo test --release --locked --test catalog --test runtime
target/release/psavatar catalog --live | python3 -c '
import json, sys
live = json.load(sys.stdin)
assert live[0]["id"] == "pebble" and live[0]["live"]["voice"] == "slt"
print("Live IDs", [e["id"] for e in live])
'
if [[ ${1:-} == --native ]]; then
  bash scripts/build.sh
  env -u PSAVATAR_URL -u PSAVATAR_VOICE target/PSAvatar.app/Contents/MacOS/PSAvatar --smoke
fi
