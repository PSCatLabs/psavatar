#!/bin/bash
# Publish the public site with an ordinary fast-forward push, outside the app checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/site.sh
release=$(mktemp -d target/pages-git.XXXXXX)
trap 'rm -rf "$release"' EXIT
git init --quiet -b gh-pages "$release"
git -C "$release" config user.name "$(git config user.name)"
git -C "$release" config user.email "$(git config user.email)"
git -C "$release" remote add origin "$(git remote get-url --push origin)"
previous=$(git ls-remote --heads origin refs/heads/gh-pages)
if [[ -n "$previous" ]]; then
  git -C "$release" fetch --depth=1 origin refs/heads/gh-pages
  # Keep the new worktree empty so obsolete assets disappear from the next tree.
  git -C "$release" reset --soft FETCH_HEAD
fi
cp -R target/pages/. "$release/"
git -C "$release" add --all
if git -C "$release" diff --cached --quiet; then
  echo 'Site already current'
  exit 0
fi
git -C "$release" commit --quiet -m "Publish PSAvatar guide from $(git rev-parse --short HEAD)"
git -C "$release" push origin HEAD:refs/heads/gh-pages
