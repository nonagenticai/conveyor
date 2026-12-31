#!/usr/bin/env bash
# The walk SPA's plain-HTTP sign-in fix and async-boot corpus waits (conveyor#4373).
# No server, database or network: the node unit tests and the committed corpus grounding.
#
# Scenario bindings:
#   walklogin.1 -> apps/walk/src/auth/pkce.test.js (plain-JS SHA-256 S256)
#   walklogin.2 -> apps/walk/src/auth/index.test.js (session marker, no stored token)
# @verify=walklogin.3 — every route scenario waits for h1 and the corpus still grounds every route
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

filter="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

pkce() {
  local out
  if out=$(node --test apps/walk/src/auth/pkce.test.js 2>&1); then
    ok walklogin.1
  else
    bad "walklogin.1: $out"
  fi
}

session() {
  local out
  if out=$(node --test apps/walk/src/auth/index.test.js 2>&1); then
    ok walklogin.2
  else
    bad "walklogin.2: $out"
  fi
}

corpus() {
  local out routes waits hud
  routes=$(python3 -I -c 'import json,sys; print(len(json.load(open(sys.argv[1]))["routes"]))' docs/evidence/walk-census.json)
  waits=$(grep -h -F 'And I wait for "h1" within 20000 ms' apps/walk/features/*.feature | wc -l | tr -d ' ' || true)
  if [ "$waits" -lt "$routes" ]; then
    bad "walklogin.3: $waits wait steps for $routes census routes"
    return
  fi
  hud=$(grep -h -F 'I expect the page to have a ".hud-actions" element' apps/walk/features/*.feature | wc -l | tr -d ' ' || true)
  if [ "$hud" -lt "$routes" ]; then
    bad "walklogin.3: $hud signed-in shell assertions for $routes census routes"
    return
  fi
  if ! out=$(python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json 2>&1); then
    bad "walklogin.3: $out"
    return
  fi
  ok walklogin.3
}

case "$filter" in
  walklogin.1) pkce ;;
  walklogin.2) session ;;
  walklogin.3) corpus ;;
  "") pkce; session; corpus ;;
  *) echo "unknown filter: $filter" >&2; exit 2 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "walk_login: failures above"
  exit 1
fi
echo "walk_login: all cases passed"
