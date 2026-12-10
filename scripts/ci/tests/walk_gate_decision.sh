#!/usr/bin/env bash
# The walk-gate decision matrix (@verify=WALK.GATE.1).
#
# The measured bug (merge-group runs 48487520494/17350/18772/87883): classify said
# walk=true, census failed, the suite was skipped by its `needs`, and the gate reported
# "the walk suite did not pass (skipped)" — blaming a suite that never ran.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
script="$root/scripts/ci/walk-gate-decision.sh"

failures=0
run_case() {
  local name="$1" cr="$2" cw="$3" cns="$4" wr="$5" want_rc="$6" want_text="$7"
  local out rc
  out=$(CLASSIFY_RESULT="$cr" CLASSIFY_WALK="$cw" CENSUS_RESULT="$cns" WALK_RESULT="$wr" bash "$script" 2>&1)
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

# classify failure always refuses.
run_case "classify failure refuses" failure true success success 1 "classify did not succeed"
# A non-walk change passes without the suite.
run_case "no walk change passes" success false skipped skipped 0 "no walk change"
# A census failure is named as the census — even when the suite passed.
run_case "census failure is named" success true failure success 1 "the grounding census did not pass (failure)"
# The regression's exact shape: census failed, suite skipped → the census is named, not the suite.
run_case "census failure with skipped suite blames the census" success true failure skipped 1 "the grounding census did not pass (failure)"
# A real suite failure is named as the suite.
run_case "suite failure is named" success true success failure 1 "the walk suite did not pass (failure)"
# Green stays green.
run_case "green passes" success true success success 0 "the walk suite passed"

echo
if [ "$failures" -eq 0 ]; then
  echo "walk-gate decision: 6/6 passing"
  exit 0
fi
echo "walk-gate decision: $failures failing"
exit 1
