#!/usr/bin/env bash
# OPENPLANNER-V2-DEMO-PACKAGE-ASSE-2: scenarios @verify=OPDP2.1, @verify=OPDP2.2, @verify=OPDP2.3.
# Offline. Usage: bash scripts/ci/tests/openplanner_package_reissue.sh [<scenario-id>...]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec python3 -I scripts/ci/tests/openplanner_package_reissue.py "$@"
