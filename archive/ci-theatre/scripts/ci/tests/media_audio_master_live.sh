#!/usr/bin/env bash
# @verify=AUD.P3.1 — a live render master lands on its loudness contract.
#
# Deployment-gated. Needs:
#   CONVEYOR_BASE_URL           the deployed base URL
#   CONVEYOR_TOKEN              an approver user token with studio:write (never printed)
#   CONVEYOR_TIMELINE_ID        the saved timeline document
#   CONVEYOR_TIMELINE_VERSION   its version
# Without all four it exits 77 (NOT-RUN) naming the first missing one — never a pass.
#
# The executor refuses a master outside the contract, so a succeeded render IS the audio-contract
# proof at the live scale.
set -euo pipefail

missing=""
for name in CONVEYOR_BASE_URL CONVEYOR_TOKEN CONVEYOR_TIMELINE_ID CONVEYOR_TIMELINE_VERSION; do
  if [ -z "${!name:-}" ]; then missing=$name; break; fi
done
if [ -n "$missing" ]; then
  echo "media_audio_master_live: NOT-RUN — $missing is not set; AUD.P3.1 needs the deployed base URL, an approver token and the saved timeline ids"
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
job_json=""
for _ in $(seq 1 120); do
  job_json=$(invoke jobs.get "{\"id\":\"$job\"}")
  state=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"]["status"])' <<<"$job_json")
  case "$state" in succeeded|failed|cancelled|dead) break;; esac
  sleep 5
done
if [ "$state" != "succeeded" ]; then
  error=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"].get("last_error"))' <<<"$job_json")
  echo "media_audio_master_live: the render $job ended $state: $error"
  exit 1
fi
echo "media_audio_master_live: PASS — job $job succeeded, so its master met the audio contract"
