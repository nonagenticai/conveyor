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
#   WALK_RESULT      needs.walk.result          success | failure | cancelled | skipped
set -euo pipefail

if [ "${CLASSIFY_RESULT:-}" != "success" ]; then
  echo "classify did not succeed (${CLASSIFY_RESULT:-missing}); refusing to pass the gate"
  exit 1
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
if [ "${WALK_RESULT:-}" = "success" ]; then
  echo "the walk suite passed"
  exit 0
fi
echo "the walk suite did not pass (${WALK_RESULT:-missing})"
exit 1
