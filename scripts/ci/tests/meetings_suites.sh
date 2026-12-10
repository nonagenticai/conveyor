#!/usr/bin/env bash
# meetings_suites.sh — the meetings suite gate (package C, UI.11).
#
# @verify=UI.11 bash scripts/ci/tests/meetings_suites.sh
#
# The gate definition is the T19 record: "the eight meetings suites and meetings.spec.ts".
# The eight, named in docs/evidence/tranche-review/inputs/v4/inception-T19.md, are the
# crates/api meetings targets below; the web room spec is apps/web/e2e/meetings.spec.ts.
# (apps/walk/e2e/portfolio-organisation/meetings.spec.ts is a different walk suite and is
# deliberately NOT part of this gate.)
#
#   bash scripts/ci/tests/meetings_suites.sh --list --check   # assert the set, run nothing
#   bash scripts/ci/tests/meetings_suites.sh                  # run all eight + the web spec
set -euo pipefail

ROOT="${MEETINGS_SUITES_ROOT:-$(git rev-parse --show-toplevel)}"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

SUITES=(
  meetings_policy
  meetings_agenda
  meetings_attendance
  meetings_decision
  meetings_outcomes
  meetings_human_seat
  meetings_metering
  meetings_console
)
WEB_SPEC="apps/web/e2e/meetings.spec.ts"

check_tree() {
  local suite path
  for suite in "${SUITES[@]}"; do
    path="crates/api/tests/$suite.rs"
    [ -f "$path" ] || fail "missing suite: $path"
  done
  [ -f "$WEB_SPEC" ] || fail "missing suite: $WEB_SPEC"
}

list_suites() {
  local suite
  for suite in "${SUITES[@]}"; do
    echo "cargo:crates/api/tests/$suite.rs"
  done
  echo "playwright:$WEB_SPEC"
}

run_suites() {
  local suite rc
  for suite in "${SUITES[@]}"; do
    echo "== cargo test -p conveyor-api --test $suite"
    rc=0
    cargo test -p conveyor-api --test "$suite" || rc=$?
    [ "$rc" -eq 0 ] || fail "suite failed: crates/api/tests/$suite.rs (exit $rc)"
  done
  command -v npx >/dev/null 2>&1 || fail "npx (Playwright) not found; cannot run $WEB_SPEC"
  echo "== npx playwright test e2e/meetings.spec.ts (apps/web)"
  rc=0
  ( cd apps/web && npx playwright test e2e/meetings.spec.ts ) || rc=$?
  [ "$rc" -eq 0 ] || fail "suite failed: $WEB_SPEC (exit $rc)"
  echo "OK: the eight meetings suites and $WEB_SPEC passed"
}

mode=run
for arg in "$@"; do
  case "$arg" in
    --list)  mode=list ;;
    --check) mode=check ;;
    -h|--help)
      echo "usage: meetings_suites.sh [--list] [--check]" >&2
      exit 0 ;;
    *) fail "unknown option: $arg" ;;
  esac
done

check_tree
case "$mode" in
  list)  list_suites; echo "OK: all eight suites and $WEB_SPEC exist" ;;
  check) echo "OK: all eight suites and $WEB_SPEC exist" ;;
  run)   run_suites ;;
esac
