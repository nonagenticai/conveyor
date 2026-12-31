#!/usr/bin/env bash
# @verify=DSO.P1.2 — the live studio render leg: the saved timeline dispatches, renders and finalizes.
#
# Deployment-gated. Needs:
#   CONVEYOR_BASE_URL           the deployed base URL, e.g. https://conveyor.nonagentic.ai
#   CONVEYOR_TOKEN              an approver user token with studio:write (never printed)
#   CONVEYOR_TIMELINE_ID        the saved timeline document
#   CONVEYOR_TIMELINE_VERSION   its version
# Without all four it exits 77 (NOT-RUN) naming the first missing one — never a pass.
set -euo pipefail

missing=""
for name in CONVEYOR_BASE_URL CONVEYOR_TOKEN CONVEYOR_TIMELINE_ID CONVEYOR_TIMELINE_VERSION; do
  if [ -z "${!name:-}" ]; then missing=$name; break; fi
done
if [ -n "$missing" ]; then
  echo "media_envelope_live: NOT-RUN — $missing is not set; DSO.P1.2 needs the deployed base URL, an approver token and the saved timeline ids"
  exit 77
fi

invoke() {
  local action=$1 input=$2
  curl -fsS -X POST "$CONVEYOR_BASE_URL/api/actions/$action/invocations" \
    -H "Authorization: Bearer $CONVEYOR_TOKEN" \
    -H 'X-Active-Tenant: nonagentic' -H 'content-type: application/json' \
    -d "{\"input\":$input}"
}

started=$(invoke studio.render_start "{\"document_id\":\"$CONVEYOR_TIMELINE_ID\",\"expected_version\":$CONVEYOR_TIMELINE_VERSION}")
job=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"]["job_id"])' <<<"$started")

state=""
status=""
for _ in $(seq 1 120); do
  status=$(invoke studio.render_status "{\"job_id\":\"$job\"}")
  state=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"]["state"])' <<<"$status")
  case "$state" in succeeded|failed) break;; esac
  sleep 5
done
if [ "$state" != "succeeded" ]; then
  echo "media_envelope_live: the render job $job ended ${state:-unknown}: $status"
  exit 1
fi
final=$(invoke studio.render_finalize "{\"job_id\":\"$job\"}")
output=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"]["output_document_id"])' <<<"$final")
echo "media_envelope_live: PASS — job $job succeeded; export document $output"
