#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
model=target/ggml-base.en.bin
curl -fLsS --retry 2 https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.en.bin -o "$model.part"
echo "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002  $model.part" | shasum -a 256 -c -
mv "$model.part" "$model"
