#!/usr/bin/env bash
# web_operations_depth.sh — the operations page carries the studio's six tabs, the on-call and
# postmortem views, and the runbook dry-run preview (conveyor#2732, scenario OPS1.1).
#
# OPS1.1 — /operations reaches the studio's six tabs: Incidents, On-call, Runbooks, Read & write,
#   Postmortems and Andon. `tab=` is the URL facet (`/operations?tab=postmortems`). The postmortem
#   view renders its rows from `incidents.list` or names the manifest gate; the runbook dry-run
#   preview shows its plan without executing any write action.
# (The scenario tag stays on apps/web/e2e/operations.spec.ts; this inventory harness avoids
# repeating the literal tag so the id stays bound to one changed test file.)
#
# Inventory mode (default) proves the wiring is present in `apps/web/src/screens/operations.rs`
# and that the exercising Playwright scenario is present in `apps/web/e2e/operations.spec.ts`.
# The browser proof is that spec under the web workflow's `web-gate`; no Rust compile or browser
# starts here.
#
# Run: bash scripts/ci/tests/web_operations_depth.sh OPS1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|OPS1.1) ;;
  *)
    echo "usage: web_operations_depth.sh [OPS1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/operations.rs
SPEC=apps/web/e2e/operations.spec.ts
fail=0

bad() {
  echo "FAIL: OPS1.1 $1"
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

# ── the studio's six tabs and the URL facet ─────────────────────────────────────────────────
need "$SCREEN" 'use_query_map' 'the screen reads tab= from the URL'
need "$SCREEN" 'use_navigate' 'a tab click is mirrored into the URL'
need "$SCREEN" 'operations_tab' 'the tab facet is normalised'
for label in "Incidents" "On-call" "Runbooks" "Read & write" "Postmortems" "Andon"; do
  need "$SCREEN" "\"$label\"" "the studio operations tab \`$label\`"
done
need "$SCREEN" '"Cluster & host"' 'the existing Cluster & host tab is kept'
need "$SCREEN" '"Flag changes"' 'the existing Flag changes tab is kept'
need "$SCREEN" 'role="tablist"' 'the page tabs are an accessible tablist'
need "$SCREEN" 'data-testid="operations-tabs"' 'the page tablist carries its test id'

# ── the On-call view ────────────────────────────────────────────────────────────────────────
need "$SCREEN" 'data-testid="operations-on-call"' 'the on-call panel'
need "$SCREEN" 'On-call and escalation' 'the on-call heading'
need "$SCREEN" 'Laya triage' 'the triage escalation step'
need "$SCREEN" 'Break-glass' 'the break-glass escalation step'
need "$SCREEN" 'Post-hoc review' 'the post-hoc review step'

# ── the Postmortems view reads incidents.list or names its gate ─────────────────────────────
need "$SCREEN" 'data-testid="operations-postmortems"' 'the postmortems panel'
need "$SCREEN" '"incidents.list"' 'the postmortems view invokes incidents.list'
need "$SCREEN" "incidents.list is not in this role's manifest" 'an absent incidents.list names its manifest gate'
need "$SCREEN" 'data-testid="postmortems-gate"' 'the postmortem gate is addressable'
need "$SCREEN" 'data-testid="postmortem-table"' 'the postmortem rows table'
need "$SCREEN" 'postmortem_asset_id' 'rows are filtered by the linked postmortem asset'
need "$SCREEN" 'No incident carries a postmortem yet' 'the empty postmortem sentence'

# ── the Runbooks view and the dry-run preview ──────────────────────────────────────────────
need "$SCREEN" 'data-testid="runbooks-tab"' 'the runbooks tab panel'
need "$SCREEN" '"runbooks.list"' 'the runbooks tab invokes runbooks.list'
need "$SCREEN" "runbooks.list is not in this role's manifest" 'an absent runbooks.list names its manifest gate'
need "$SCREEN" 'data-testid="runbooks-tab-gate"' 'the runbook gate is addressable'
need "$SCREEN" 'data-testid="runbooks-tab-table"' 'the runbook table'
need "$SCREEN" 'data-testid="runbook-detail"' 'the selected runbook detail'
need "$SCREEN" 'Dry-run the selected runbook' 'the dry-run preview control'
need "$SCREEN" 'data-testid="runbook-dry-run"' 'the dry-run preview panel'
need "$SCREEN" 'Dry-run preview' 'the dry-run preview heading'
need "$SCREEN" 'Dry-run passed' 'the dry-run preview verdict'
need "$SCREEN" 'dry-run + dual control + read-back' 'the runbook gate'
need "$SCREEN" 'read-back checks' 'the preview declares read-back checks'
need "$SCREEN" 'executes nothing' 'the preview states that nothing executes'

# ── the Read & write view ──────────────────────────────────────────────────────────────────
need "$SCREEN" 'data-testid="operations-read-write"' 'the read & write panel'
need "$SCREEN" 'Kubernetes and git verbs' 'the read & write heading'
need "$SCREEN" 'rollout restart' 'the rollout restart verb row'
need "$SCREEN" 'feature-flag flip' 'the feature-flag flip verb row'
need "$SCREEN" 'namespace-scoped service account' 'the service-account rule'
need "$SCREEN" 'action registry declares every verb' 'the registry rule'

# ── the exercising browser scenario is present ──────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" "@verify=${WANT:-OPS1.1}" 'the scenario tag binding OPS1.1'
  need "$SPEC" '/operations?tab=postmortems' 'the scenario opens the postmortems deep link'
  need "$SPEC" 'operations-postmortems' 'the scenario asserts the postmortem view'
  need "$SPEC" 'postmortem-table' 'the scenario asserts the postmortem rows'
  need "$SPEC" 'postmortems-gate' 'the scenario names the postmortem manifest gate'
  need "$SPEC" 'On-call and escalation' 'the scenario asserts the on-call view'
  need "$SPEC" 'runbooks-tab-gate' 'the scenario names the runbooks manifest gate'
  need "$SPEC" 'Dry-run the selected runbook' 'the scenario drives the dry-run preview'
  need "$SPEC" 'runbook-dry-run' 'the scenario asserts the dry-run preview panel'
  need "$SPEC" 'executes nothing' 'the scenario asserts the preview executes nothing'
  need "$SPEC" 'invokes no action' 'the scenario asserts the preview invokes no action'
  need "$SPEC" 'executes no write' 'the scenario asserts the preview executes no write'
  need "$SPEC" "incidents.list is not in this role's manifest" 'the scenario asserts the postmortem gate text'
  need "$SPEC" "runbooks.list is not in this role's manifest" 'the scenario asserts the runbook gate text'
fi

# ── the screen renders no static fixture ────────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_operations_depth: FAILED" >&2
  exit 1
fi

echo "ok: OPS1.1 the operations page carries on-call, postmortem and runbook dry-run views"
echo "web_operations_depth: passed"
