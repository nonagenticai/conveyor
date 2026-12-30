#!/usr/bin/env bash
# Acceptance harness for conveyor#3564 P2 (LGFIX.2): the guard suite's DoR matrix is hermetic.
#
# It runs `.claude/hooks/tests/test-guards.py` from a checkout that has no generated
# `docs/design/data/msp.json` (the local-gate state) and asserts the unreadable-verdict case
# passed through the fake subprocess seam — never the real `scripts/ci/board.py` — and that the
# matrix recorded no unexpected real board.py call.
#
# Usage: bash scripts/ci/tests/guard_dor_hermetic.sh [LGFIX.2]
# @verify=LGFIX.2 the dor-unreadable-allow guard case admits through the fake board.py seam with no msp.json and no real board.py call
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|LGFIX.2) ;;
  *) echo "guard_dor_hermetic.sh: unknown scenario $only" >&2; exit 2 ;;
esac

out="$(mktemp "${TMPDIR:-/tmp}/guard-dor-hermetic.XXXXXX")"
trap 'rm -f "$out"' EXIT

rc=0
python3 .claude/hooks/tests/test-guards.py >"$out" 2>&1 || rc=$?

if [ "$rc" -eq 0 ] \
   && grep -q '^PASS dor-unreadable-allow ' "$out" \
   && ! grep -q '^FAIL dor-unreadable-allow' "$out" \
   && ! grep -q '^FAIL dor-matrix-no-real-board' "$out"; then
  echo "ok: LGFIX.2 dor-unreadable-allow admits visibly through the fake board.py seam with no msp.json and no real board.py call"
else
  echo "FAIL: LGFIX.2 guard fixture rc=$rc"
  grep -E 'dor-unreadable-allow|dor-matrix-no-real-board|^FAIL' "$out" | head -20
  exit 1
fi
