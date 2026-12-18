#!/bin/bash
# Run a private child server for this app session. Never reuse a busy port.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ ! -x target/PSAvatar.app/Contents/MacOS/PSAvatar || ! -x target/flite/bin/flite || ! -x target/whisper/build/bin/whisper-cli || ! -f target/ggml-tiny.en.bin ]]; then
  bash scripts/setup.sh
fi
if curl -qs --noproxy '*' --max-time 1 http://127.0.0.1:18825/health >/dev/null; then
  echo 'Port 18825 is in use. Stop the other service first.' >&2
  exit 1
fi
echo 'Starting the local model. The first run downloads about 500 MB.'
bash scripts/local-model.sh &
server=$!
cleanup() {
  kill "$server" 2>/dev/null || true
  wait "$server" 2>/dev/null || true
}
trap cleanup EXIT
while ! curl -qfs --noproxy '*' --max-time 2 http://127.0.0.1:18825/health >/dev/null; do
  if ! kill -0 "$server" 2>/dev/null; then echo 'Model startup failed' >&2; exit 1; fi
  sleep 1
done
bash scripts/chat.sh "$@"
