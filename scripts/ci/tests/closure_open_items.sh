#!/usr/bin/env bash
# closure_open_items.sh — ART.15: a closure review's open items each carry a carrier.
#
#   bash scripts/ci/tests/closure_open_items.sh
#
# The self-test proves the checker on a temporary good/bad review pair; the check runs
# it against docs/evidence/standards-authoring/closure-review/*.md and the T9 pack-writes
# register. Either command failing is a red here.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# @verify=ART.15
python3 -I scripts/closure-open-items.py --self-test
python3 -I scripts/closure-open-items.py --check
