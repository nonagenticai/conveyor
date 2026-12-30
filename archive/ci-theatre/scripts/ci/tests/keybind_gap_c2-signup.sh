#!/usr/bin/env bash
# conveyor#3417 — gap-unit key binding for C2 data governance (#2796) and signup / Telegram
# approval / approval-driven provisioning (#2987).
#
# @verify=KBR.C2SIGNUP.2796 — #2796 RUP-C2.3–RUP-C2.7 bound on executed dedicated Rust tests
# (RUP-C2.1 and RUP-C2.2 are removed with their archived data-governance/data-quality checks,
# Batch B #4369)
# @verify=KBR.C2SIGNUP.2987 — #2987 RUP-SIGNUP.1–RUP-SIGNUP.4 bound on executed dedicated Rust tests
#
# Usage: bash scripts/ci/tests/keybind_gap_c2-signup.sh [KBR.C2SIGNUP.2796|KBR.C2SIGNUP.2987]
#        (no argument checks every scenario)
#
# The dedicated Rust integration tests in crates/actions/tests/keybind_gap_c2_signup.rs carry
# the scenario behaviour; cargo test runs them in this harness. Only after the Rust tests pass,
# every listed key is literally tagged on that test file, and the static id audit is clean does
# the harness emit the attester-readable verdict lines.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$0")/../../.." && pwd))"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.C2SIGNUP.2796|KBR.C2SIGNUP.2987) ;;
  *) echo "keybind_gap_c2-signup: unknown scenario: $only" >&2; exit 2 ;;
esac

TEST_FILE="crates/actions/tests/keybind_gap_c2_signup.rs"
if [ ! -f "$TEST_FILE" ]; then
  echo "keybind_gap_c2-signup: $TEST_FILE is missing" >&2
  exit 1
fi

fail=0

# Every listed unbound key must carry a literal @verify=<KEY> tag in the dedicated Rust test file.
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

check_keys KBR.C2SIGNUP.2796 RUP-C2.3 RUP-C2.4 RUP-C2.5 RUP-C2.6 RUP-C2.7 || fail=1
check_keys KBR.C2SIGNUP.2987 RUP-SIGNUP.1 RUP-SIGNUP.2 RUP-SIGNUP.3 RUP-SIGNUP.4 || fail=1

# The scenario behaviour is executed by the Rust integration test binary.
if [ "$fail" -eq 0 ]; then
  cargo test -p conveyor-actions --test integration keybind_gap_c2_signup
  rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "FAIL: cargo test -p conveyor-actions --test integration keybind_gap_c2_signup exited $rc" >&2
    fail=1
  fi
fi

# Every KBR scenario id declared above must have an attester-readable emitted verdict line.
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

if emits KBR.C2SIGNUP.2796; then echo "ok: KBR.C2SIGNUP.2796"; fi
if emits KBR.C2SIGNUP.2987; then echo "ok: KBR.C2SIGNUP.2987"; fi
exit 0
