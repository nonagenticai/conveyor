#!/usr/bin/env bash
# conveyor#3282 — the guard suite is hermetic: this acceptance runs the suite under the exact
# polluted override environment the defect describes, and maps the suite's own verdict lines to
# `ok: <id>`.
#
# The defect (measured 2026-12-21, suite blob 224a0037e1 at main@a82d9f0dbb): an inherited
# CONVEYOR_PR_GATE=off flipped 11 of the 132 deny-pinning cases — the suite went green without
# the guards pinning anything. The fix scrubs the nine override, state and audit variables the
# guards honour before any guard loads. The verify ids HERMENV.1-4 are tagged in
# .claude/hooks/tests/test-guards.py; this harness proves them under the exact pollution the
# scenarios name:
#
#   HERMENV.1  under CONVEYOR_PR_GATE=off and the sibling vars every deny pin holds
#   HERMENV.2  the guards' audit paths are suite-owned temp paths, never ~/.claude
#   HERMENV.3  the scrub empties every override variable the guards honour
#   HERMENV.4  the pollution is real: an unscrubbed guard flips its deny
#
# The suite must exit 0 under the pollution: without the start-of-suite scrub the flipped cases
# redden it. The polluted audit/state paths must stay empty: a working scrub writes nothing into
# them. No network, no clock, no GitHub context.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

OUT="$(mktemp)"
POLLUTE_DIR="$(mktemp -d)"
trap 'rm -f "$OUT"; rm -rf "$POLLUTE_DIR"' EXIT

# The polluted environment: every variable the nine guards honour, set to a value that flips or
# redirects when honoured. CONVEYOR_PR_GATE=off is the measured flipper; the rest are the other
# half of the scrub. The audit/state paths point inside POLLUTE_DIR so a working run leaves the
# directory empty and a broken one is visible.
set +e
env \
  CONVEYOR_PR_GATE=off \
  DOR_VERDICT_JSON='{"schema":"unit-contract/v1","issue":1927,"ready":true,"gaps":[]}' \
  WIP_LANE_COUNT=0 \
  CLAUDE_PROJECT_DIR=/tmp \
  THRASH_STATE_DIR="$POLLUTE_DIR/thrash-state" \
  THRASH_AUDIT_LOG="$POLLUTE_DIR/thrash-audit.log" \
  WIP_OVERRIDE_LOG="$POLLUTE_DIR/wip-audit.log" \
  DOR_OVERRIDE_LOG="$POLLUTE_DIR/dor-audit.log" \
  GATE_OVERRIDE_AUDIT_LOG="$POLLUTE_DIR/gate-audit.log" \
  python3 -I .claude/hooks/tests/test-guards.py >"$OUT" 2>&1
rc=$?
set -e

if [ "$rc" -ne 0 ]; then
  echo "FAIL: the suite exited $rc under the polluted override env — a deny pin flipped" >&2
  tail -40 "$OUT" >&2
  exit 1
fi

fail=0
for id in HERMENV.1 HERMENV.2 HERMENV.3 HERMENV.4; do
  if grep -q "^PASS ${id}" "$OUT"; then
    echo "ok: $id"
  else
    echo "FAIL: $id not proven by the suite run" >&2
    grep "${id}" "$OUT" >&2 || true
    fail=1
  fi
done

# A working scrub writes nothing into the pollution's audit/state paths.
if [ -n "$(ls -A "$POLLUTE_DIR" 2>/dev/null)" ]; then
  echo "FAIL: the polluted audit/state paths received writes: $(ls -A "$POLLUTE_DIR" 2>/dev/null)" >&2
  fail=1
fi

exit "$fail"