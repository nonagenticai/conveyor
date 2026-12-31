#!/usr/bin/env bash
# keybind_gap_provisioning-lsr.sh — gap unit #3420 key binding harness.
#
# Scenario rows (tags live on the dedicated Rust tests this harness runs):
#   @verify=KBR.PROVLSR.2167  #2167 PROJ.1, PROJ.2, PROJ.3, PROJ.4 bound and executed
#   @verify=KBR.PROVLSR.2440  #2440 PRV.P1.1–PRV.P3.3 bound and executed
#   @verify=KBR.PROVLSR.3047  #3047 LSR-1.1, LSR-1.2, LSR-3.1 bound and executed
#
# Usage: bash scripts/ci/tests/keybind_gap_provisioning-lsr.sh [KBR.PROVLSR.2167|2440|3047]
#
# Runs the dedicated Rust tests in crates/actions/tests/keybind_gap_provisioning_lsr.rs through
# the cargo test runner, bash-greps that every listed unbound key carries a literal
# @verify=<KEY> tag in that file, and runs the offline verify_id_audit on this harness. The
# `ok: <id>` verdict lines are printed only after all three succeed.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.PROVLSR.2167|KBR.PROVLSR.2440|KBR.PROVLSR.3047) ;;
  *) echo "keybind_gap_provisioning-lsr: unknown scenario: $only" >&2; exit 2 ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_provisioning_lsr.rs"
fail=0

cargo test -p conveyor-actions --test integration keybind_gap_provisioning_lsr
rc=$?
if [ "$rc" -ne 0 ]; then
  echo "FAIL: cargo test -p conveyor-actions --test integration keybind_gap_provisioning_lsr exited $rc" >&2
  fail=1
fi

check_keys() { # scenario-id key...
  local id="$1"
  shift
  local missing=0 key
  for key in "$@"; do
    if ! grep -qF "@verify=$key" "$TEST_FILE"; then
      echo "FAIL: $id — missing literal @verify=$key tag in $TEST_FILE" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
}

if [ "$fail" -eq 0 ]; then
  check_keys KBR.PROVLSR.2167 PROJ.1 PROJ.2 PROJ.3 PROJ.4 || fail=1
fi
if [ "$fail" -eq 0 ]; then
  check_keys KBR.PROVLSR.2440 PRV.P1.1 PRV.P1.2 PRV.P1.3 PRV.P2.1 PRV.P2.2 PRV.P2.3 PRV.P3.1 PRV.P3.2 PRV.P3.3 || fail=1
fi
if [ "$fail" -eq 0 ]; then
  check_keys KBR.PROVLSR.3047 LSR-1.1 LSR-1.2 LSR-3.1 || fail=1
fi

if [ "$fail" -eq 0 ]; then
  python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id --json "$0" >/dev/null
  if [ "$?" -ne 0 ]; then
    echo "FAIL: verify_id_audit --fail-on missing-id reported a missing-id" >&2
    fail=1
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits KBR.PROVLSR.2167; then echo "ok: KBR.PROVLSR.2167"; fi
if emits KBR.PROVLSR.2440; then echo "ok: KBR.PROVLSR.2440"; fi
if emits KBR.PROVLSR.3047; then echo "ok: KBR.PROVLSR.3047"; fi
exit 0
