#!/usr/bin/env bash
# web_portfolio_metering.sh — the portfolio workspace's metering panel (conveyor#2735).
#
# PORT1.1 — /portfolio carries the studio portfolio page's metering panel, scoped to the
#   selected programme. The panel reads inference_usage.report group_by=programme over the
#   30-day window and renders the measured spend; a bucket with no priced call is `—*` with
#   its count, never a zero dollar, and an absent action names its manifest gate.
#   (The scenario tag lives on apps/web/e2e/portfolio-read.spec.ts so the id stays bound to
#   one changed test file.)
#
# Inventory mode (default) proves the wiring is present in apps/web/src/screens/v2.rs and
# that the exercising Playwright scenario is present in apps/web/e2e/portfolio-read.spec.ts.
# The browser proof is that spec in the web workflow; scenario attestation runs this script
# at the head. No Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_portfolio_metering.sh PORT1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|PORT1.1) ;;
  *)
    echo "usage: web_portfolio_metering.sh [PORT1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/v2.rs
SPEC=apps/web/e2e/portfolio-read.spec.ts
fail=0

bad() {
  echo "FAIL: PORT1.1 $1"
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

# ── the panel reads the programme-grouped inference report ──────────────────────────────────
need "$SCREEN" '"inference_usage.report"' 'the panel read is inference_usage.report'
need "$SCREEN" '"group_by": "programme"' 'the metering read groups by programme'
need "$SCREEN" 'struct ProgrammeSpend' 'the programme spend row type'
need "$SCREEN" 'programme_spend: Option<Vec<ProgrammeSpend>>' 'an absent read is None, not an empty zero'
need "$SCREEN" 'fn PortfolioMetering(' 'the metering panel component'

# ── the panel is rendered on the portfolio overview and scoped to the selected programme ────
need "$SCREEN" 'data-testid="portfolio-metering-panel"' 'the panel test id'
need "$SCREEN" '"Metering"' 'the panel heading'
need "$SCREEN" 'rows.retain(|row| row.bucket == id);' 'the panel scopes rows to the selected programme'
need "$SCREEN" 'data-programme-id=row.bucket.clone()' 'each rendered row carries its programme bucket'
need "$SCREEN" 'data-testid="portfolio-metering"' 'the metering table'
need "$SCREEN" '"Spend (30d)"' 'the measured spend column'
need "$SCREEN" 'spend_label_values' 'the shared spend label handles priced and unpriced calls'

# ── an absent read names its gate, never zero ──────────────────────────────────────────────
need "$SCREEN" 'data-testid="portfolio-metering-gate"' 'the absent-read gate is addressable'
need "$SCREEN" 'inference_usage.report is not in this role' 'the gate names the missing action'
need "$SCREEN" 'no zero is invented' 'the absent read never renders zero'
need "$SCREEN" 'data-testid="portfolio-metering-empty"' 'an empty report names the empty state'
need "$SCREEN" 'unpriced' 'unpriced calls are named'

# ── the exercising browser scenario is present and tagged ──────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  if ! grep -Fq -- "@verify=${WANT:-PORT1.1}" "$SPEC"; then
    bad "$SPEC lacks the scenario tag for ${WANT:-PORT1.1}"
  fi
  need "$SPEC" 'the portfolio metering panel renders programme spend and names an absent read' \
    'the scenario title'
  need "$SPEC" 'page.goto(`/portfolio/${programme.id}`)' 'the scenario opens the selected programme portfolio'
  need "$SPEC" 'portfolio-metering-panel' 'the scenario asserts the metering panel'
  need "$SPEC" 'portfolio-metering-gate' 'the scenario asserts the absent-read gate'
  need "$SPEC" 'withoutAction(page, "inference_usage.report")' \
    'the scenario removes the read from the manifest'
  need "$SPEC" '$12.340000' 'the scenario asserts the measured spend from the report rows'
  need "$SPEC" 'not.toContainText("$0")' 'the scenario asserts zero is never rendered'
fi

# ── the screen renders no static fixture ────────────────────────────────────────────────────
if [ -f scripts/ci/tests/web_no_fixture.sh ] && ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_portfolio_metering: FAILED" >&2
  exit 1
fi

echo "ok: PORT1.1 the portfolio metering panel renders the programme spend and names an absent read"
echo "web_portfolio_metering: passed"
