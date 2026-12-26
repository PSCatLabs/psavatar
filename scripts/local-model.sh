#!/bin/bash
# Optional, isolated demo server. Leave this terminal open.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/platform.sh
case $platform in
  Darwin-*) archive=llama.zip dir=. build=macos-arm64 sum=31dae7dd02b57cf96291742b79c8ac5dd1be88e70835e8a57a2556f35e7f87a0 ;;
  Linux-*) archive=llama-linux.zip dir=linux build=ubuntu-x64 sum=66244356dd242ae3a2510929ec4a840db65a3f9e7ad712918dbf02a266badfa5
    # The default thread count competes with rendering and stalls some replies.
    export LLAMA_ARG_THREADS=${LLAMA_ARG_THREADS:-4} ;;
esac
mkdir -p target/llama
cd target/llama
fetch() {
 if [ ! -f "$1" ]; then
   curl -fLsS --retry 2 "$2" -o "$1.part"
   echo "$3  $1.part" | shasum -a 256 -c -
   mv "$1.part" "$1"
 fi
 echo "$3  $1" | shasum -a 256 -c -
}
fetch "$archive" "https://github.com/ggml-org/llama.cpp/releases/download/b6000/llama-b6000-bin-$build.zip" "$sum"
fetch qwen.gguf https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/qwen2.5-0.5b-instruct-q4_k_m.gguf 74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db
unzip -qo "$archive" -d "$dir"
server=$(find "$dir" -name llama-server -type f | head -1)
exec "$server" --host 127.0.0.1 --port 18825 --ctx-size 4096 -m qwen.gguf -a qwen --log-disable
