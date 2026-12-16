#!/usr/bin/env bash
# Bare-checkout check for the plan workspace tab reconciliation (#2828): one URL-driven
# RwSignal tab carries the six plan tabs (#2727/#2794) and the Contribute tab (#2668/#2699).
set -euo pipefail
# @verify=PLANMERGE.1
cd "$(git rev-parse --show-toplevel)"
f=apps/web/src/screens/plan.rs
fail=0
bad() { echo "FAIL: PLANMERGE.1 $1"; fail=1; }
[ -f "$f" ] || bad "$f is missing"
[ "$(grep -c 'fn PlanScreen' "$f")" = "1" ] || bad "PlanScreen is not a single definition"
[ "$(grep -c 'let tab = ' "$f")" = "1" ] || bad "expected exactly one \`let tab =\` binding (no shadowed second tab state)"
grep -q 'let tab = RwSignal::new(plan_tab(' "$f" || bad "tab is not a RwSignal initialised through plan_tab"
grep -q 'fn PlanTabs(tab: RwSignal<String>)' "$f" || bad "PlanTabs does not take the RwSignal tab"
grep -q 'let tab = Signal::derive' "$f" && bad "the stale #2699 Signal::derive tab is still present"
grep -q '"contribute"' "$f" || bad "the Contribute tab value is gone"
grep -q 'tab.get() == "contribute"' "$f" || bad "ContributeTab is not gated on tab == contribute"
for key in wbs baselines boards forecast cadence changes; do
  grep -q "(\"$key\"," "$f" || bad "PLAN_TABS lost the $key tab"
done
[ "$fail" = 0 ] && echo "ok: PLANMERGE.1 one URL-driven plan tab state covers the six plan tabs and Contribute"
exit "$fail"
