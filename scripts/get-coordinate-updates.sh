#!/bin/sh
set -eu

SOURCE="${1:-https://codeload.github.com/timmytamz/coordinate/tar.gz/refs/heads/main}"
OWN_JOBS=".github/workflows"
LATEST=$(mktemp -d)
trap 'rm -rf "$LATEST"' EXIT

AUTHOR_EMAIL=$(git var GIT_AUTHOR_IDENT | sed 's/.*<\(.*\)>.*/\1/')
if ! printf '%s' "$AUTHOR_EMAIL" | grep -Eq '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]+$' || [ "${AUTHOR_EMAIL#+}" != "$AUTHOR_EMAIL" ]; then
  echo "Refusing to update: the author email '$AUTHOR_EMAIL' is not a real address, and Vercel blocks deploys it can't match to a person" >&2
  exit 1
fi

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
