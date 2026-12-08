#!/usr/bin/env bash
# #1364 (retiring #1318's group tolerance): the v2 gap ledger is a build output, not a branch
# artefact. The checker derives it from the materialised pack at check time, so no merge group,
# no push and no branch can carry a stale hash row into the queue.
#
# This test proves the acceptance scenarios without a 104 MB pack copy:
#   P1.1  a fresh checkout with no ledger builds the ledger and passes
#   P1.2  a tree that tracks the path is refused by the guard (seeded-index self-test, both ways)
#   P1.3  a stale written ledger at the default path cannot affect the bare check
#   P2.1  two `--build --ledger` outputs of the same pack are byte-identical
#   P2.2  a zero-open ledger's self-test still exercises a ledger control (CA.2)
#
# Run: bash scripts/ci/tests/gap_ledger_group_test.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

# The pack is a build output (#1273). design-pack.sh --data builds it before this test; a
# standalone run on a fresh checkout materialises it here.
if [ ! -f docs/design/data/manifest.json ]; then
  bash scripts/ci/build-design-pack.sh
fi

ledger=docs/evidence/v2-gap-ledger.json

# P1.1: no ledger on disk at all — the bare check builds from sources and passes.
saved=""
if [ -e "$ledger" ]; then
  saved="$tmp/saved.json"
  mv "$ledger" "$saved"
fi
set +e
out=$(python3 -I scripts/check-v2-gap-ledger.py 2>&1)
rc=$?
set -e
if [ "$rc" = 0 ] && printf '%s' "$out" | grep -qF "v2-gap-ledger: PASS"; then
  ok "P1.1 a fresh checkout with no ledger builds and passes"
else
  bad "P1.1 a fresh checkout with no ledger failed: exit $rc"
  printf '%s\n' "$out" | tail -5
fi
[ -z "$saved" ] || mv "$saved" "$ledger"

# P1.2: a tracked path is refused. The guard's self-test seeds temporary indexes and proves the
# tracked predicate both ways; the bare guard proves this checkout tracks nothing.
if bash scripts/ci/check-v2-gap-ledger-untracked.sh --self-test >"$tmp/guard.log" 2>&1; then
  ok "P1.2 the guard detects a tracked ledger (seeded index)"
else
  bad "P1.2 the guard self-test failed"
  cat "$tmp/guard.log"
fi
if bash scripts/ci/check-v2-gap-ledger-untracked.sh >"$tmp/guard-bare.log" 2>&1; then
  ok "P1.2 this checkout does not track the ledger"
else
  bad "P1.2 this checkout tracks the ledger"
  cat "$tmp/guard-bare.log"
fi

# P1.3: a stale file at the default path must not influence the bare check — it never reads it.
if [ -e "$ledger" ]; then
  cp "$ledger" "$tmp/keep.json"
fi
printf '{"schema": "tampered", "rows": []}\n' >"$ledger"
set +e
out=$(python3 -I scripts/check-v2-gap-ledger.py 2>&1)
rc=$?
set -e
if [ "$rc" = 0 ] && printf '%s' "$out" | grep -qF "v2-gap-ledger: PASS"; then
  ok "P1.3 a stale written ledger cannot affect the bare check"
else
  bad "P1.3 the bare check read the stale written ledger: exit $rc"
  printf '%s\n' "$out" | tail -5
fi
if [ -e "$tmp/keep.json" ]; then cp "$tmp/keep.json" "$ledger"; else rm -f "$ledger"; fi

# P2.1: two builds of the same pack are byte-identical (the pack's git_sha pins the build).
if python3 -I scripts/check-v2-gap-ledger.py --build --ledger "$tmp/first.json" >"$tmp/first.log" 2>&1 \
  && python3 -I scripts/check-v2-gap-ledger.py --build --ledger "$tmp/second.json" >"$tmp/second.log" 2>&1; then
  if cmp -s "$tmp/first.json" "$tmp/second.json"; then
    ok "P2.1 two --build outputs are byte-identical"
  else
    bad "P2.1 two --build outputs differ"
    cmp "$tmp/first.json" "$tmp/second.json" || true
  fi
else
  bad "P2.1 a --build run failed"
  cat "$tmp/first.log" "$tmp/second.log" 2>/dev/null || true
fi

# P2.2 (CA.2): a healthy zero-open ledger's self-test must still exercise a ledger control. The
# control is the one the built ledger's row set selects: the fabricated open finding when the
# ledger carries no open row, the missing-open-finding removal otherwise.
set +e
out=$(python3 -I scripts/check-v2-gap-ledger.py --self-test 2>&1)
rc=$?
set -e
open_ids=$(printf '%s\n' "$out" | sed -nE 's/.*open ledger ids ([0-9]+).*/\1/p' | head -1)
control="missing open finding"
[ "${open_ids:-1}" = "0" ] && control="fabricated open finding on a zero-open ledger"
if [ "$rc" = 0 ] \
  && printf '%s\n' "$out" | grep -qE 'self-test: [1-9][0-9]* negative controls' \
  && printf '%s\n' "$out" | grep -qF "refused: $control"; then
  ok "P2.2 (CA.2) the self-test exercised its ledger control at open ledger ids ${open_ids:-unknown}"
else
  bad "P2.2 (CA.2) the self-test exercised no ledger control (exit $rc, control '$control')"
  printf '%s\n' "$out" | tail -8
fi

echo "gap_ledger_group_test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
