#!/bin/bash
set -eu
mkdir -p gallery
for f in demos/*.ps; do
  name=$(basename "$f" .ps)
  "${PSCAT:-target/tools/bin/pscat}" --transparent --png "gallery/$name.png" "$f"
done
