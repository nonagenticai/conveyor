#!/usr/bin/env bash
# web_validation_coverage.sh — the validation page carries the studio's coverage tabs and gap
# list (conveyor#2729, scenario VAL1.1).
#
# VAL1.1 — /validation reaches the studio's coverage model: the Programme, Screens and Actions
#   tabs render the served coverage record's screens and actions coverage, the project coverage
#   gaps and blocked_by, and an absent coverage record names itself.
#
# Inventory mode proves the implementation reads `/design/data/coverage.json`, carries the three
# URL-state tabs, renders the programme gap list (gap, blocked_by, measured t/a/m), the screens
# and actions coverage, and names an absent record. It also proves the scenario is bound to its
# exercising Playwright spec (apps/web/e2e/validation.spec.ts). The browser proof is that spec
# in the web workflow; no Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_validation_coverage.sh VAL1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|VAL1.1) ;;
  *)
    echo "usage: web_validation_coverage.sh [VAL1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/validation.rs
SPEC=apps/web/e2e/validation.spec.ts
fail=0

bad() {
  echo "FAIL: VAL1.1 $1"
  fail=1
}

need() { # file needle what
  local file="$1" needle="$2" what="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($what)"
    return
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$file lacks '$needle' ($what)"
  fi
}

# ── the three tabs and the URL facet ────────────────────────────────────────────────────────
need "$SCREEN" 'use_query_map' 'the screen reads tab= from the URL'
need "$SCREEN" 'use_navigate' 'a tab click is mirrored into the URL'
need "$SCREEN" 'validation_tab' 'the tab facet is normalised'
need "$SCREEN" '"Programme"' 'the Programme tab'
need "$SCREEN" '"Screens"' 'the Screens tab'
need "$SCREEN" '"Actions"' 'the Actions tab'
need "$SCREEN" 'role="tablist"' 'the page tabs are an accessible tablist'
need "$SCREEN" 'data-testid="validation-tabs"' 'the page tablist carries its test id'

# ── the served coverage record and its absent state ─────────────────────────────────────────
need "$SCREEN" '/design/data/coverage.json' 'the screen reads the served coverage record'
need "$SCREEN" 'docs/design/data/coverage.json' 'the screen names the coverage record path'
need "$SCREEN" 'data-testid="validation-coverage-absent"' 'the absent coverage record is addressable'
need "$SCREEN" 'No coverage data is loaded' 'an absent coverage record names itself'

# ── the Programme tab renders the project coverage gaps and blocked_by ──────────────────────
need "$SCREEN" 'data-testid="validation-coverage-programme"' 'the Programme coverage view'
need "$SCREEN" '"Blocked by"' 'the blocked_by column'
need "$SCREEN" '"Gap"' 'the gap column'
need "$SCREEN" '"Measured t/a/m"' 'the measured coverage column'
need "$SCREEN" 'blocked_by' 'the project blocked_by field is read'
need "$SCREEN" 'data-testid="validation-table"' 'the existing tenant project table stays live'

# ── the Screens and Actions tabs render their coverage ──────────────────────────────────────
need "$SCREEN" 'data-testid="validation-coverage-screens"' 'the Screens coverage panel'
need "$SCREEN" '"Evidence"' 'the screen evidence column'
need "$SCREEN" 'data-testid="validation-coverage-actions"' 'the Actions coverage panel'
need "$SCREEN" '"Invoked at"' 'the actions-invoked audit column'
need "$SCREEN" 'actions_invoked' 'the action audit reads the served field'
need "$SCREEN" 'apps/web/src/app.rs' 'the invoked action names its source file and line'

# ── the exercising browser scenario is present ──────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" '@verify='VAL1.1 'the scenario tag binding VAL1.1'
  need "$SPEC" 'the validation coverage tabs render the gap list' 'the scenario title'
  need "$SPEC" '/design/data/coverage.json' 'the scenario serves the coverage record'
  need "$SPEC" '/validation?tab=screens' 'the scenario opens the Screens deep link'
  need "$SPEC" 'validation-coverage-screens' 'the scenario asserts the screens coverage'
  need "$SPEC" 'validation-coverage-actions' 'the scenario asserts the actions coverage'
  need "$SPEC" 'validation-coverage-programme' 'the scenario asserts the gap list'
  need "$SPEC" 'validation-coverage-absent' 'the scenario asserts the absent coverage record names itself'
fi

# ── the screen renders no static fixture ───────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_validation_coverage: FAILED" >&2
  exit 1
fi

echo "ok: VAL1.1 the validation tabs render the screens and actions coverage, the gap list and the absent record"
echo "web_validation_coverage: passed"
