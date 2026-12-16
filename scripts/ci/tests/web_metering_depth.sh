#!/usr/bin/env bash
# web_metering_depth.sh — the metering page's attribution and metrics & maturity depth
# (conveyor#2734, scenario MET1.1).
#
# The screen carries the studio's three tabs (Roll-ups, Attribution, Metrics & maturity), the
# attribution rules, the maturity view reading `metrics.maturity` (or naming its manifest gate)
# and the billing reconciliation over `billing.summary`. This harness is offline and
# non-compiling: it proves the wiring is present in `apps/web/src/screens/metering.rs` and that
# the exercising Playwright scenario is present in `apps/web/e2e/metering.spec.ts`. The browser
# proof is that spec in the web workflow; scenario attestation runs this script at the head.
#
# Run: bash scripts/ci/tests/web_metering_depth.sh MET1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|MET1.1) ;;
  *)
    echo "usage: web_metering_depth.sh [MET1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/metering.rs
SPEC=apps/web/e2e/metering.spec.ts
fail=0

bad() {
  echo "FAIL: MET1.1 $1"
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
need "$SCREEN" 'metering_tab' 'the tab facet is normalised'
need "$SCREEN" '"Roll-ups"' 'the Roll-ups tab'
need "$SCREEN" '"Attribution"' 'the Attribution tab'
need "$SCREEN" '"Metrics & maturity"' 'the Metrics & maturity tab'
need "$SCREEN" 'role="tablist"' 'the page tabs are an accessible tablist'
need "$SCREEN" 'data-testid="metering-tabs"' 'the page tablist carries its test id'

# ── the attribution rules render ────────────────────────────────────────────────────────────
need "$SCREEN" 'data-testid="metering-attribution"' 'the attribution panel'
need "$SCREEN" 'Attribution rules' 'the rules heading'
need "$SCREEN" 'Call → run → card → project → programme → tenant' 'the attribution chain rule'
need "$SCREEN" 'Job attribution' 'the job attribution rule'
need "$SCREEN" 'Department attribution' 'the department attribution rule'
need "$SCREEN" 'Unattributed call' 'the unattributed-call rule'
need "$SCREEN" "caller_kind='other'" 'the unattributed caller bucket'
need "$SCREEN" 'metering-unattributed' 'the live unattributed share from the metering rows'

# ── the maturity view reads metrics.maturity or names its gate ──────────────────────────────
need "$SCREEN" '"metrics.maturity"' 'the maturity view invokes metrics.maturity'
need "$SCREEN" 'metrics.maturity is not in this role' 'an absent metrics.maturity names its manifest gate'
need "$SCREEN" 'data-testid="metering-maturity-gate"' 'the maturity gate is addressable'
need "$SCREEN" 'data-testid="metering-maturity-panel"' 'the maturity panel'
need "$SCREEN" 'data-testid="metering-maturity-level"' 'the rendered maturity level'
need "$SCREEN" 'Metrics and maturity' 'the metrics and maturity panel heading'

# ── billing reconciliation over billing.summary ─────────────────────────────────────────────
need "$SCREEN" '"billing.summary"' 'the reconciliation invokes billing.summary'
need "$SCREEN" 'billing.summary is not in this role' 'an absent billing.summary names its manifest gate'
need "$SCREEN" 'data-testid="metering-billing-gate"' 'the billing gate is addressable'
need "$SCREEN" 'data-testid="metering-reconciliation-panel"' 'the reconciliation panel'
need "$SCREEN" 'data-testid="metering-reconciliation"' 'the reconciliation table'
need "$SCREEN" 'Billing summary total' 'the billing summary figure'
need "$SCREEN" 'Delta (billing − metering)' 'the reconciliation delta'
need "$SCREEN" 'a divergence opens an incident' 'the divergence policy'

# ── the exercising browser scenario is present ──────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" 'verify=MET1.1' 'the scenario tag binding MET1.1'
  need "$SPEC" '/metering?tab=attribution' 'the scenario opens the attribution deep link'
  need "$SPEC" 'Attribution rules' 'the scenario asserts the attribution rules render'
  need "$SPEC" 'Metrics & maturity' 'the scenario opens the maturity tab'
  need "$SPEC" 'metrics.maturity' 'the scenario proves the maturity read or its gate'
  need "$SPEC" 'billing.summary' 'the scenario proves the billing summary is read'
  need "$SPEC" 'metering-reconciliation' 'the scenario asserts the reconciliation renders'
fi

# ── the screen renders no static fixture ────────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_metering_depth: FAILED" >&2
  exit 1
fi

echo "ok: MET1.1 the metering tabs render attribution rules, metrics.maturity (or its gate) and billing reconciliation"
echo "web_metering_depth: passed"
