#!/usr/bin/env bash
# studio_progress_truth.sh — acceptance for conveyor#3735 (U3.4 studio completion / progress truth).
#
# Usage: bash scripts/ci/tests/studio_progress_truth.sh <ID>
#   IDs: STUDIO.COMPLETE.1 | STUDIO.COMPLETE.2 | STUDIO.PROVENANCE.1 |
#        STUDIO.TIMELINE.1 | STUDIO.CLOSURE.1 | STUDIO.TRUTH.1 | STUDIO.TRUTH.2 | all
#
# Offline static harness with positive and negative fixtures. Each scenario exits 0 and prints
# one `ok: <ID> ...` line on pass, 1 on failure. No network, no browser, no database.
#
# @verify=STUDIO.COMPLETE.1 completion counts verified scenario runs, accepted work packages with verified DoD and green receipts at the snapshot sha; an evidence-free project reads not-done
# @verify=STUDIO.COMPLETE.2 the computed baseline agrees with the 2026-12-25 audit classes: 0 of 54 work packages proven on the live payload, 5 of 83 done on the installed accepted-baseline snapshot (T1, T2, T3, T10, T15) and 1 of 83 on the faithful receipt fixture (T15 only)
# @verify=STUDIO.PROVENANCE.1 the outputs-with-a-source-commit line reads provenance.commit (positive and negative fixtures)
# @verify=STUDIO.TIMELINE.1 the timeline carries each tranche's declared state (closed/authorised/planned), never all in-progress
# @verify=STUDIO.CLOSURE.1 closure debt follows the latest published review per project; superseded reviews do not contribute open items
# @verify=STUDIO.TRUTH.1 the studio programme truth summary equals the audit ledger: 1 of 83 fully done, 0 of 54 work packages proven, 71 of 83 projects without a work package, with every class count
# @verify=STUDIO.TRUTH.2 the per-project what-is-still-todo view names "no work package" as the incomplete reason and shows evidence counts for accepted, DoD-verified, scenario-verified and proven work packages
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  STUDIO.COMPLETE.1|STUDIO.COMPLETE.2|STUDIO.PROVENANCE.1|STUDIO.TIMELINE.1|STUDIO.CLOSURE.1|STUDIO.TRUTH.1|STUDIO.TRUTH.2|all) ;;
  *) echo "usage: $0 STUDIO.COMPLETE.1|STUDIO.COMPLETE.2|STUDIO.PROVENANCE.1|STUDIO.TIMELINE.1|STUDIO.CLOSURE.1|STUDIO.TRUTH.1|STUDIO.TRUTH.2|all" >&2; exit 2 ;;
esac

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT"
exec python3 -I "$ROOT/scripts/ci/tests/studio_progress_truth.py" "$ID"
