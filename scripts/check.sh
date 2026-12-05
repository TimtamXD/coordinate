#!/usr/bin/env bash
# why: one tracked check run, stages side by side, one timed line each, logs kept per branch
set -uo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
BRANCH="$(git rev-parse --abbrev-ref HEAD 2>/dev/null | tr '/' '-')"
LOGS="$ROOT/.check/$BRANCH"
STAGE_LIMIT_SECONDS=300
WITH_E2E=false
WITH_CONTAINERS=false
for option in "$@"; do
  case "$option" in
    --e2e) WITH_E2E=true ;;
    --containers) WITH_CONTAINERS=true ;;
    *) echo "Usage: scripts/check.sh [--e2e] [--containers]"; exit 2 ;;
  esac
done
mkdir -p "$LOGS"
STARTED=$(date +%s)
FAILED=0
PIDS=()
trap 'kill "${PIDS[@]}" 2>/dev/null' EXIT INT TERM

stage() {
  local name="$1"; shift
  local begun=$(date +%s)
  if timeout "$STAGE_LIMIT_SECONDS" bash -c "$*" > "$LOGS/$name.log" 2>&1; then
    echo "ok    $name $(( $(date +%s) - begun ))s"
  else
    echo "FAIL  $name $(( $(date +%s) - begun ))s  (see .check/$BRANCH/$name.log)"
    return 1
  fi
}

run_side_by_side() {
  PIDS=()
  for entry in "$@"; do
    stage "${entry%%::*}" "${entry#*::}" & PIDS+=($!)
  done
  for pid in "${PIDS[@]}"; do wait "$pid" || FAILED=1; done
}

stage install "cd web && npm ci --silent" || FAILED=1
run_side_by_side \
  "rust-lint::cargo fmt --check && cd server && cargo fmt --check && cargo clippy -q --all-targets -- -D warnings" \
  "aws-lint::cd aws && cargo fmt --check && cargo clippy -q --all-targets --profile function-test --target-dir ../target/aws -- -D warnings" \
  "rust-tests::cd server && cargo test -q --no-fail-fast" \
  "typecheck::cd web && npx tsc -b" \
  "lint::cd web && npx eslint src tests" \
  "unit-tests::cd web && npx vitest run --reporter=dot" \
  "quality::node scripts/quality.mjs" \
  "duplication::cd web && npx jscpd src ../server/src --config .jscpd.json --silent"
stage web-build "cd web && npx vite build" || FAILED=1
run_side_by_side \
  "home-build::cd server && cargo build --release -q" \
  "vercel-function-build::cargo build -q --profile function-test --bin coordinate" \
  "aws-function::cd aws && cargo test -q --profile function-test --target-dir ../target/aws && cargo build -q --profile function-test --target-dir ../target/aws"
if $WITH_E2E; then
  stage e2e "cd web && npx playwright test --reporter=dot --trace off" || FAILED=1
fi
if $WITH_CONTAINERS; then
  stage containers "cd web && npx playwright test -c playwright.containers.config.ts --reporter=dot --trace off" || FAILED=1
fi

TOTAL=$(( $(date +%s) - STARTED ))
RESULT=$([ $FAILED -eq 0 ] && echo pass || echo fail)
echo "$BRANCH $(git rev-parse --short HEAD) $RESULT ${TOTAL}s" | tee "$LOGS/summary.txt"
exit $FAILED
