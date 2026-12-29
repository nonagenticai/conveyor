#!/usr/bin/env bash
# The walk-gate and web-gate decision matrices (@verify=WALK.GATE.1).
#
# The measured bug (merge-group runs 48487520494/17350/18772/87883): classify said
# walk=true, census failed, the suite was skipped by its `needs`, and the gate reported
# "the walk suite did not pass (skipped)" — blaming a suite that never ran.
#
# #2852 adds the proven-push pass (a proven main push skips web/walk and the gate cites the
# same-SHA merge-group proof) and the extracted web-gate decision script.
# @verify=ci-flow.sibling-proven.2
# @verify=ci-flow.sibling-proven.4
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
script="$root/scripts/ci/walk-gate-decision.sh"
web_script="$root/scripts/ci/web-gate-decision.sh"

failures=0
cases=0
run_case() {
  local name="$1" cr="$2" cw="$3" cns="$4" wr="$5" want_rc="$6" want_text="$7" proven="${8:-}"
  local out rc
  cases=$((cases + 1))
  out=$(CLASSIFY_RESULT="$cr" CLASSIFY_WALK="$cw" CENSUS_RESULT="$cns" WALK_RESULT="$wr" PROVEN="$proven" bash "$script" 2>&1)
  rc=$?
  if [ "$rc" -ne "$want_rc" ]; then
    echo "FAIL: $name: exit $rc, want $want_rc ($out)"
    failures=$((failures + 1))
    return
  fi
  case "$out" in
    *"$want_text"*) echo "ok: $name" ;;
    *) echo "FAIL: $name: message '$out' lacks '$want_text'"; failures=$((failures + 1)) ;;
  esac
}

run_web_case() {
  local name="$1" cr="$2" cu="$3" wr="$4" want_rc="$5" want_text="$6" proven="${7:-}"
  local out rc
  cases=$((cases + 1))
  out=$(CLASSIFY_RESULT="$cr" CLASSIFY_UI="$cu" WEB_RESULT="$wr" PROVEN="$proven" bash "$web_script" 2>&1)
  rc=$?
  if [ "$rc" -ne "$want_rc" ]; then
    echo "FAIL: $name: exit $rc, want $want_rc ($out)"
    failures=$((failures + 1))
    return
  fi
  case "$out" in
    *"$want_text"*) echo "ok: $name" ;;
    *) echo "FAIL: $name: message '$out' lacks '$want_text'"; failures=$((failures + 1)) ;;
  esac
}

walk_before=$failures
# classify failure always refuses — even when the push is proven.
run_case "classify failure refuses" failure true success success 1 "classify did not succeed"
run_case "classify failure refuses even when proven" failure true skipped skipped 1 "classify did not succeed" true
# A non-walk change passes without the suite.
run_case "no walk change passes" success false skipped skipped 0 "no walk change"
# Owner decision 2026-12-28: the live corpus tests the deployed application after the deploy. In the
# merge queue it does not run, and a walk change passes on its own build's census and suite.
run_case "merge_group walk change passes on a green census and suite" success true success success 0 "the walk suite passed"
# A census failure is named as the census — even when the suite passed.
run_case "census red still blocks and is named" success true failure success 1 "the grounding census did not pass (failure)"
# The regression's exact shape: census failed, suite skipped → the census is named, not the suite.
run_case "census failure with skipped suite blames the census" success true failure skipped 1 "the grounding census did not pass (failure)"
run_case "census skipped on a walk change refuses" success true skipped success 1 "the grounding census did not pass (skipped)"
# A real suite failure is named as the suite.
run_case "suite red still blocks and is named" success true success failure 1 "the walk suite did not pass (failure)"
# #2852: a proven push passes citing the same-SHA merge-group proof even though census and
# walk were skipped; PROVEN=false keeps the suite requirement.
run_case "walk proven push passes citing the proof" success true skipped skipped 0 "proven by the merge queue at this SHA" true
run_case "walk unproven push with skipped suite refuses" success true success skipped 1 "the walk suite did not pass (skipped)" false
# A red live corpus is not an input: exported into the environment, it changes no verdict.
CORPUS_RESULT=failure run_case "a red live corpus does not touch the gate" success true success success 0 "the walk suite passed"
if [ "$failures" -eq "$walk_before" ]; then
  echo "ok: ci-flow.sibling-proven.4 walk gate matrix: proven passes citing the proof and unproven failures are named"
fi

web_before=$failures
# #2852: the extracted web-gate decision. Non-UI passes, UI requires the suite result, a proven
# main push passes citing the proof even though the web suite was skipped, and a failed classify
# always refuses. PROVEN=false never substitutes for the suite.
run_web_case "web non-UI change passes" success false skipped 0 "no apps/web change"
run_web_case "web UI suite success passes" success true success 0 "the web suite passed"
run_web_case "web UI suite skip refuses" success true skipped 1 "the web suite did not pass (skipped)"
run_web_case "web UI suite failure refuses" success true failure 1 "the web suite did not pass (failure)"
run_web_case "web proven push passes citing the proof" success true skipped 0 "proven by the merge queue at this SHA" true
run_web_case "web classify failure refuses" failure true success 1 "classify did not succeed"
run_web_case "web classify failure refuses even when proven" failure true skipped 1 "classify did not succeed" true
run_web_case "web proven false keeps the suite requirement (pass)" success true success 0 "the web suite passed" false
run_web_case "web proven false with skipped suite refuses" success true skipped 1 "the web suite did not pass (skipped)" false
if [ "$failures" -eq "$web_before" ]; then
  echo "ok: ci-flow.sibling-proven.2 web gate matrix: proven passes citing the proof and unproven requires the suite result"
fi

echo
if [ "$failures" -eq 0 ]; then
  echo "walk-gate decision: $cases/$cases passing"
  exit 0
fi
echo "walk-gate decision: $failures failing"
exit 1
