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
# #3332/#3461: a missing capture is named instead of aborting the gate silently, and a
# failing check-5 parallel spec is named and recorded like any other check.
assert "FAILED check: fixture deletes its capture"
assert "capture log"
assert "is missing; the check exited 9"
assert "FAILED check: check 5: fixture5 fails"
assert "five-marker"

# No check may discard its output: the silent shape this unit removes.
if grep -nE '\|\|[[:space:]]*failed=1' "$script"; then
  echo "FAIL: a check still sets failed=1 while discarding its output"
  fail=1
fi
if grep -nE 'tests/(install-tool|apt-install)\.sh[[:space:]]*>/dev/null' "$script"; then
  echo "FAIL: a queue test still discards its output"
  fail=1
fi
# Every failing state must be recorded with a name: a `failed=1` without record_failure /
# report_failed_check on the same or next line is the silent-refusal shape.
if awk '
  /^[[:space:]]*#/ { next }
  /(^|[^A-Za-z0-9_])failed=1([^0-9]|$)/ && !/fixture-state/ {
    if ($0 ~ /record_failure/ || $0 ~ /report_failed_check/) next
    getline nxt
    if (nxt ~ /record_failure/ || nxt ~ /report_failed_check/) next
    print NR ": failed=1 without a named/recorded failure: " $0
    bad = 1
  }
  END { exit bad }
' "$script"; then
  :
else
  echo "FAIL: a check sets failed=1 without recording a named failure"
  fail=1
fi

# #3332/#3461: a nested invocation inside a gate check (Rust tests run --self-test in check 2b)
# must never delete the enclosing gate's capture directory.
caller_dir="$PWD/.gate-tmp"
caller_log="$caller_dir/caller-keep.log"
mkdir -p "$caller_dir"
printf 'keep\n' > "$caller_log"
if ! bash "$script" --self-test >/dev/null 2>&1; then
  echo "FAIL: --self-test exited non-zero during nested-isolation fixture"
  fail=1
fi
if ! bash "$script" --check-report-selftest >/dev/null 2>&1; then
  echo "FAIL: --check-report-selftest exited non-zero during nested-isolation fixture"
  fail=1
fi
if [ -f "$caller_log" ]; then
  :
else
  echo "FAIL: a nested gate-affected invocation deleted the caller's .gate-tmp capture"
  fail=1
fi
rm -f "$caller_log"
rmdir "$caller_dir" 2>/dev/null || true

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "gate_failure_names: OK — a failing check is named and a passing check stays green"
