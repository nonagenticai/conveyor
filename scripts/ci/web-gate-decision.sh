#!/usr/bin/env bash
# The web-gate decision, extracted from web.yml so it is executable and testable.
#
# The gate reports on every pull request and merge-group commit: success without the suite
# for a non-UI change, success only after the suite for a UI change, and success citing the
# same-SHA merge-group proof on a proven push to main (#2852).
#
# Inputs (the jobs' results, exported by the workflow):
#   CLASSIFY_RESULT  needs.classify.result      success | failure | cancelled | skipped
#   CLASSIFY_UI      needs.classify.outputs.ui  true | false
#   WEB_RESULT       needs.web.result           success | failure | cancelled | skipped
#   PROVEN           true only on a proven push to main (same-SHA merge-group proof)
set -euo pipefail

if [ "${CLASSIFY_RESULT:-}" != "success" ]; then
  echo "classify did not succeed (${CLASSIFY_RESULT:-missing}); refusing to pass the gate"
  exit 1
fi
if [ "${PROVEN:-}" = "true" ]; then
  echo "the push to main is proven by the merge queue at this SHA; the web suite is not re-run and the gate passes on that proof"
  exit 0
fi
if [ "${CLASSIFY_UI:-}" != "true" ]; then
  echo "no apps/web change; the suite is not the gate for this commit"
  exit 0
fi
if [ "${WEB_RESULT:-}" = "success" ]; then
  echo "the web suite passed"
  exit 0
fi
echo "the web suite did not pass (${WEB_RESULT:-missing})"
exit 1
