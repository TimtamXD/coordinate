#!/bin/sh
set -eu

SOURCE="${1:-https://codeload.github.com/timmytamz/coordinate/tar.gz/refs/heads/main}"
OWN_JOBS=".github/workflows"
LATEST=$(mktemp -d)
trap 'rm -rf "$LATEST"' EXIT

curl -fsSL "$SOURCE" | tar -xz -C "$LATEST" --strip-components=1
git ls-files -z | grep -zv "^$OWN_JOBS/" | xargs -0 -r rm -f
(cd "$LATEST" && tar --exclude="./$OWN_JOBS" -cf - .) | tar -xf -
git add -A
if git diff --cached --quiet; then
  echo "Already up to date"
  exit 0
fi
git commit -q -m "Get the latest Coordinate"
echo "Updated to the latest Coordinate"
