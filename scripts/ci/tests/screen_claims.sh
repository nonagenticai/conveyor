#!/usr/bin/env bash
# screen_claims.sh — the executed per-scenario proof for the screen claim unit (#2997).
#
# Usage:
#   bash scripts/ci/tests/screen_claims.sh SCR.GAP.1
#   bash scripts/ci/tests/screen_claims.sh SCR.GAP.2
#
# scenario_attest.py runs this harness for the Verify: lines in the issue body and reads its
# `ok: <ID>` / `FAIL: <ID>` lines. Each id runs the real offline check and exits non-zero unless
# it passed.
#
# @verify=SCR.GAP.1
# @verify=SCR.GAP.2
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

id="${1:-}"

run() {
  local log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/screen-claims.XXXXXX")"
  "$@" >"$log" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id — exit $rc: $(tail -1 "$log" 2>/dev/null)"
  fi
  rm -f "$log"
  return "$rc"
}

case "$id" in
  SCR.GAP.1)
    # Build the claims feed from the ledger and check it against the registry: every non-PROVEN
    # screen row names an OPEN unit (#2997); a closed or absent recorded issue is refused.
    python3 scripts/build-coverage.py >/dev/null 2>&1 || {
      echo "FAIL: SCR.GAP.1 — build-coverage.py failed"
      exit 1
    }
    run python3 -I scripts/ci/check-claims-feed.py
    ;;
  SCR.GAP.2)
    # Offline proof of the screen proof rule and the static inventory: the snapshot marker must
    # name a revision (attribute-only is UNPROVEN), an exercised 2xx read control is PROVEN, a
    # failing control is FALSE, the page-read control is a manifest-derived read control, and
    # the claims ledger is internally consistent. The live signed-in probe is deployment-gated
    # and named as deferred in the issue DoD evidence.
    for script in \
      "scripts/ci/tests/claim_screens_inventory.py --inventory" \
      "scripts/ci/tests/claim_screens_inventory.py --self-test" \
      "scripts/ci/tests/claim_screens_inventory.py --unmapped" \
      "scripts/verify-claims.py --check"; do
      # shellcheck disable=SC2086
      python3 -I $script >/dev/null 2>&1 || {
        echo "FAIL: SCR.GAP.2 — $script failed"
        exit 1
      }
    done
    node --check docs/design/v2.js >/dev/null 2>&1 || {
      echo "FAIL: SCR.GAP.2 — v2.js syntax"
      exit 1
    }
    node --check docs/design/scripts/claim-screens.cjs >/dev/null 2>&1 || {
      echo "FAIL: SCR.GAP.2 — claim-screens.cjs syntax"
      exit 1
    }
    run true
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected SCR.GAP.1 or SCR.GAP.2)"
    exit 1
    ;;
esac
