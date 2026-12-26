#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
source scripts/platform.sh
unset PSAVATAR_URL PSAVATAR_KEY
"$app" --smoke
