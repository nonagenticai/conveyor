#!/usr/bin/env bash
# owner_decisions_2026_12_29.sh — issue #4515: the owner's decisions of 2026-12-29 recorded in-tree.
#
#   bash scripts/ci/tests/owner_decisions_2026_12_29.sh ODR29.1
#   ... ODR29.1 .. ODR29.4, or all
#
# ODR29.1  the record carries its front-matter and the four 2026-12-29 session decisions with the governed application ids
# ODR29.2  the record carries the tranches-0-2 full-delivery rulings D1-D12
# ODR29.3  the record carries the v3 rulings D13-D16 and the recorded D14 conflict (not executed)
# ODR29.4  the harness is offline, wired into ci_wiring.sh, and the 2026-12-27 owner-decision record stays green (ODREC.1)
#
# @verify=ODR29.1
# @verify=ODR29.2
# @verify=ODR29.3
# @verify=ODR29.4
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ODR29.1|ODR29.2|ODR29.3|ODR29.4) ;;
  *) echo "usage: bash scripts/ci/tests/owner_decisions_2026_12_29.sh [ODR29.1..4|all]" >&2; exit 2 ;;
esac

exec python3 -I scripts/ci/tests/test_owner_decisions_2026_12_29.py "$only"
