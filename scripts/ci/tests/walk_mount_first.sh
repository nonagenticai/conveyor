#!/usr/bin/env bash
# Walk destinations mount their heading before backend reads (#4582).
#
# The measured failure: destinations awaited `ctx.api.invoke(...)` reads inside `render()` before
# returning the element that carries the h1, and `shell.js` appends that element only after
# `render()` resolves. On the live app slow reads (10–25 s) made the 20 s h1 wait in
# `apps/walk/features/portfolio.feature` fail for `/`, `/portfolio`, `/execution`, `/meetings`,
# `/meetings/:id` and `/plan`.
#
# Scenarios (pass one, or `all`):
#   WALKMOUNT.1  the mount-first node tests: h1 present synchronously while reads are pending;
#                the body is populated after resolve; on reject the h1 stays and a .problem
#                region is rendered — plus the existing destination tests they touch
#   WALKMOUNT.2  every walk unit test (`find src -name '*.test.js' -exec node --test {} +`)
#                passes and the CI manifest check exits 0
#
# Offline: node:test only. No network, browser, database or backend.
#
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=WALKMOUNT.1
# @verify=WALKMOUNT.2
set -uo pipefail

root="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$root" ]; then
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$root" || {
  echo "FAIL: cannot cd to repository root" >&2
  exit 1
}

scenario="${1:-all}"
case "$scenario" in
  WALKMOUNT.1|WALKMOUNT.2|all) ;;
  *)
    echo "usage: bash scripts/ci/tests/walk_mount_first.sh WALKMOUNT.1|WALKMOUNT.2|all" >&2
    exit 2
    ;;
esac

if ! command -v node >/dev/null 2>&1; then
  echo "FAIL: node is required to run the walk unit tests" >&2
  exit 1
fi

fail=0

run_cmd() { # label command-string
  local label="$1" cmd="$2"
  local out rc
  out="$(bash -c "$cmd" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: $label (exit $rc)" >&2
    printf '%s\n' "$out" | tail -40 >&2
    fail=1
    return 1
  fi
  return 0
}

run_walkmount_1() {
  local before="$fail"
  run_cmd "WALKMOUNT.1 mount-first and touched destination tests" \
    "cd apps/walk && node --test src/destinations/mount-first.test.js src/destinations/execution.test.js src/destinations/detail-unavailable.test.js" || true
  if [ "$fail" -eq "$before" ]; then
    echo "ok: WALKMOUNT.1 destinations mount their h1 synchronously while backend reads are pending, resolved, or rejected"
    return 0
  fi
  return 1
}

run_walkmount_2() {
  local before="$fail"
  run_cmd "WALKMOUNT.2 walk unit suite" \
    "cd apps/walk && find src -name '*.test.js' -exec node --test {} +" || true
  run_cmd "WALKMOUNT.2 CI manifest check" \
    "python3 -I scripts/ci/check_ci_manifest.py --check" || true
  if [ "$fail" -eq "$before" ]; then
    echo "ok: WALKMOUNT.2 every walk unit test passes and the CI manifest check stays green"
    return 0
  fi
  return 1
}

case "$scenario" in
  WALKMOUNT.1)
    run_walkmount_1
    ;;
  WALKMOUNT.2)
    run_walkmount_2
    ;;
  all)
    run_walkmount_1 || true
    run_walkmount_2 || true
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
