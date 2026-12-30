#!/usr/bin/env bash
# Acceptance proof of project OPENPLANNER-V2-DEMO-PACKAGE-ASSE. Offline: committed files only.
#   @verify=ODP.1  every packaged file matches the delivery manifest by id, size and hash
#   @verify=ODP.2  the exports are the output of the run that succeeded on this project
#   @verify=ODP.3  the package's known open items stay recorded as open
# Usage: bash scripts/ci/tests/openplanner_demo_package_proof.sh [ODP.1|ODP.2|ODP.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
T=DemoPackageRecordTests
case "${1:-all}" in
  ODP.1) args=("$T.test_odp_1_files_match_the_delivery_manifest") ;;
  ODP.2) args=("$T.test_odp_2_exports_are_the_succeeded_runs_output") ;;
  ODP.3) args=("$T.test_odp_3_open_items_stay_open") ;;
  all) args=() ;;
  *) echo "openplanner_demo_package_proof: unknown scenario: $1" >&2; exit 2 ;;
esac
python3 -I scripts/ci/tests/test_openplanner_demo_package.py ${args[@]+"${args[@]}"}
echo "openplanner_demo_package_proof: ${1:-all} ok"
