#!/usr/bin/env bash
# The project-acceptance scenarios' executable verifications (conveyor#2497).
#
# Scenario rows (the @verify tags live on the test methods this harness runs):
#   PRJ.P1.1 a manifest-bearing project is probed, not declared empty
#   PRJ.P1.2 a manifest whose gate check does not resolve is refused
#   PRJ.P2.1 a project's manifest runs and writes its receipt
#   PRJ.P2.2 a red manifest is not built
#   PRJ.P3.1 a manifest makes an apparently document-only project executable
#   PRJ.P3.2 a manifestless project gets a manifest or a named document-only output
#   PRJ.P4.1 every unproven project names its remediation
#   PRJ.P4.2 the coverage built count equals the receipts
#
# Every scenario binds to the test method that already carries its @verify tag in
# scripts/ci/tests/test_verify_claims.py (ProjectAcceptance) or test_build_coverage.py
# (ZeroMeasuredProject). Both run on fixtures and the committed ledger; no design-pack data is
# required, so the scenario attestation executes them on a clean checkout.
#
# Usage: bash scripts/ci/tests/project_acceptance.sh [PRJ.Px.y]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

run_case() { # id module test-case
  local id="$1" module="$2" case_name="$3"
  if python3 -I - "$module" "$case_name" <<'PY'
import importlib
import sys
import unittest

sys.path.insert(0, "scripts/ci/tests")
module = importlib.import_module(sys.argv[1])
suite = unittest.TestLoader().loadTestsFromName(sys.argv[2], module)
result = unittest.TextTestRunner(verbosity=0).run(suite)
sys.exit(0 if result.wasSuccessful() else 1)
PY
  then
    ok "$id"
  else
    bad "$id"
  fi
}

case "$only" in
  ""|PRJ.P1.1|PRJ.P1.2|PRJ.P2.1|PRJ.P2.2|PRJ.P3.1|PRJ.P3.2|PRJ.P4.1|PRJ.P4.2) ;;
  *) echo "project_acceptance: unknown scenario: $only" >&2; exit 2 ;;
esac

if runs PRJ.P1.1; then
  run_case PRJ.P1.1 test_verify_claims ProjectAcceptance.test_a_manifest_bearing_project_is_probed_not_declared_empty
fi
if runs PRJ.P1.2; then
  run_case PRJ.P1.2 test_verify_claims ProjectAcceptance.test_an_unresolved_gate_check_is_refused
fi
if runs PRJ.P2.1; then
  run_case PRJ.P2.1 test_verify_claims ProjectAcceptance.test_a_project_manifest_runs_and_writes_its_receipt
fi
if runs PRJ.P2.2; then
  run_case PRJ.P2.2 test_verify_claims ProjectAcceptance.test_a_red_or_absent_receipt_is_unproven_with_its_first_failing_check
fi
if runs PRJ.P3.1; then
  run_case PRJ.P3.1 test_verify_claims ProjectAcceptance.test_the_ledger_uses_the_manifest_not_the_plans_prose
fi
if runs PRJ.P3.2; then
  run_case PRJ.P3.2 test_verify_claims ProjectAcceptance.test_a_manifestless_project_is_honest_with_its_output_and_gate
fi
if runs PRJ.P4.1; then
  run_case PRJ.P4.1 test_verify_claims ProjectAcceptance.test_every_unproven_project_names_its_remediation
fi
if runs PRJ.P4.2; then
  run_case PRJ.P4.2 test_build_coverage ZeroMeasuredProject.test_proven_projects_equal_the_green_receipts
fi

exit "$fail"
