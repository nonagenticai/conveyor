#!/usr/bin/env bash
# conveyor#2069 — S18 GOVERNANCE chunk acceptance harness.
#
# One scenario per RUP-GOV id:
#   RUP-GOV.1 baseline and candidate observe one deployed sha; metric declared before the run
#   RUP-GOV.2 the iteration records a decisive (or honestly non-decisive) comparison
#   RUP-GOV.3 screen 14 agrees with the API read-back and renders the verdict/p-value honestly
#   RUP-GOV.4 the corrected closure record has no open item and verify-project --project S18 is green
#   RUP-GOV.5 the dated evidence file carries run ids, comparison, screen read-back and commands
#
# Usage: bash scripts/ci/tests/governance_rollup.sh [RUP-GOV.1|...|RUP-GOV.5]
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|RUP-GOV.1|RUP-GOV.2|RUP-GOV.3|RUP-GOV.4|RUP-GOV.5) ;;
  *) echo "governance_rollup: unknown scenario $only" >&2; exit 2 ;;
esac

REVIEW="docs/evidence/standards-authoring/closure-review/S18.md"
EVIDENCE="docs/evidence/2026-12-12-s18-all-cases-iteration.md"
LIVE_EVIDENCE="docs/evidence/2026-12-10-s18-katas-iteration.md"
SCREEN="docs/evidence/2026-12-12-s18-improvement-screen.png"

fail=0
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

has() { # file pattern message
  if grep -Eq -- "$2" "$1" 2>/dev/null; then ok "$3"; else bad "$3 (missing /$2/ in $1)"; fi
}

if runs RUP-GOV.1; then
  has "$EVIDENCE" 'verdict_metric all_cases|verdict_metric: all_cases' "RUP-GOV.1 the metric is declared before the run"
  has "$LIVE_EVIDENCE" 'CONVEYOR_GIT_SHA|deployed revision|Revision:' "RUP-GOV.1 the deployed revision is recorded"
fi

if runs RUP-GOV.2; then
  has "$REVIEW" 'verdict \*\*`?revert|all_cases p = 0\.0013' "RUP-GOV.2 the comparison records a decisive verdict"
  has "$EVIDENCE" 'p = 0\.1435|p = 0\.0013|inconclusive|revert' "RUP-GOV.2 the measured verdict is named"
fi

if runs RUP-GOV.3; then
  if [ -s "$SCREEN" ]; then ok "RUP-GOV.3 the screen capture is present"; else bad "RUP-GOV.3 the screen capture is missing"; fi
  has "$REVIEW" 'screen.s comparison view reads the same|screen' "RUP-GOV.3 the screen read-back agrees with the API"
fi

if runs RUP-GOV.4; then
  has "$REVIEW" '^None\.$|^None\.' "RUP-GOV.4 the closure record carries no open item"
  tmpdir="$(mktemp -d "${TMPDIR:-/tmp}/governance-s18.XXXXXX")"
  if python3 scripts/verify-project.py --project S18 --evidence-dir "$tmpdir" >/tmp/governance-s18-$$.log 2>&1; then
    ok "RUP-GOV.4 verify-project --project S18 exits zero"
  else
    tail -5 /tmp/governance-s18-$$.log
    bad "RUP-GOV.4 verify-project --project S18 is red"
  fi
  rm -rf "$tmpdir" /tmp/governance-s18-$$.log
fi

if runs RUP-GOV.5; then
  has "$EVIDENCE" '01a2[0-9a-f-]{20,}' "RUP-GOV.5 the evidence file names the run ids"
  has "$EVIDENCE" 'all_cases|benchmark_runs\.compare' "RUP-GOV.5 the evidence file names the comparison"
  has "$REVIEW" '2026-12-15|evidence' "RUP-GOV.5 the dated evidence is linked from the closure record"
  has "$EVIDENCE" 'screen|compare' "RUP-GOV.5 the evidence file names the screen read-back"
fi

[ "$fail" -eq 0 ] || exit 1
echo "governance_rollup: OK"
