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
  local name="$1" cr="$2" cw="$3" cns="$4" corp="$5" wr="$6" want_rc="$7" want_text="$8" proven="${9:-}"
  local out rc
  cases=$((cases + 1))
  out=$(CLASSIFY_RESULT="$cr" CLASSIFY_WALK="$cw" CENSUS_RESULT="$cns" CORPUS_RESULT="$corp" WALK_RESULT="$wr" PROVEN="$proven" bash "$script" 2>&1)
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
run_case "classify failure refuses" failure true success success success 1 "classify did not succeed"
run_case "classify failure refuses even when proven" failure true skipped skipped skipped 1 "classify did not succeed" true
# A non-walk change passes without the suite; a skipped corpus is a pass only there.
run_case "no walk change passes" success false skipped skipped skipped 0 "no walk change"
# The in-cluster corpus job is part of the walk verdict: its failure or a skip on a walk change
# refuses the gate and is named as the corpus.
run_case "corpus failure is named" success true success failure success 1 "the executed walk corpus did not pass (failure)"
run_case "corpus skipped with a walk change refuses" success true success skipped success 1 "the executed walk corpus did not pass (skipped)"
# A fork PR runs no corpus on the self-hosted pool (its skipped job is honest): the gate
# passes only when the change cannot touch the walk, and still refuses a walk change.
run_case "fork PR non-walk with skipped corpus passes" success false skipped skipped skipped 0 "no walk change"
run_case "fork PR walk change with skipped corpus refuses" success true success skipped skipped 1 "the executed walk corpus did not pass (skipped)"
run_case "corpus failure with skipped suite blames the corpus" success true success failure skipped 1 "the executed walk corpus did not pass (failure)"
# A census failure is named as the census — even when the suite passed.
run_case "census failure is named" success true failure success success 1 "the grounding census did not pass (failure)"
# The regression's exact shape: census failed, suite skipped → the census is named, not the suite.
run_case "census failure with skipped suite blames the census" success true failure success skipped 1 "the grounding census did not pass (failure)"
# A real suite failure is named as the suite.
run_case "suite failure is named" success true success success failure 1 "the walk suite did not pass (failure)"
# Green stays green.
run_case "green passes" success true success success success 0 "the walk suite passed"
# #2852: a proven push passes citing the same-SHA merge-group proof even though census and
# walk were skipped; PROVEN=false keeps the suite requirement.
run_case "walk proven push passes citing the proof" success true skipped skipped skipped 0 "proven by the merge queue at this SHA" true
run_case "walk unproven push with skipped suite refuses" success true success success skipped 1 "the walk suite did not pass (skipped)" false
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
