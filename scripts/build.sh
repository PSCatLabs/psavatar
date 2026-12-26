#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/platform.sh
if [[ $platform == Linux-* ]]; then
  cargo build --release --locked -p psavatar -p psavatar-linux
  exit 0
fi
cargo build --release --locked
contents=target/PSAvatar.app/Contents
mkdir -p "$contents/MacOS"
cp mac/Info.plist "$contents"
export CLANG_MODULE_CACHE_PATH="$PWD/target/clang-cache"
swiftc -O -import-objc-header mac/bridge.h mac/main.swift target/release/libpsavatar.a -o "$app"
codesign --force -s - target/PSAvatar.app
