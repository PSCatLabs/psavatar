#!/bin/bash
# Optional, isolated Apple Silicon demo server. Leave this terminal open.
set -euo pipefail
cd "$(dirname "$0")/.."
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
fetch llama.zip https://github.com/ggml-org/llama.cpp/releases/download/b6000/llama-b6000-bin-macos-arm64.zip 31dae7dd02b57cf96291742b79c8ac5dd1be88e70835e8a57a2556f35e7f87a0
fetch qwen.gguf https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/qwen2.5-0.5b-instruct-q4_k_m.gguf 74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db
unzip -qo llama.zip
server=$(find . -name llama-server -type f | head -1)
exec "$server" --host 127.0.0.1 --port 18825 --ctx-size 4096 -m qwen.gguf -a qwen --log-disable
