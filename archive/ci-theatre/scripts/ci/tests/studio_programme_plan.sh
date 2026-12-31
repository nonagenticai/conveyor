#!/usr/bin/env bash
# studio_programme_plan.sh — acceptance for conveyor#4170 (studio A3 programme plan view).
#
# Usage: bash scripts/ci/tests/studio_programme_plan.sh <ID>
#   IDs: STUDIOPLAN.1 | STUDIOPLAN.2 | STUDIOPLAN.3 | STUDIOPLAN.4 | all
#
# Offline static harness with positive and negative fixtures. Each scenario exits 0 and prints
# one `ok: <ID> ...` line on pass, 1 on failure. No network, no browser, no database.
#
# @verify=STUDIOPLAN.1 a work package is Ready only when it has no unaccepted needs prerequisite; the generator's summary counts and retired tranches follow the plan
# @verify=STUDIOPLAN.2 the generator is deterministic, --check agrees with its own output and refuses a stale file, and build-design-pack.sh runs it
# @verify=STUDIOPLAN.3 the studio loads programme-plan.js before v2.js and renders the A3 plan panel (Ready list, tranches 0-13 + retired 14-17, decisions, board link, honest absent note)
# @verify=STUDIOPLAN.4 the harnesses and STUDIO-SPEC assert the programme-plan fields and the harness is wired into design-pack.sh
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  STUDIOPLAN.1|STUDIOPLAN.2|STUDIOPLAN.3|STUDIOPLAN.4|all) ;;
  *) echo "usage: $0 STUDIOPLAN.1|STUDIOPLAN.2|STUDIOPLAN.3|STUDIOPLAN.4|all" >&2; exit 2 ;;
esac

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT"
exec python3 -I "$ROOT/scripts/ci/tests/studio_programme_plan.py" "$ID"
