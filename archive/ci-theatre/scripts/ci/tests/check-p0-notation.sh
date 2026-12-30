#!/usr/bin/env bash
# check-p0-notation.sh — #1633's assertion over P0's committed models, plus the binding for the
# scenarios it carries. The two live scenarios are bound by check-p0-live-evidence.sh: they need
# the operator path, so their evidence is committed and asserted there, not here.
#
# @verify=p0-notation-serving
# @verify=p0-notation-parallel
# @verify=p0-notation-kinds
# @verify=p0-notation-layout
# @verify=p0-principle-derivation
# @verify=p0-principle-realization
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
exec python3 -I scripts/ci/check-p0-notation.py "$@"
