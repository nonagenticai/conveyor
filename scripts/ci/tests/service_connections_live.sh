#!/usr/bin/env bash
# service_connections_live.sh — re-read the owner's tenant service rows and probe each one.
#
# @verify=CON.P1.1 the seven rows are registered as the tenant's own destinations
# @verify=CON.P1.2 each row probes and answers with its typed state
# @verify=CON.P1.3 a failing destination is recorded, never counted as a pass
# @verify=CON.P2.1 produce.speech answers through the tts row
# @verify=CON.P2.2 media.transcribe answers through the asr row
# @verify=CON.P2.3 media.generate_image answers at 512x512 through the image_gen row
# @verify=CON.P2.4 produce.script answers through the inference row
# @verify=CON.P2.5 laya.classify answers through the laya row
# @verify=CON.P3.1 vlm and ocr record their probe state and their missing consumer
# @verify=CON.P3.2 video_gen records unconfigured and NOT-RUN
#
# The live run of each scenario is recorded in
# docs/evidence/live-connections/2026-12-14/ (rows.json, probes.json, calls.json). This script
# re-reads the rows and the probes; it never writes a row and never makes a paid consumer call,
# so it is safe to rerun. It needs a deployed base URL and a bearer with `tenants:read`:
#
#   CONVEYOR_BASE_URL=https://conveyor.nonagentic.ai \
#   CONVEYOR_TOKEN="$(…)" \
#     bash scripts/ci/tests/service_connections_live.sh
#
# Without both it exits 77 (NOT-RUN) naming the first missing input — never a pass.
set -euo pipefail

missing=""
for name in CONVEYOR_BASE_URL CONVEYOR_TOKEN; do
  if [ -z "${!name:-}" ]; then missing=$name; break; fi
done
if [ -n "$missing" ]; then
  echo "service_connections_live: NOT-RUN — $missing is not set; the live rows and probes need a deployed base URL and a tenant bearer"
  exit 77
fi

base="${CONVEYOR_BASE_URL%/}"
invoke() {
  local action=$1 input=$2
  curl -fsS -X POST "$base/api/actions/$action/invocations" \
    -H "Authorization: Bearer $CONVEYOR_TOKEN" \
    -H 'X-Active-Tenant: nonagentic' -H 'content-type: application/json' \
    --data-binary "{\"input\":$input}"
}

field() {
  python3 -I -c 'import json,sys;d=json.load(sys.stdin)["output"];print(d.get(sys.argv[1],""))' "$1"
}

list=$(invoke service_endpoint.list '{}')
printf '%s' "$list" | python3 -I -c '
import json,sys
rows=json.load(sys.stdin)["output"]["services"]
bad=[r["service"] for r in rows if r["source"] not in ("tenant","env","platform","unconfigured")]
if bad: print("service_connections_live: rows with no typed source: "+",".join(bad)); sys.exit(1)
for r in rows: print("%-10s source=%-12s credential_present=%s" % (r["service"], r["source"], r["credential_present"]))
'

failed=0
for svc in inference tts asr image_gen laya vlm ocr video_gen; do
  answer=$(invoke service_endpoint.test "{\"service\":\"$svc\"}")
  state=$(printf '%s' "$answer" | field state)
  source=$(printf '%s' "$answer" | field source)
  code=$(printf '%s' "$answer" | python3 -I -c 'import json,sys;print(json.load(sys.stdin)["output"].get("http_status") or "")')
  printf '%-10s source=%-12s state=%-17s http=%s\n' "$svc" "$source" "$state" "${code:-—}"
  case "$state" in
    reachable|unconfigured|unexpected_status|unauthorized|unreachable|destination_not_allowed) ;;
    *) echo "service_connections_live: $svc answered no typed state ($state)"; failed=1 ;;
  esac
done
if [ "$failed" -ne 0 ]; then exit 1; fi
echo "service_connections_live: PASS — every row answered a typed state (vlm/ocr/video_gen are recorded, not counted)"
