#!/usr/bin/env bash
# web_organisation_depth.sh — the organisation page carries the studio's five tabs and their
# depth (conveyor#2730, scenario ORG1.1).
#
# The screen at apps/web/src/screens/organisation.rs reaches the studio's tabs: Authority
# matrix, Approval policies, Decision ladder, Refinements & laya config and Job performance.
# `tab=` is the URL facet; the authority matrix renders the tenant's job_authorities.get rows
# (with the position authority rows from authority.list), the decision ledger renders
# ladder.list, job performance renders metrics.usage at level=job, and every absent read names
# its manifest gate. This harness is offline and non-compiling: it proves the wiring in the
# screen and the exercising Playwright scenario in apps/web/e2e/organisation.spec.ts. The
# browser proof is that spec in the web workflow; scenario attestation runs this script at the
# head.
#
# (The scenario tag lives on apps/web/e2e/organisation.spec.ts; this inventory harness avoids
# repeating the literal tag so the id stays bound to one changed test file.)
#
# Run: bash scripts/ci/tests/web_organisation_depth.sh ORG1.1
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|ORG1.1) ;;
  *)
    echo "usage: web_organisation_depth.sh [ORG1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/organisation.rs
SPEC=apps/web/e2e/organisation.spec.ts
fail=0

bad() {
  echo "FAIL: ORG1.1 $1"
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

# ── the five studio tabs and the URL facet ────────────────────────────────────────────────
need "$SCREEN" 'use_query_map' 'the screen reads tab= from the URL'
need "$SCREEN" 'use_navigate' 'a tab click is mirrored into the URL'
need "$SCREEN" 'organisation_tab' 'the tab facet is normalised'
need "$SCREEN" '"Authority matrix"' 'the Authority matrix tab'
need "$SCREEN" '"Approval policies"' 'the Approval policies tab'
need "$SCREEN" '"Decision ladder"' 'the Decision ladder tab'
need "$SCREEN" '"Refinements & laya config"' 'the Refinements & laya config tab'
need "$SCREEN" '"Job performance"' 'the Job performance tab'
need "$SCREEN" 'role="tablist"' 'the page tabs are an accessible tablist'
need "$SCREEN" 'data-testid="organisation-tabs"' 'the page tablist carries its test id'
need "$SCREEN" 'data-testid=format!("organisation-tab-{key}")' 'each tab carries its key test id'

# ── authority matrix renders from the tenant rows, or names its gate ───────────────────────
need "$SCREEN" '"job_authorities.get"' 'the authority matrix reads job_authorities.get'
need "$SCREEN" 'data-testid="organisation-authority-matrix"' 'the authority matrix table'
need "$SCREEN" 'Delivery job' 'the matrix carries the five meta-role columns'
need "$SCREEN" 'tenant_role_scope' 'the matrix explains its data source'
need "$SCREEN" 'data-testid="organisation-authority-gate"' 'the authority matrix gate is addressable'
need "$SCREEN" "job_authorities.get is not in this role's manifest" 'an absent matrix read names its gate'
need "$SCREEN" '"authority.list"' 'the seat authority rows read authority.list'
need "$SCREEN" 'data-testid="organisation-authority-rows"' 'the seat authority rows table'
need "$SCREEN" 'data-testid="organisation-authority-rows-gate"' 'the seat authority rows gate'
need "$SCREEN" "authority.list is not in this role's manifest" 'an absent authority.list names its gate'

# ── approval policies and refinements/laya config render, or name their gates ────────────
need "$SCREEN" '"approval_policies.list"' 'the approval policies tab reads approval_policies.list'
need "$SCREEN" 'data-testid="organisation-approval-policies"' 'the approval policies table'
need "$SCREEN" 'data-testid="organisation-approval-policies-gate"' 'the approval policies gate'
need "$SCREEN" "approval_policies.list is not in this role's manifest" 'an absent approval read names its gate'
need "$SCREEN" '"decision_policies.list"' 'the refinements tab reads decision_policies.list'
need "$SCREEN" '"refinements.list"' 'the refinements tab reads refinements.list'
need "$SCREEN" '"laya_configs.list"' 'the refinements tab reads laya_configs.list'
need "$SCREEN" 'data-testid="organisation-laya-configs"' 'the laya config table'
need "$SCREEN" 'data-testid="organisation-laya-gate"' 'the laya config gate'
need "$SCREEN" "laya_configs.list is not in this role's manifest" 'an absent laya read names its gate'

# ── the decision ledger renders from ladder.list, or names its gate ───────────────────────
need "$SCREEN" '"ladder.list"' 'the decision ledger reads ladder.list'
need "$SCREEN" 'Decision ledger' 'the decision ledger heading'
need "$SCREEN" 'data-testid="organisation-decision-ledger"' 'the decision ledger table'
need "$SCREEN" 'Probabilities' 'the ledger carries probabilities'
need "$SCREEN" 'Input hash' 'the ledger carries the input hash'
need "$SCREEN" 'Policy / refinement / laya' 'the ledger carries the policy pins'
need "$SCREEN" 'Outcome' 'the ledger carries the outcome'
need "$SCREEN" 'L2 has no path to a state transition' 'the ladder states the generation boundary'
need "$SCREEN" 'data-testid="organisation-ladder-gate"' 'the decision ledger gate'
need "$SCREEN" "ladder.list is not in this role's manifest" 'an absent ladder read names its gate'

# ── job performance renders execution rows and positions, or names its gates ─────────────
need "$SCREEN" '"metrics.usage"' 'job performance reads metrics.usage'
need "$SCREEN" '"level": "job"' 'job performance reads the job metering level'
need "$SCREEN" 'data-testid="organisation-performance"' 'the job performance usage table'
need "$SCREEN" 'data-testid="organisation-performance-usage-gate"' 'the usage gate'
need "$SCREEN" "metrics.usage is not in this role's manifest" 'an absent usage read names its gate'
need "$SCREEN" 'data-testid="organisation-performance-jobs"' 'the positions table'
need "$SCREEN" 'data-testid="organisation-performance-jobs-gate"' 'the positions gate'
need "$SCREEN" "job_catalogue.list is not in this role's manifest" 'an absent jobs read names its gate'
need "$SCREEN" 'Computed from execution rows, never stored as opinion' 'the performance copy'
need "$SCREEN" 'Open metering' 'the metering link'

# ── the exercising browser scenario is present ────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" 'verify=ORG1.1' 'the scenario tag binding ORG1.1'
  need "$SPEC" 'the authority matrix renders from tenant rows and an absent read names its gate' 'the scenario test title'
  need "$SPEC" '/organisation?tab=authority' 'the scenario opens the authority deep link'
  need "$SPEC" 'job_authorities.get' 'the scenario proves the matrix read'
  need "$SPEC" 'organisation-authority-matrix' 'the scenario asserts the matrix renders'
  need "$SPEC" "job_authorities.get is not in this role's manifest" 'the scenario proves the absent-read gate'
  need "$SPEC" 'organisation-authority-gate' 'the scenario asserts the gate element'
  need "$SPEC" 'organisation-decision-ledger' 'the scenario visits the decision ledger'
  need "$SPEC" 'organisation-performance' 'the scenario visits job performance'
  need "$SPEC" 'decision_policies.create' 'the scenario supplies a tenant decision'
fi

# ── the screen renders no static fixture ──────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_organisation_depth: FAILED" >&2
  exit 1
fi

echo "ok: ORG1.1 the organisation tabs render the authority matrix, decision ledger and job performance; an absent read names its gate"
echo "web_organisation_depth: passed"
