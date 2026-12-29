#!/usr/bin/env bash
# @verify=MEM.P1.2 — a live render job declares 2 GiB and completes.
#
# Deployment-gated. Needs:
#   CONVEYOR_BASE_URL           the deployed base URL
#   CONVEYOR_TOKEN              an approver user token with studio:write (never printed)
#   CONVEYOR_TIMELINE_ID        the saved timeline document
#   CONVEYOR_TIMELINE_VERSION   its version
# Without all four it exits 77 (NOT-RUN) naming the first missing one — never a pass.
#
# The live check reads the job's own payload through `jobs.get` and asserts the heavy render kind
# declared at least 2 GiB, then polls the job to a terminal state: the same plan that was
# memcg-OOM-killed at the 512 MiB default must complete with the declared cap.
set -euo pipefail

missing=""
for name in CONVEYOR_BASE_URL CONVEYOR_TOKEN CONVEYOR_TIMELINE_ID CONVEYOR_TIMELINE_VERSION; do
  if [ -z "${!name:-}" ]; then missing=$name; break; fi
done
if [ -n "$missing" ]; then
  echo "media_render_memory_live: NOT-RUN — $missing is not set; MEM.P1.2 needs the deployed base URL, an approver token and the saved timeline ids"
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

job_json=$(invoke jobs.get "{\"id\":\"$job\"}")
memory=$(python3 -I -c 'import json,sys;d=json.load(sys.stdin)["output"];print((d.get("payload") or {}).get("limits",{}).get("memory_bytes",0))' <<<"$job_json")
if [ "${memory:-0}" -lt 2147483648 ]; then
  echo "media_render_memory_live: the job $job declared ${memory:-0} bytes of memory, less than 2 GiB"
  exit 1
fi

state=""
for _ in $(seq 1 120); do
  job_json=$(invoke jobs.get "{\"id\":\"$job\"}")
  state=$(python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"]["status"])' <<<"$job_json")
  case "$state" in succeeded|failed|cancelled|dead) break;; esac
  sleep 5
done
if [ "$state" != "succeeded" ]; then
  echo "media_render_memory_live: the job $job ended $state under a 2 GiB cap"
  exit 1
fi
echo "media_render_memory_live: PASS — job $job declared $memory bytes and succeeded"
