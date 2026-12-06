#!/usr/bin/env bash
# check-p0-live-evidence.sh — #1633's two live scenarios bind here: their evidence is committed
# under docs/evidence/asset-authoring/p0/ and asserted by this check, because the scenarios need
# the operator path and cannot run in CI.
#
# @verify=p0-principle-apply
# @verify=p0-legacy-retire
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec python3 -I scripts/ci/check-p0-live-evidence.py "$@"
