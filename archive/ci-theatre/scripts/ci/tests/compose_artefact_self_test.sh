#!/usr/bin/env bash
# compose_artefact_self_test.sh — the compose-artefact-bodies self-test and its Python unit
# test pass offline (conveyor#3014). No network, no git history, no clock.
#
#   @verify=CAS.1  the self-test exits 0 with the non-empty Purpose fixture, no EMPTY_POINTER
#   @verify=CAS.2  the Python unit test for the composer passes every case
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# CAS.1 — the self-test composes the fixture through compose() and must not refuse it.
if out=$(python3 scripts/compose-artefact-bodies.py --self-test 2>&1); then
  case "$out" in
    *EMPTY_POINTER*)
      bad "CAS.1 self-test exited 0 but printed EMPTY_POINTER"
      printf '%s\n' "$out"
      ;;
    *"PASS self-test"*)
      ok "CAS.1"
      ;;
    *)
      bad "CAS.1 self-test exited 0 but printed no PASS self-test line"
      printf '%s\n' "$out"
      ;;
  esac
else
  bad "CAS.1 self-test exited non-zero"
  printf '%s\n' "$out"
fi

# CAS.2 — the Python unit test cases, including self_test_passes and the refusal fixtures.
if out=$(python3 scripts/ci/test_compose_artefact_bodies.py 2>&1); then
  ok "CAS.2"
else
  bad "CAS.2 python unit test exited non-zero"
  printf '%s\n' "$out"
fi

exit "$fail"
