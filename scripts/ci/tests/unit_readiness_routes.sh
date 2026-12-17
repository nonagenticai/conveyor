#!/usr/bin/env bash
# The unit-readiness detail contract (#3013): the committed fixtures carry the parser's
# per-scenario `verify` and `routes` output, and the detail harness reproduces them.
#
# @verify=URD.1 the committed fixtures carry the parser's routes and verify fields and the harness passes
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/ci/tests/issue_contract_detail.py
echo "ok: URD.1"
