#!/usr/bin/env bash
# The walk-gate decision, extracted from walk.yml so it is executable and testable.
#
# The gate must name the job that failed. A census failure used to veto the suite
# (`walk.needs` listed census), the suite was reported `skipped`, and the gate printed
# "the walk suite did not pass (skipped)" for a suite that never ran. The suite now runs
# whenever classify says walk; this script checks the census BEFORE judging the suite, so
# the census's own failure is what a reader sees.
#
# Inputs (the jobs' results, exported by the workflow):
#   CLASSIFY_RESULT  needs.classify.result      success | failure | cancelled | skipped
#   CLASSIFY_WALK    needs.classify.outputs.walk true | false
#   CENSUS_RESULT    needs.census.result        success | failure | cancelled | skipped
#   CORPUS_RESULT    needs.walk-corpus.result   success | failure | cancelled | skipped
#   WALK_RESULT      needs.walk.result          success | failure | cancelled | skipped
#   PROVEN           true only on a proven push to main (same-SHA merge-group proof; #2852)
set -euo pipefail

if [ "${CLASSIFY_RESULT:-}" != "success" ]; then
  echo "classify did not succeed (${CLASSIFY_RESULT:-missing}); refusing to pass the gate"
  exit 1
fi
# #2852: a proven push to main already passed this gate in the merge group at the same SHA;
# census and walk were skipped, and the gate passes citing that proof.
if [ "${PROVEN:-}" = "true" ]; then
  echo "the push to main is proven by the merge queue at this SHA; the walk suite is not re-run and the gate passes on that proof"
  exit 0
fi
if [ "${CLASSIFY_WALK:-}" != "true" ]; then
  echo "no walk change; the suite is not the gate for this commit"
  exit 0
fi
# The grounding instrument runs before the suite is judged: a change whose census fails has
# no business passing this gate, and the verdict must say so in the census's own name.
if [ "${CENSUS_RESULT:-}" != "success" ]; then
  echo "the grounding census did not pass (${CENSUS_RESULT:-missing}); the walk suite's verdict cannot stand"
  exit 1
fi
# The executed corpus runs on the in-cluster ARC runner (the tailnet transport is unreachable
# from ubuntu-24.04). A skipped corpus is only acceptable when the change cannot touch the
# walk (handled above); for a walk change it is a missing proof, not a pass.
if [ "${CORPUS_RESULT:-}" != "success" ]; then
  echo "the executed walk corpus did not pass (${CORPUS_RESULT:-missing}); the walk suite's verdict cannot stand"
  exit 1
fi
if [ "${WALK_RESULT:-}" = "success" ]; then
  echo "the walk suite passed"
  exit 0
fi
echo "the walk suite did not pass (${WALK_RESULT:-missing})"
exit 1
