#!/usr/bin/env bash
# standing_projects.sh — the standing-project declaration and the tranche-exit package rule (#4597).
#
#   bash scripts/ci/tests/standing_projects.sh [STAND.1|...|STAND.7|all]
#
# @verify=STAND.1 only PLATFORM is declared and a malformed declaration refuses every exit
# @verify=STAND.2 a manifest, a live meta field or an environment variable declares nothing
# @verify=STAND.3 every delivered package is accepted with verified evidence; none is a refusal
# @verify=STAND.4 the receipt, open-P0, register, benefit and identity conditions still bind
# @verify=STAND.5 a project that is not declared keeps the ordinary verdict and gets no relief
# @verify=STAND.6 the report says "standing, not closed" and never claims closed or done
# @verify=STAND.7 the ruling, the seven PLATFORM packages and the owner's choice are recorded
#
# Offline: committed files and a temporary directory; no network, no live record, no compile.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
exec python3 -I scripts/ci/tests/test_standing_projects.py "${1:-all}"
