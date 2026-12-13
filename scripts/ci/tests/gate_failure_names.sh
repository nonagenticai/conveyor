#!/usr/bin/env bash
# Fixture for the gate's failure reporting (conveyor#2501): a deliberately failing check is
# named in the output with the tail of its output, the refusal line carries that name, and the
# passing path leaves the run green. Offline — no git, cargo, network or database.
#
# @verify=gate-fail-named
# @verify=gate-fail-tail
# @verify=gate-no-silent-site
# @verify=gate-refusal-names
# @verify=gate-refusal-exit
# @verify=gate-fixture-named
# @verify=gate-fixture-green
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

script=scripts/ci/gate-affected.sh
out="$(bash "$script" --check-report-selftest 2>&1)" || {
  printf '%s\n' "$out"
  echo "FAIL: the reporting self-test exited non-zero"
  exit 1
}

fail=0
assert() {
  if printf '%s\n' "$out" | grep -qF -- "$1"; then
    :
  else
    echo "FAIL: missing '$1'"
    fail=1
  fi
}

assert "FAILED check: fixture fails — last 20 lines of its output:"
assert "deliberate-failure-marker"
assert "gate-affected: REFUSED — failing: fixture fails"
assert "gate-affected check-report self-test: named-failure=1 passing-green=1"

# No check may discard its output: the silent shape this unit removes.
if grep -nE '\|\|[[:space:]]*failed=1' "$script"; then
  echo "FAIL: a check still sets failed=1 while discarding its output"
  fail=1
fi
if grep -nE 'tests/(install-tool|apt-install)\.sh[[:space:]]*>/dev/null' "$script"; then
  echo "FAIL: a queue test still discards its output"
  fail=1
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "gate_failure_names: OK — a failing check is named and a passing check stays green"
