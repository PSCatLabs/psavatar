#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
unset PSAVATAR_URL PSAVATAR_KEY
target/PSAvatar.app/Contents/MacOS/PSAvatar --smoke
