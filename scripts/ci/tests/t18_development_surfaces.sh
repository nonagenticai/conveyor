#!/usr/bin/env bash
# t18_development_surfaces.sh — T18 (#3179): the development surfaces — repository connect and
# manage, development-project charter/steps/gates, and the live issue backlog.
#
# Scenario DEVUIP1.1 — a signed-in tenant submits the connect form for a repository with its
#   installation reference and credential alias, links it to a project, and both the repository's
#   probe state and the project page show the linked repository read from the server.
# Scenario DEVUIP1.2 — a connect without a credential alias is refused by the action and the
#   screen shows the refusal; no repository or link is created.
# Scenario DEVUIP2.1 — chartering a development project with its lane, implementer and acceptance
#   command renders the chartered unit with its ordered steps read from the record.
# Scenario DEVUIP2.2 — the implementer's gate decision is refused and shown in the screen; the
#   designated approver's decision is recorded against the gate.
# Scenario DEVUIP3.1 — the backlog lists issues from the live `/api/issues` response and an empty
#   registry renders an honest empty state.
# Scenario DEVUIP3.2 — selecting a live issue opens its linked development unit's state and an
#   older stored copy is never presented as live data.
#
# This harness is offline and non-compiling: the behavioural half of each UI scenario is the
# Playwright test carrying the @verify id in apps/web/e2e/{repositories,development,issues}.spec.ts,
# which web.yml executes. Scenario attestation runs this script at the PR head; it checks the
# source seams, the spec bindings and the no-fixture rule.
#
# Usage: bash scripts/ci/tests/t18_development_surfaces.sh [DEVUIP1.1|DEVUIP1.2|DEVUIP2.1|DEVUIP2.2|DEVUIP3.1|DEVUIP3.2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

only="${1:-}"
case "$only" in
  ""|DEVUIP1.1|DEVUIP1.2|DEVUIP2.1|DEVUIP2.2|DEVUIP3.1|DEVUIP3.2) ;;
  *)
    echo "t18_development_surfaces: unknown scenario: $only" >&2
    exit 2
    ;;
esac

REPOS=apps/web/src/screens/repositories.rs
PROJECTS=apps/web/src/screens/projects.rs
DEV=apps/web/src/screens/development.rs
ISSUES=apps/web/src/screens/issues.rs
APP=apps/web/src/app.rs
REPO_SPEC=apps/web/e2e/repositories.spec.ts
DEV_SPEC=apps/web/e2e/development.spec.ts
ISSUE_SPEC=apps/web/e2e/issues.spec.ts
fail=0

bad() { echo "FAIL: $1 $2"; fail=1; }

need() { # id file needle what
  local id="$1" file="$2" needle="$3" what="$4"
  if [ ! -f "$file" ]; then
    bad "$id" "$file is missing ($what)"
    return 0
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$id" "$file lacks '$needle' ($what)"
    return 0
  fi
  return 0
}

absent() { # id file needle what
  local id="$1" file="$2" needle="$3" what="$4"
  if [ -f "$file" ] && grep -Fq -- "$needle" "$file"; then
    bad "$id" "$file unexpectedly carries '$needle' ($what)"
    return 0
  fi
  return 0
}

no_fixture() { # id file
  local id="$1" file="$2"
  if [ ! -f "$file" ]; then
    bad "$id" "$file is missing (no-fixture check)"
    return 0
  fi
  if ! bash scripts/ci/tests/web_no_fixture.sh "$file" >/dev/null 2>&1; then
    bad "$id" "$file renders a static fixture (web_no_fixture.sh)"
  fi
  return 0
}

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

# The literal tag is built from the id, never written as a bare token here: the PR contract's
# binding scan must resolve each @verify id to its Playwright spec uniquely.
tag_for() { printf '@verify=%s' "$1"; }

scenario_devuip1_1() {
  local before=$fail
  need DEVUIP1.1 "$APP" '<Route path=path!("/repositories") view=RepositoriesScreen/>' "the /repositories route"
  need DEVUIP1.1 "$REPOS" '"repositories.create"' "the connect write is repositories.create"
  need DEVUIP1.1 "$REPOS" '"repositories.link"' "the link write is repositories.link"
  need DEVUIP1.1 "$REPOS" '"repositories.list"' "the state read is repositories.list"
  need DEVUIP1.1 "$REPOS" '"secrets.list"' "the credential alias resolves through secrets.list"
  need DEVUIP1.1 "$REPOS" 'credential_secret_id' "the connect sends the resolved credential secret"
  need DEVUIP1.1 "$REPOS" 'data-testid="repository-url"' "the connect form carries the repository field"
  need DEVUIP1.1 "$REPOS" 'data-testid="repository-installation"' "the connect form carries the installation reference"
  need DEVUIP1.1 "$REPOS" 'data-testid="repository-credential-alias"' "the connect form carries the credential alias"
  need DEVUIP1.1 "$REPOS" 'data-testid="repository-project"' "the connect form links to a project"
  need DEVUIP1.1 "$REPOS" 'data-testid="repository-probe-state"' "the row renders the repository's probe state"
  need DEVUIP1.1 "$PROJECTS" 'data-testid="project-repositories"' "the project page renders its linked repositories"
  need DEVUIP1.1 "$REPO_SPEC" "$(tag_for DEVUIP1.1)" "the scenario tag in the Playwright spec"
  need DEVUIP1.1 "$REPO_SPEC" 'connecting and linking a repository from the app' "the exercising test title"
  need DEVUIP1.1 "$REPO_SPEC" '"/repositories"' "the spec visits /repositories"
  need DEVUIP1.1 "$REPO_SPEC" '/projects/' "the spec asserts the project page shows the repository"
  no_fixture DEVUIP1.1 "$REPOS"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP1.1 repository connect, link, probe state and project-page read"; fi
}

scenario_devuip1_2() {
  local before=$fail
  need DEVUIP1.2 "$REPOS" 'repositories.create refused:' "the action's refusal is shown in the screen"
  need DEVUIP1.2 "$REPOS" 'notice_error.set(true)' "the refusal is surfaced as an error"
  need DEVUIP1.2 "$REPOS" 'A connect without a credential alias is refused' "the screen states the alias refusal contract"
  need DEVUIP1.2 "$REPO_SPEC" "$(tag_for DEVUIP1.2)" "the scenario tag in the Playwright spec"
  need DEVUIP1.2 "$REPO_SPEC" 'a connect without a credential alias is refused' "the exercising test title"
  need DEVUIP1.2 "$REPO_SPEC" 'repositories.create refused' "the spec asserts the refusal message"
  need DEVUIP1.2 "$REPO_SPEC" 'repositories.list' "the spec verifies no repository was created"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP1.2 missing credential alias refused by the action"; fi
}

scenario_devuip2_1() {
  local before=$fail
  need DEVUIP2.1 "$APP" '<Route path=path!("/development") view=DevelopmentScreen/>' "the /development route"
  need DEVUIP2.1 "$DEV" '"development_projects.list"' "the unit list read"
  need DEVUIP2.1 "$DEV" '"development_projects.get"' "the unit detail read"
  need DEVUIP2.1 "$DEV" '"development_projects.charter"' "the charter write"
  need DEVUIP2.1 "$DEV" '"development_projects.record_step"' "the step write"
  need DEVUIP2.1 "$DEV" 'const STEP_ORDER' "the ordered step vocabulary"
  for step in branch pull_request ci merge rollback_plan deploy live_verify rollback_exercise; do
    need DEVUIP2.1 "$DEV" "\"$step\"" "the ordered step $step"
  done
  need DEVUIP2.1 "$DEV" 'data-testid="development-step"' "the step row renders its state from the record"
  need DEVUIP2.1 "$DEV" 'data-state="recorded"' "a recorded step renders recorded"
  need DEVUIP2.1 "$DEV" 'data-state="pending"' "an unrecorded step renders pending"
  need DEVUIP2.1 "$DEV" 'data-testid="development-charter"' "the charter form control"
  need DEVUIP2.1 "$DEV" 'data-testid="development-record-step"' "the record-step control"
  need DEVUIP2.1 "$DEV_SPEC" "$(tag_for DEVUIP2.1)" "the scenario tag in the Playwright spec"
  need DEVUIP2.1 "$DEV_SPEC" 'chartering a unit shows its ordered steps from the record' "the exercising test title"
  need DEVUIP2.1 "$DEV_SPEC" '"/development"' "the spec visits /development"
  no_fixture DEVUIP2.1 "$DEV"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP2.1 charter and ordered steps read from the record"; fi
}

scenario_devuip2_2() {
  local before=$fail
  need DEVUIP2.2 "$DEV" '"development_projects.review_gate"' "the review gate action"
  need DEVUIP2.2 "$DEV" '"development_projects.merge_gate"' "the merge gate action"
  need DEVUIP2.2 "$DEV" '"development_projects.deploy_gate"' "the deploy gate action"
  need DEVUIP2.2 "$DEV" '"approvals.decide"' "the gate decision action"
  need DEVUIP2.2 "$DEV" 'data-testid="development-gate-approve"' "the gate decision control"
  need DEVUIP2.2 "$DEV" 'approvals.decide refused:' "the action's refusal is shown in the screen"
  need DEVUIP2.2 "$DEV" 'cannot decide' "the screen states the implementer separation rule"
  need DEVUIP2.2 "$DEV" '"development_projects.close"' "the close action"
  need DEVUIP2.2 "$DEV" '"development_projects.rollback"' "the rollback action"
  need DEVUIP2.2 "$DEV_SPEC" "$(tag_for DEVUIP2.2)" "the scenario tag in the Playwright spec"
  need DEVUIP2.2 "$DEV_SPEC" 'the implementer cannot decide its own gate and the approver records the decision' "the exercising test title"
  need DEVUIP2.2 "$DEV_SPEC" 'approvals.decide refused' "the spec asserts the implementer refusal"
  need DEVUIP2.2 "$DEV_SPEC" 'cannot decide' "the spec asserts the separation-of-duties message"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP2.2 gate refusal and approver decision"; fi
}

scenario_devuip3_1() {
  local before=$fail
  need DEVUIP3.1 "$APP" '<Route path=path!("/issues") view=IssuesScreen/>' "the /issues route"
  need DEVUIP3.1 "$ISSUES" 'client.get("/api/issues")' "the live registry read"
  need DEVUIP3.1 "$ISSUES" '"issues"' "the registry issues array"
  need DEVUIP3.1 "$ISSUES" 'data-testid="issues-table"' "the backlog table"
  need DEVUIP3.1 "$ISSUES" 'data-testid="issues-row"' "the backlog row renders number, title and state"
  need DEVUIP3.1 "$ISSUES" 'No issue is reported by the live registry.' "the honest empty state"
  need DEVUIP3.1 "$ISSUE_SPEC" "$(tag_for DEVUIP3.1)" "the scenario tag in the Playwright spec"
  need DEVUIP3.1 "$ISSUE_SPEC" 'the backlog lists live issues for the repository' "the exercising test title"
  need DEVUIP3.1 "$ISSUE_SPEC" '"/issues"' "the spec visits /issues"
  need DEVUIP3.1 "$ISSUE_SPEC" 'No issue is reported by the live registry.' "the spec asserts the empty state"
  no_fixture DEVUIP3.1 "$ISSUES"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP3.1 backlog lists live issues and empty state"; fi
}

scenario_devuip3_2() {
  local before=$fail
  need DEVUIP3.2 "$ISSUES" '"development_projects.list"' "the project join reads development units"
  need DEVUIP3.2 "$ISSUES" '"development_projects.get"' "the linked unit's state is read"
  need DEVUIP3.2 "$ISSUES" 'data-testid="issue-linked-unit"' "the linked unit panel"
  need DEVUIP3.2 "$ISSUES" 'data-testid="issue-linked-unit-state"' "the linked unit state from the record"
  need DEVUIP3.2 "$ISSUES" 'unit_issue_number' "the issue-to-unit join key"
  need DEVUIP3.2 "$ISSUES" '/development?unit=' "the link to the development screen"
  need DEVUIP3.2 "$ISSUES" 'last good registry copy' "the stale stored-copy banner"
  absent DEVUIP3.2 "$ISSUES" 'committed-file fallback' "the removed file fallback wording is gone"
  absent DEVUIP3.2 "$ISSUES" 'issues.json' "the committed pack is not read or presented"
  absent DEVUIP3.2 "$ISSUES" '/design/data/issues' "the committed pack path is not read"
  need DEVUIP3.2 "$ISSUE_SPEC" "$(tag_for DEVUIP3.2)" "the scenario tag in the Playwright spec"
  need DEVUIP3.2 "$ISSUE_SPEC" 'selecting an issue opens its linked unit and an older stored copy is not shown as live' "the exercising test title"
  need DEVUIP3.2 "$ISSUE_SPEC" 'last good registry copy' "the spec asserts the stale banner"
  absent DEVUIP3.2 "$ISSUE_SPEC" 'committed-file fallback' "the spec drops the removed file fallback wording"
  need DEVUIP3.2 "$ISSUE_SPEC" '/development?unit=' "the spec asserts the unit link"
  if [ "$fail" -eq "$before" ]; then echo "ok: DEVUIP3.2 issue joins its unit; stored copy not live"; fi
}

if runs DEVUIP1.1; then scenario_devuip1_1; fi
if runs DEVUIP1.2; then scenario_devuip1_2; fi
if runs DEVUIP2.1; then scenario_devuip2_1; fi
if runs DEVUIP2.2; then scenario_devuip2_2; fi
if runs DEVUIP3.1; then scenario_devuip3_1; fi
if runs DEVUIP3.2; then scenario_devuip3_2; fi

if [ "$fail" -ne 0 ]; then
  echo "t18_development_surfaces: FAILED" >&2
  exit 1
fi
if [ -z "$only" ]; then
  echo "t18_development_surfaces: all scenarios passed"
fi
