#!/usr/bin/env sh
# why: one command from nothing to a live Coordinate on your own Vercel, with a Turso database made for you
set -eu
REPOSITORY="https://github.com/timmytamz/coordinate"
VERCEL="npx --yes vercel@latest"

if [ ! -f vercel.json ] || ! grep -q coordinate vercel.json 2>/dev/null; then
  if [ ! -d coordinate ]; then git clone --depth 1 "$REPOSITORY" coordinate; fi
  cd coordinate
fi

$VERCEL whoami >/dev/null 2>&1 || $VERCEL login
$VERCEL link --yes --project coordinate-home
$VERCEL env ls production 2>/dev/null | grep -q TURSO_DATABASE_URL || $VERCEL integration add tursocloud/database --name coordinate-db
$VERCEL deploy --prod --yes
