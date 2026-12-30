#!/usr/bin/env bash
# web_plan_workspace.sh — the plan workspace carries its six URL tabs, cadence decisions and
# change decisions (conveyor#2727).
#
# PLAN1.1 — /plan?tab=wbs|baselines|boards|forecast|cadence|changes renders each section, keeps
#   the tab in the URL across reload and Back, and every tab renders its rows or a named empty
#   state.
# PLAN1.2 — a pending change request is approved or returned with a rationale through
#   approvals.decide; a missing rationale is the server's 422 change_rationale_required shown
#   verbatim, and with a rationale the decision is recorded.
# (The scenario tags live on apps/web/e2e/plan.spec.ts; this inventory harness avoids repeating
# the literal tag so each id stays bound to one changed test file.)
#
# Inventory mode proves the screen and the server carry the declared behaviour and that each
# scenario is bound to its exercising Playwright spec (apps/web/e2e/plan.spec.ts). The live
# execution of that spec, and the backend test in plan_spine.rs, are the required gates at the
# PR head; no Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_plan_workspace.sh            # both scenarios
#      bash scripts/ci/tests/web_plan_workspace.sh PLAN1.1   # one scenario
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

PLAN=apps/web/src/screens/plan.rs
SPEC=apps/web/e2e/plan.spec.ts
APPROVALS=crates/actions/src/control/approvals.rs
PLAN_TESTS=crates/actions/tests/plan_spine.rs

check_need() { # id file needle description
  local id="$1" file="$2" needle="$3" what="$4"
  if [ ! -f "$file" ]; then
    echo "FAIL: $id ($what: $file is missing)"
    return 1
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    echo "FAIL: $id ($what: $file does not carry '$needle')"
    return 1
  fi
  return 0
}

check_spec() { # id title
  local id="$1" title="$2"
  if [ ! -f "$SPEC" ]; then
    echo "FAIL: $id (exercising Playwright spec is missing: $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "@verify=$id" "$SPEC"; then
    echo "FAIL: $id (no @verify=$id tag in $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "$title" "$SPEC"; then
    echo "FAIL: $id (no tagged Playwright test '$title' in $SPEC)"
    return 1
  fi
  if ! grep -Fq -- "test(\"@verify=$id $title\"" "$SPEC"; then
    echo "FAIL: $id (no test(\"@verify=$id $title\") in $SPEC)"
    return 1
  fi
  return 0
}

scenario_plan_1_1() {
  local ok=0
  check_need PLAN1.1 "$PLAN" '("wbs", "WBS")' 'the WBS tab' || ok=1
  check_need PLAN1.1 "$PLAN" '("baselines", "Baselines")' 'the Baselines tab' || ok=1
  check_need PLAN1.1 "$PLAN" '("boards", "Boards")' 'the Boards tab' || ok=1
  check_need PLAN1.1 "$PLAN" '("forecast", "Baseline vs forecast")' 'the Baseline vs forecast tab' || ok=1
  check_need PLAN1.1 "$PLAN" '("cadence", "Cadence")' 'the Cadence tab' || ok=1
  check_need PLAN1.1 "$PLAN" '("changes", "Change control")' 'the Change control tab' || ok=1
  check_need PLAN1.1 "$PLAN" 'use_query_map' 'the tab is URL state' || ok=1
  check_need PLAN1.1 "$PLAN" 'use_navigate' 'the URL facet is mirrored on navigation' || ok=1
  check_need PLAN1.1 "$PLAN" '/plan?tab=' 'a tab click writes the documented query facet' || ok=1
  check_need PLAN1.1 "$PLAN" 'data-testid=format!("plan-tab-{key}")' 'each tab carries a stable test id' || ok=1
  check_need PLAN1.1 "$PLAN" 'data-testid="plan-forecast"' 'the forecast comparison renders' || ok=1
  check_need PLAN1.1 "$PLAN" 'data-testid="plan-board"' 'the boards tab renders the project board' || ok=1
  check_need PLAN1.1 "$PLAN" 'No change request is recorded against this project.' 'changes has a named empty state' || ok=1
  check_need PLAN1.1 "$PLAN" 'No cadence is recorded for this programme.' 'cadence has a named empty state' || ok=1
  check_spec PLAN1.1 'each plan tab renders its rows or named empty state' || ok=1
  check_need PLAN1.1 "$SPEC" 'page.reload()' 'the spec proves reload keeps the tab' || ok=1
  check_need PLAN1.1 "$SPEC" 'page.goBack()' 'the spec proves Back keeps the tab' || ok=1
  return "$ok"
}

scenario_plan_1_2() {
  local ok=0
  check_need PLAN1.2 "$PLAN" '"Decision rationale"' 'the decision rationale input' || ok=1
  check_need PLAN1.2 "$PLAN" '"Approve request"' 'the approve control' || ok=1
  check_need PLAN1.2 "$PLAN" '"Return for analysis"' 'the return control' || ok=1
  check_need PLAN1.2 "$PLAN" '"approvals.decide"' 'the decision calls the served action' || ok=1
  check_need PLAN1.2 "$PLAN" 'invoke_problem' 'the refusal keeps the server machine code' || ok=1
  check_need PLAN1.2 "$PLAN" 'problem.kind' 'the 422 code is shown verbatim' || ok=1
  check_need PLAN1.2 "$APPROVALS" '"change_rationale_required"' 'the server refuses a bare change decision with the stable code' || ok=1
  check_need PLAN1.2 "$APPROVALS" 'record.approval.gate == "change"' 'the refusal is scoped to the change gate' || ok=1
  check_need PLAN1.2 "$PLAN_TESTS" 'a_change_decision_requires_a_rationale' 'the server test names the rationale rule' || ok=1
  check_spec PLAN1.2 'a change request is decided with a rationale' || ok=1
  check_need PLAN1.2 "$SPEC" 'change_rationale_required' 'the spec asserts the server refusal code verbatim' || ok=1
  check_need PLAN1.2 "$SPEC" 'registers.get' 'the spec reads back the recorded decision' || ok=1
  return "$ok"
}

fail=0
run() { # id function
  if "$2"; then
    echo "ok: $1"
  else
    fail=1
  fi
}

case "${1:-}" in
  "") run PLAN1.1 scenario_plan_1_1; run PLAN1.2 scenario_plan_1_2 ;;
  PLAN1.1) run PLAN1.1 scenario_plan_1_1 ;;
  PLAN1.2) run PLAN1.2 scenario_plan_1_2 ;;
  *)
    echo "usage: web_plan_workspace.sh [PLAN1.1|PLAN1.2]" >&2
    exit 2
    ;;
esac
exit "$fail"
