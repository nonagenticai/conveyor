#!/usr/bin/env bash
# @verify=THR.P2.1 — media.render_timeline renders on the DEPLOYED media image and succeeds without a memcg OOM (#2464).
#
# What a pass proves. The script sets no memory limit, so the job runs at the cap its kind
# declares. #2464's ffmpeg thread pools follow the job's CPU quota (one thread per 500m); since
# #2462 the render kinds declare 2 GiB / 2000m / 1800 s instead of the dispatcher's 512 MiB
# default, so this script no longer exercises the 512 MiB fit for this kind (that proof was
# measured under #2464 before #2462 and is historical). A succeeded job IS the no-OOM evidence:
# a memcg OOM kills ffmpeg and fails the job. The check is only meaningful against a DEPLOYED
# media image; a pre-fix image at this cap is expected to OOM.
#
# The live half needs a deployment and a bearer, so without them this check is a named SKIP and
# never a pass. Run it as:
#
#   CONVEYOR_HOST=https://conveyor.nonagentic.ai \
#   CONVEYOR_TOKEN="$(…)" \
#   [CONVEYOR_TENANT=nonagentic] \
#     bash scripts/ci/tests/live_render_default_cap.sh
#
# `CONVEYOR_TENANT` is sent as X-Active-Tenant for a principal with more than one membership. The
# bearer needs `documents:write` (to store the plan) and `capabilities:write` (to enqueue the job).
#
# `media.render_timeline` takes a STORED plan document (`studio.render-plan/1`), not inline EDL
# bytes, so the script computes the segment's canonical cache key exactly as the executor does
# (`Plan::segment_key`: the SHA-256 of the sorted-key canonical JSON of audio contract, EDL,
# encoder and settings), stores the plan through `documents.create`, then renders it at
# `quality: final`. One 1 s segment with an empty EDL — a black card at the project cadence — is
# the smallest plan that still runs the segment encoder, which is where the thread arguments
# live. Exit 0 only when the job reaches `succeeded`.
set -uo pipefail

host="${CONVEYOR_HOST:-}"
token="${CONVEYOR_TOKEN:-}"
tenant="${CONVEYOR_TENANT:-}"

if [ -z "$host" ] || [ -z "$token" ]; then
  echo "SKIP live_render_default_cap: set CONVEYOR_HOST and CONVEYOR_TOKEN for the live run (THR.P2.1)"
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

# The plan's bytes, base64, and its segment key — the same canonical object the executor hashes.
plan_b64="$(python3 - <<'PY'
import base64, hashlib, json
settings = {"width": 1920, "height": 1080, "fps": 30, "sample_rate": 48000}
edl = {"tracks": [], "captions": []}
canonical = {
    "audio_contract": {
        "master_lufs": -14.0,
        "true_peak_db": -1.0,
        "sample_rate": settings["sample_rate"],
    },
    "edl": edl,
    "encoder": {
        "video_codec": "h264",
        "crf": 18,
        "pix_fmt": "yuv420p",
        "audio_codec": "aac",
        "audio_bitrate": "192k",
    },
    "settings": settings,
}
key = hashlib.sha256(
    json.dumps(canonical, sort_keys=True, separators=(",", ":")).encode()
).hexdigest()
plan = {
    "schema": "studio.render-plan/1",
    "settings": settings,
    "segments": [
        {"index": 0, "start_ticks": 0, "end_ticks": 90000, "key": key, "edl": edl}
    ],
}
print(base64.b64encode(json.dumps(plan, separators=(",", ":")).encode()).decode())
PY
)"

created="$(invoke documents.create \
  "{\"input\":{\"title\":\"THR.P2.1 default-cap render plan\",\"content_type\":\"application/json\",\"content_base64\":\"$plan_b64\"}}" \
  3>/tmp/live_render_default_cap.code)"
code="$(cat /tmp/live_render_default_cap.code 2>/dev/null || echo 000)"
rm -f /tmp/live_render_default_cap.code

plan_id="$(printf '%s' "$created" | python3 -c 'import json,sys; print(json.load(sys.stdin)["output"]["id"])' 2>/dev/null)"
plan_sha="$(printf '%s' "$created" | python3 -c 'import json,sys; print(json.load(sys.stdin)["output"]["content_hash"] or "")' 2>/dev/null)"
if [ -z "$plan_id" ] || [ -z "$plan_sha" ]; then
  echo "FAIL live_render_default_cap: documents.create answered HTTP $code with no plan id/hash: $(printf '%s' "$created" | head -c 300)" >&2
  exit 1
fi
echo "stored the render plan document $plan_id (sha256 $plan_sha, HTTP $code)"

job_id="$(invoke media.render_timeline \
  "{\"input\":{\"plan\":{\"document_id\":\"$plan_id\",\"sha256\":\"$plan_sha\"},\"documents\":{\"plan\":\"$plan_id\"},\"quality\":\"final\"}}" \
  3>/tmp/live_render_default_cap.code | python3 -c 'import json,sys; print(json.load(sys.stdin)["output"]["job_id"])' 2>/dev/null)"
code="$(cat /tmp/live_render_default_cap.code 2>/dev/null || echo 000)"
rm -f /tmp/live_render_default_cap.code

if [ -z "$job_id" ]; then
  echo "FAIL live_render_default_cap: the enqueue answered HTTP $code with no job_id" >&2
  exit 1
fi
echo "enqueued media.render_timeline job $job_id (HTTP $code)"

status=""
deadline=$(( $(date +%s) + 900 ))
while [ "$(date +%s)" -lt "$deadline" ]; do
  result="$(invoke jobs.get "{\"input\":{\"id\":\"$job_id\"}}" 3>/tmp/live_render_default_cap.code 2>/dev/null)"
  code="$(cat /tmp/live_render_default_cap.code 2>/dev/null || echo 000)"
  if [ "$code" != "200" ]; then
    rm -f /tmp/live_render_default_cap.code
    echo "FAIL live_render_default_cap: jobs.get answered HTTP $code for job $job_id (an expired bearer reads 401 here): $(printf '%s' "$result" | head -c 300)" >&2
    exit 1
  fi
  status="$(printf '%s' "$result" | python3 -c \
    'import json,sys; d=json.load(sys.stdin); print(d.get("output",{}).get("status",""))' 2>/dev/null)"
  case "$status" in
    succeeded|failed|dead|cancelled) break ;;
  esac
  sleep 5
done
rm -f /tmp/live_render_default_cap.code

if [ "$status" != "succeeded" ]; then
  echo "FAIL live_render_default_cap: job $job_id ended '$status' (HTTP $code) — a memcg OOM on a pre-fix image reads here: $(printf '%s' "$result" | head -c 400)" >&2
  exit 1
fi

printf '%s' "$result" | python3 -c '
import json, sys
d = json.load(sys.stdin)["output"]
rows = d.get("artefacts", [])
print("PASS live_render_default_cap: job {} succeeded at the dispatcher default cap; artefacts {}".format(
    d.get("id"), [a.get("name") for a in rows]))
render = next((a for a in rows if a.get("name") == "render.mp4"), None)
if render:
    print("  render.mp4 {} bytes sha256 {}".format(render.get("bytes"), render.get("sha256")))
'
