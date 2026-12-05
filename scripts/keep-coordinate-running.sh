#!/bin/sh
set -eu

SCRIPTS=$(cd "$(dirname "$0")" && pwd)
ADDRESS="${COORDINATE_ADDRESS:-}"
if [ -z "$ADDRESS" ]; then
  ADDRESS=$(gh api "repos/$GITHUB_REPOSITORY" --jq .homepage 2>/dev/null || true)
fi

if [ -z "$ADDRESS" ]; then
  echo "Your copy has no address yet, so reminders wait until someone opens Coordinate"
elif curl --fail --silent --show-error --max-time 60 "${ADDRESS%/}/api/reminders/send-due"; then
  echo "Sent any reminders that were due"
else
  echo "::warning::Couldn't reach $ADDRESS to send reminders"
fi

case "${COORDINATE_AUTOMATIC_UPDATES:-on}" in
  off | false | no)
    echo "Automatic updates are off"
    exit 0
    ;;
esac

sh "$SCRIPTS/get-coordinate-updates.sh" ${COORDINATE_SOURCE:+"$COORDINATE_SOURCE"}
git push --quiet origin HEAD:main
