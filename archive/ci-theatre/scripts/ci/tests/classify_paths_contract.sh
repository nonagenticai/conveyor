#!/usr/bin/env bash
# classify_paths_contract.sh — local acceptance for #2832: the classifier's path decoding,
# fail-safe and determinism contract, exercised before a PR pays a full CI run.
# The scenario tags live in test_classify_paths.py so each @verify id binds exactly one file.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

fail=0
run_case() {
  local id="$1" cls="$2" desc="$3" out
  if out="$(python3 -I scripts/ci/tests/test_classify_paths.py "$cls" 2>&1)"; then
    echo "ok: $id $desc"
  else
    printf '%s\n' "$out" >&2
    echo "FAIL: $id $desc"
    fail=1
  fi
}

if out="$(python3 -I scripts/ci/classify_paths.py --self-test 2>&1)"; then
  echo "ok: ci-policy.gate.1 classify_paths --self-test fail-safe and parsing matrix"
else
  printf '%s\n' "$out" >&2
  echo "FAIL: ci-policy.gate.1 classify_paths --self-test fail-safe and parsing matrix"
  fail=1
fi

run_case CLASSPATHS.1 PathFormatTests "quoted, spaced, deleted and renamed paths classify correctly"
run_case CLASSPATHS.2 FailSafeTests "unreadable, empty or malformed input fails safe to true"
run_case CLASSPATHS.3 DeterminismTests "deterministic verdicts, kind isolation and mutation controls"
run_case ci-flow.service-image-gate.1 ServiceImageGateTests "input paths select the gate and unrelated paths do not"
run_case CI-LATENCY.3 SurfacesGateTests "data-only changes skip surfaces while design checks remain selected"
run_case ci-flow.service-image-gate.2 ServiceImageFailSafeTests "empty or unreadable diff fails closed and the mutation control fails an inverted predicate"

exit "$fail"
