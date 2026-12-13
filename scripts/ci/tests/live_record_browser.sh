#!/usr/bin/env bash
# @verify=BIMG.2 — media.record_browser records a short inline page on the DEPLOYED runner and
# writes proof.mp4 (#2380, after #2348/#2355 gave the browser image its ffmpeg).
#
# The live half needs a deployment and a bearer, so without them this check is a named SKIP and
# never a pass. Run it as:
#
#   CONVEYOR_HOST=https://conveyor.nonagentic.ai \
#   CONVEYOR_TOKEN="$(…)" \
#   [CONVEYOR_TENANT=nonagentic] \
#     bash scripts/ci/tests/live_record_browser.sh
#
# `CONVEYOR_TENANT` is sent as X-Active-Tenant for a principal with more than one membership.
# Exit 0 only when the job reaches `succeeded` and its artefacts list `proof.mp4`.
set -uo pipefail

host="${CONVEYOR_HOST:-}"
token="${CONVEYOR_TOKEN:-}"
tenant="${CONVEYOR_TENANT:-}"

if [ -z "$host" ] || [ -z "$token" ]; then
  echo "SKIP live_record_browser: set CONVEYOR_HOST and CONVEYOR_TOKEN for the live run (BIMG.2)"
  exit 0
fi

host="${host%/}"
headers=(-H "Authorization: Bearer $token" -H 'content-type: application/json')
if [ -n "$tenant" ]; then
  headers+=(-H "X-Active-Tenant: $tenant")
fi

invoke() { # invoke <action> <input-json> -> response body on stdout, HTTP code on fd 3
  local action="$1" input="$2" body code
  body="$(mktemp)"
  code=$(curl -sS --connect-timeout 10 --max-time 60 -o "$body" -w '%{http_code}' -X POST "${headers[@]}" \
    --data-binary "$input" "$host/api/actions/$action/invocations") || code=000
  cat "$body"
  echo "$code" >&3
  rm -f "$body"
}

job_id="$(invoke media.record_browser \
  '{"input":{"html":"<html><body><h1>proof</h1></body></html>","duration_ms":3000,"width":1280,"height":720,"part_id":"proof"}}' \
  3>/tmp/live_record_browser.code | python3 -c 'import json,sys; print(json.load(sys.stdin)["output"]["job_id"])' 2>/dev/null)"
code="$(cat /tmp/live_record_browser.code 2>/dev/null || echo 000)"
rm -f /tmp/live_record_browser.code

if [ -z "$job_id" ]; then
  echo "FAIL live_record_browser: the enqueue answered HTTP $code with no job_id" >&2
  exit 1
fi
echo "enqueued media.record_browser job $job_id (HTTP $code)"

status=""
deadline=$(( $(date +%s) + 900 ))
while [ "$(date +%s)" -lt "$deadline" ]; do
  result="$(invoke jobs.get "{\"input\":{\"id\":\"$job_id\"}}" 3>/tmp/live_record_browser.code 2>/dev/null)"
  code="$(cat /tmp/live_record_browser.code 2>/dev/null || echo 000)"
  if [ "$code" != "200" ]; then
    rm -f /tmp/live_record_browser.code
    echo "FAIL live_record_browser: jobs.get answered HTTP $code for job $job_id (an expired bearer reads 401 here): $(printf '%s' "$result" | head -c 300)" >&2
    exit 1
  fi
  status="$(printf '%s' "$result" | python3 -c \
    'import json,sys; d=json.load(sys.stdin); print(d.get("output",{}).get("status",""))' 2>/dev/null)"
  case "$status" in
    succeeded|failed|dead|cancelled) break ;;
  esac
  sleep 5
done
rm -f /tmp/live_record_browser.code

if [ "$status" != "succeeded" ]; then
  echo "FAIL live_record_browser: job $job_id ended '$status' (HTTP $code): $(printf '%s' "$result" | head -c 400)" >&2
  exit 1
fi

printf '%s' "$result" | python3 -c '
import json, sys
d = json.load(sys.stdin)["output"]
names = [a.get("name") for a in d.get("artefacts", [])]
if "proof.mp4" not in names:
    print("FAIL live_record_browser: artefacts {} do not carry proof.mp4".format(names), file=sys.stderr)
    raise SystemExit(1)
row = next(a for a in d["artefacts"] if a.get("name") == "proof.mp4")
print("PASS live_record_browser: job {} succeeded, proof.mp4 {} bytes sha256 {}".format(
    d.get("id"), row.get("bytes"), row.get("sha256")))
' || exit 1
