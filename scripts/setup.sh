#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# -gt 1 || ( $# -eq 1 && $1 != --movie ) ]]; then
  echo "usage: bash scripts/setup.sh [--movie]" >&2
  exit 1
fi
mkdir -p target
checkout() {
  if [ ! -e "$1" ]; then git clone --depth 1 --branch "$2" "$3" "$1"; fi
  test "$(git -C "$1" rev-parse HEAD)" = "$4" || { echo "Unexpected revision in $1"; exit 1; }
}
checkout target/flite v2.2 https://github.com/festvox/flite.git e9e2e37c329dbe98bfeb27a1828ef9a71fa84f88
if [ ! -x target/flite/bin/flite ]; then
  (cd target/flite && ./configure && make -j4)
fi
if [[ ${1:-} == --movie ]]; then
  command -v ffmpeg >/dev/null && command -v ffprobe >/dev/null || {
    echo 'Install FFmpeg with ffprobe for movie export' >&2
    exit 1
  }
  cargo build --locked --release --bin psavatar
  exit 0
fi
checkout target/whisper v1.7.6 https://github.com/ggml-org/whisper.cpp a8d002cfd879315632a579e73f0148d06959de36
if [ ! -x target/whisper/build/bin/whisper-cli ]; then
  cmake -S target/whisper -B target/whisper/build -DGGML_METAL=OFF -DWHISPER_BUILD_TESTS=OFF -DBUILD_SHARED_LIBS=OFF
  cmake --build target/whisper/build --target whisper-cli --config Release -j 5
fi
if [ ! -f target/ggml-tiny.en.bin ]; then
  bash target/whisper/models/download-ggml-model.sh tiny.en target
fi
echo '921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f  target/ggml-tiny.en.bin' | shasum -a 256 -c -
if [ ! -x target/tools/bin/pscat ]; then
  cargo install --locked --root target/tools --version 0.8.0 --no-default-features --bin pscat pscat
fi
bash scripts/build.sh
