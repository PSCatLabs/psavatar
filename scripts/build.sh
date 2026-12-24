#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked
app=target/PSAvatar.app/Contents
mkdir -p "$app/MacOS"
cp mac/Info.plist "$app"
export CLANG_MODULE_CACHE_PATH="$PWD/target/clang-cache"
swiftc -O -import-objc-header mac/bridge.h mac/main.swift mac/cast.swift target/release/libpsavatar.a -o "$app/MacOS/PSAvatar"
codesign --force -s - target/PSAvatar.app
