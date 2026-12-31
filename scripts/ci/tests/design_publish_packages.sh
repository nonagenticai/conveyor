#!/usr/bin/env bash
# The declared outputs of the two DESIGN-PUBLISH work packages of tranche 0.
#
# @verify=DESIGN-PUBLISH-01a2c136-9811-1 — architecture-design (01a2c136-9811-79c7-8bbe-e33cac272b92)
# @verify=DESIGN-PUBLISH-01a2c136-aa5e-1 — project-brief (01a2c136-aa5e-768e-b93e-76c57a58aefb)
#
# Usage: bash scripts/ci/tests/design_publish_packages.sh [<scenario-id>|--rules]
#   <scenario-id>  the rule on its fixtures, then on the pinned design-pack snapshot
#   (none)         both scenarios
#   --rules        only the fixtures of these rules and of DESIGN-PUBLISH.2, .3 and the extra checks; offline
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

tests=scripts/ci/tests/test_design_publish_packages.py
fail=0

prove_architecture_design() {
  if python3 -I "$tests" PackageOutputRuleTests ArchitectureDesignTests; then
    echo "ok: DESIGN-PUBLISH-01a2c136-9811-1"
  else
    echo "FAIL: DESIGN-PUBLISH-01a2c136-9811-1"
    fail=1
  fi
}

prove_project_brief() {
  if python3 -I "$tests" PackageOutputRuleTests ProjectBriefTests; then
    echo "ok: DESIGN-PUBLISH-01a2c136-aa5e-1"
  else
    echo "FAIL: DESIGN-PUBLISH-01a2c136-aa5e-1"
    fail=1
  fi
}

case "${1:-}" in
  "") prove_architecture_design; prove_project_brief ;;
  DESIGN-PUBLISH-01a2c136-9811-1) prove_architecture_design ;;
  DESIGN-PUBLISH-01a2c136-aa5e-1) prove_project_brief ;;
  --rules)
    python3 -I "$tests" PackageOutputRuleTests || fail=1
    python3 -I scripts/ci/tests/test_audit_design_publish.py ProvenanceRuleTests StatusRuleTests || fail=1
    ;;
  *) echo "design_publish_packages: unknown scenario: $1" >&2; exit 2 ;;
esac
exit "$fail"
