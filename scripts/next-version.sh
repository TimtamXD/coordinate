#!/bin/sh
set -eu

LATEST="${1:-}"
TITLE="${2:-}"
LABELS="${3:-}"
[ -n "$LATEST" ] || LATEST="v0.0.0"

if ! printf '%s' "$LATEST" | grep -Eq '^v?[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "The latest release '$LATEST' isn't a version like v1.2.3" >&2
  exit 1
fi

NUMBERS=${LATEST#v}
MAJOR=${NUMBERS%%.*}
MINOR_AND_BUG=${NUMBERS#*.}
MINOR=${MINOR_AND_BUG%%.*}
BUG=${MINOR_AND_BUG#*.}

has_label() {
  printf ',%s,' "$LABELS" | grep -Eiq ",[[:space:]]*$1[[:space:]]*,"
}

if has_label major; then
  echo "v$((MAJOR + 1)).0.0"
elif has_label bug || printf '%s' "$TITLE" | grep -Eiq '^fix(es|ed)?\b'; then
  echo "v$MAJOR.$MINOR.$((BUG + 1))"
else
  echo "v$MAJOR.$((MINOR + 1)).0"
fi
