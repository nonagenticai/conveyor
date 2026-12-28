#!/usr/bin/env bash
# Acceptance harness for the foreign-claim refusal (conveyor#3372).
#
# Runs the fixture suite in `.claude/hooks/tests/test-foreign-claim.py` (which builds real git
# histories for the incident and the false-positive shapes) and checks the registration/
# documentation contract with `scripts/check-skills.py --check`. It prints one attester-readable
# `ok: <id>` / `FAIL: <id>` verdict line per scenario so `scripts/ci/scenario_attest.py` can prove
# each DoD row.
#
# Usage: foreign_claim_refusal.sh [foreignclaim.1 ... foreignclaim.7]
#        no argument runs and reports all seven scenarios.
#
# No `@verify=` declarations live here: the tags stay on `.claude/hooks/tests/test-foreign-claim.py`,
# the suite that owns the assertions (one tagged test per id, #3318/#3348).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if python3 -I .claude/hooks/tests/test-foreign-claim.py >"$tmp/fixtures.out" 2>&1; then
  fixtures_rc=0
else
  fixtures_rc=$?
fi

if python3 -I scripts/check-skills.py --check >"$tmp/skills.out" 2>&1; then
  skills_rc=0
else
  skills_rc=$?
fi

fail=0
want=("$@")
if [ "${#want[@]}" -eq 0 ]; then
  want=(foreignclaim.1 foreignclaim.2 foreignclaim.3 foreignclaim.4 foreignclaim.5 foreignclaim.6 foreignclaim.7)
fi

fixture_passed() {
  local id="$1"
  [ "$fixtures_rc" -eq 0 ] || return 1
  grep -qE "^PASS[[:space:]]+${id//./\\.}([[:space:]]|$)" "$tmp/fixtures.out" || return 1
}

describe_failure() {
  local id="$1"
  if [ "$fixtures_rc" -ne 0 ]; then
    printf 'fixtures exited %s: %s' "$fixtures_rc" "$(tail -3 "$tmp/fixtures.out" | tr '\n' ' ')"
  elif ! grep -qE "^PASS[[:space:]]+${id//./\\.}([[:space:]]|$)" "$tmp/fixtures.out"; then
    echo "the fixture suite printed no PASS line for $id"
  else
    printf 'check-skills exited %s: %s' "$skills_rc" "$(tail -3 "$tmp/skills.out" | tr '\n' ' ')"
  fi
}

for id in "${want[@]}"; do
  case "$id" in
    foreignclaim.1)
      if fixture_passed foreignclaim.1; then
        echo "ok: foreignclaim.1 a PR whose own commits carry a claim for another issue is refused, naming both issues and the catalog"
      else
        echo "FAIL: foreignclaim.1 $(describe_failure foreignclaim.1)"
        fail=1
      fi
      ;;
    foreignclaim.2)
      if fixture_passed foreignclaim.2; then
        echo "ok: foreignclaim.2 a single-unit lane carrying only its own claim is allowed"
      else
        echo "FAIL: foreignclaim.2 $(describe_failure foreignclaim.2)"
        fail=1
      fi
      ;;
    foreignclaim.3)
      if fixture_passed foreignclaim.3; then
        echo "ok: foreignclaim.3 a lane that merged origin/main is allowed on its own commits"
      else
        echo "FAIL: foreignclaim.3 $(describe_failure foreignclaim.3)"
        fail=1
      fi
      ;;
    foreignclaim.4)
      if fixture_passed foreignclaim.4; then
        echo "ok: foreignclaim.4 a lane behind origin/main is judged on its own commits and allowed"
      else
        echo "FAIL: foreignclaim.4 $(describe_failure foreignclaim.4)"
        fail=1
      fi
      ;;
    foreignclaim.5)
      if fixture_passed foreignclaim.5; then
        echo "ok: foreignclaim.5 a multi-issue consolidation lane carrying a claim for each closed issue is allowed"
      else
        echo "FAIL: foreignclaim.5 $(describe_failure foreignclaim.5)"
        fail=1
      fi
      ;;
    foreignclaim.6)
      if fixture_passed foreignclaim.6 && [ "$skills_rc" -eq 0 ]; then
        echo "ok: foreignclaim.6 the guard is registered in settings.json and named in CLAUDE.md, and check-skills --check exits 0"
      else
        echo "FAIL: foreignclaim.6 $(describe_failure foreignclaim.6)"
        fail=1
      fi
      ;;
    foreignclaim.7)
      if fixture_passed foreignclaim.7; then
        echo "ok: foreignclaim.7 the refusal is catalogued in conveyor-refusals with the guard's denial text"
      else
        echo "FAIL: foreignclaim.7 $(describe_failure foreignclaim.7)"
        fail=1
      fi
      ;;
    *)
      echo "FAIL: $id is not a foreign-claim scenario id"
      fail=1
      ;;
  esac
done

exit "$fail"
