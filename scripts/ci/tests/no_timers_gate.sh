#!/usr/bin/env bash
# no_timers_gate.sh — the S06 no-timers gate (RESA.1): product source arms no wall-clock timer.
# @verify=RESA.1
#
#   bash scripts/ci/tests/no_timers_gate.sh
#   bash scripts/ci/tests/no_timers_gate.sh --self-test
#
# The standing scope is the product source: the product crates (`crates/*/src`) and
# `apps/server/src`. The plan's literal `rg 'setInterval' crates apps` matched five browser-UI
# calls under apps/walk (a later application) and two non-product files; those are out of scope
# (docs/evidence/platform-perf/no-timers-receipt.txt). The gate prints the scanned set so a run
# records what it measured, exits 0 on an empty scoped run, 1 on a product-source timer, and 2
# when the scan itself failed (rg missing or no files selected).
#
# The scan lives here once: gate_text.sh sources this file with NO_TIMERS_GATE_LIB_ONLY=1 and
# calls `no_timers_scan`, so the live command, the scope and the plan's literal cannot drift.
set -euo pipefail

# The standing command text the S06 plan and its receipt name (PERF.8).
NO_TIMERS_SCOPE_COMMAND="rg -n 'setInterval' crates/*/src apps/server/src"
NO_TIMERS_PATTERN='setInterval'

# no_timers_scan [root] [pattern] — scan crates/*/src + apps/server/src under `root` ("" = cwd).
# Prints the scanned set; returns 0 clean, 1 hit, 2 scan error.
no_timers_scan() {
  local root="${1:-}" pattern="${2:-$NO_TIMERS_PATTERN}"
  local -a paths
  if [ -n "$root" ]; then
    paths=("$root"/crates/*/src "$root"/apps/server/src)
  else
    paths=(crates/*/src apps/server/src)
  fi

  local files rc=0
  if command -v rg >/dev/null 2>&1; then
    files="$(rg --files "${paths[@]}" 2>/dev/null)" || rc=$?
  else
    files="$(find "${paths[@]}" -type f 2>/dev/null)" || rc=$?
  fi
  if [ "$rc" -ne 0 ]; then
    echo "no_timers_gate: FAIL — the scope could not be listed (lister exited $rc)" >&2
    return 2
  fi
  local count
  count="$(printf '%s\n' "$files" | grep -c . || true)"
  if [ "$count" -eq 0 ]; then
    echo "no_timers_gate: FAIL — the scope selected no files" >&2
    return 2
  fi
  echo "no_timers_gate: scanned set: crates/*/src apps/server/src ($count files; product source only)"

  local out rc2=0
  if command -v rg >/dev/null 2>&1; then
    out="$(rg -n --no-heading "$pattern" "${paths[@]}" 2>&1)" || rc2=$?
  else
    out="$(grep -rnH -- "$pattern" "${paths[@]}" 2>&1)" || rc2=$?
    # grep exits 2 on a real scan error; normalise to the rg contract (0 hit, 1 none).
    if [ "$rc2" -eq 2 ]; then rc2=2; fi
  fi
  if [ "$rc2" -eq 0 ]; then
    echo "no_timers_gate: FAIL — product-source $pattern found:" >&2
    printf '%s\n' "$out" >&2
    return 1
  fi
  if [ "$rc2" -ne 1 ]; then
    echo "no_timers_gate: FAIL — the scanner exited $rc2:" >&2
    printf '%s\n' "$out" >&2
    return 2
  fi
  echo "no_timers_gate: OK — no product-source $pattern"
  return 0
}

# Sourced by gate_text.sh: definitions only, no execution.
if [ "${NO_TIMERS_GATE_LIB_ONLY:-0}" = "1" ]; then
  return 0 2>/dev/null || exit 0
fi

cd "$(git rev-parse --show-toplevel)"

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/no-timers-selftest.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$tmp/crates/demo/src" "$tmp/apps/server/src" "$tmp/apps/walk/src"
  printf 'export const ready = true;\n' > "$tmp/crates/demo/src/lib.ts"
  printf 'export const boot = 1;\n' > "$tmp/apps/server/src/main.ts"
  # apps/walk is out of scope: its browser-UI timer must not trip the product-source gate.
  printf 'setInterval(() => {}, 1000);\n' > "$tmp/apps/walk/src/timer.js"
  if ! no_timers_scan "$tmp" >/dev/null 2>&1; then
    echo "no_timers_gate self-test: FAIL — a clean product source (with an out-of-scope apps/walk timer) did not exit 0" >&2
    exit 1
  fi
  printf 'setInterval(() => {}, 1000);\n' > "$tmp/apps/server/src/timer.ts"
  rc_hit=0
  no_timers_scan "$tmp" >/dev/null 2>&1 || rc_hit=$?
  if [ "$rc_hit" -ne 1 ]; then
    echo "no_timers_gate self-test: FAIL — a product-source setInterval exited $rc_hit (expected 1)" >&2
    exit 1
  fi
  echo "no_timers_gate self-test: OK — clean scope exits 0 (apps/walk excluded), a product-source hit exits 1"
  exit 0
fi

status=0
no_timers_scan "" || status=$?
exit "$status"
