#!/usr/bin/env bash
# router_live_probe.sh — live probe of the deployed inference-router for conveyor#626.
#
# Sends the router the requests the #626 deferred live scenarios name and prints each exchange
# (timestamp, request body, status, headers, response body) with a PASS/FAIL verdict. The bearer
# is read from $INFERENCE_ROUTER_TOKEN and is never printed or written. Pure bash (/dev/tcp): it
# runs on the agent pod (bash only, no curl) and on a developer host alike.
#
# Usage:
#   INFERENCE_ROUTER_TOKEN=... bash scripts/probes/router_live_probe.sh \
#       [--host HOST] [--port PORT] [--probe ID]...
#
#   --probe ID   run only that probe (repeatable); default: every live-safe probe
#   --host HOST  router host (default inference-router.inference-router.svc.cluster.local)
#   --port PORT  router port (default 8150)
#   --list       print the probe ids and exit
#
# Exit 0 when every selected probe passed; 1 when one failed; 2 on bad usage.
#
# The offline contract test is scripts/ci/tests/router_live_probes.sh (a loopback stub answers
# each request and asserts the probe classifies it correctly); the recorded live run is under
# docs/evidence/router-live-probes/.
set -euo pipefail

HOST="inference-router.inference-router.svc.cluster.local"
PORT="8150"
SELECTED=()
TOKEN="${INFERENCE_ROUTER_TOKEN:-}"

usage() { sed -n '2,22p' "$0" | sed 's/^# \{0,1\}//'; }
while [ $# -gt 0 ]; do
  case "$1" in
    --host) HOST="${2:?--host needs a value}"; shift 2 ;;
    --port) PORT="${2:?--port needs a value}"; shift 2 ;;
    --probe) SELECTED+=("${2:?--probe needs an id}"); shift 2 ;;
    --list) printf '%s\n' R626.P1.stop R626.P1.knobs R626.P1.null R626.P2.sentinels R626.P2.unknown R626.P3.upstream502 R626.P3.retry_after R626.P3.live503; exit 0 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "router_live_probe: unknown argument $1" >&2; exit 2 ;;
  esac
done

if [ -z "$TOKEN" ]; then
  echo "router_live_probe: INFERENCE_ROUTER_TOKEN is not set (the router requires a licence bearer)" >&2
  exit 2
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/router-live-probe.XXXXXX")"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT

FAILED=0
contains() { case "$1" in *"$2"*) return 0 ;; *) return 1 ;; esac; }

# send <method> <path> <body> [extra header line]
# Sets RESP_RAW (CRLF response exactly as received) and HTTPS_DATE (the Date header).
send() {
  local method="$1" path="$2" body="${3:-}" extra="${4:-}"
  local len=${#body}
  local out rf
  rf="$tmp/raw.$RANDOM"
  exec 3<>"/dev/tcp/$HOST/$PORT" || { RESP_RAW=""; return 1; }
  {
    printf '%s %s HTTP/1.1\r\n' "$method" "$path"
    printf 'Host: %s\r\n' "$HOST"
    printf 'Authorization: Bearer %s\r\n' "$TOKEN"
    printf 'Content-Type: application/json\r\n'
    printf 'Content-Length: %d\r\n' "$len"
    if [ -n "$extra" ]; then printf '%s\r\n' "$extra"; fi
    printf 'Connection: close\r\n\r\n'
    printf '%s' "$body"
  } >&3
  cat <&3 > "$rf" || true
  exec 3<&- 3>&- || true
  RESP_RAW="$(cat "$rf")"
  rm -f "$rf"
}

# send_raw_to <outfile> <body> — a POST whose raw response goes to <outfile> (used by the
# concurrent queue-shed probe). Same headers as `send`.
send_raw_to() {
  local out="$1" body="$2"
  local len=${#body}
  exec 3<>"/dev/tcp/$HOST/$PORT" || { : > "$out"; return 1; }
  {
    printf 'POST /api/chat/completions HTTP/1.1\r\n'
    printf 'Host: %s\r\n' "$HOST"
    printf 'Authorization: Bearer %s\r\n' "$TOKEN"
    printf 'Content-Type: application/json\r\n'
    printf 'Content-Length: %d\r\n' "$len"
    printf 'Connection: close\r\n\r\n'
    printf '%s' "$body"
  } >&3
  cat <&3 > "$out" || true
  exec 3<&- 3>&- || true
}

# parse_response — fills STATUS, HEADERS, BODY from RESP_RAW.
parse_response() {
  local norm="$tmp/norm"
  printf '%s' "$RESP_RAW" | tr -d '\r' > "$norm"
  STATUS="$(awk 'NR==1 {print $2; exit}' "$norm")"
  HEADERS="$(awk 'NR==1 {next} /^$/ {exit} {print}' "$norm")"
  BODY="$(awk 'f {print} /^$/ {f=1}' "$norm")"
}

header() { # header <name> — the header value (trimmed), empty when absent
  printf '%s\n' "$HEADERS" | awk -v want="$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')" '
    { line=tolower($0) }
    index(line, want ":") == 1 { sub(/^[^:]*: */, ""); print; exit }'
}

json_string() { # json_string <field> — first string value of "field": "..." in BODY
  printf '%s' "$BODY" | sed -n "s/.*\"$1\"[[:space:]]*:[[:space:]]*\"\([^\"]*\)\".*/\1/p" | head -n 1
}

start_probe() {
  local id="$1" note="$2"
  printf '=== probe %s ===\n' "$id"
  printf 'at: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo unknown)"
  printf 'note: %s\n' "$note"
}
end_probe() { # end_probe <ok:0|1> <reason>
  printf 'status-line: %s\n' "${RESP_RAW%%$'\r'*}"
  printf '%s\n' "$HEADERS" | sed 's/^/header: /'
  printf 'response-body: %s\n' "$BODY"
  if [ "$1" = 1 ]; then printf 'verdict: PASS %s\n' "$2"; else printf 'verdict: FAIL %s\n' "$2"; FAILED=1; fi
  printf '\n'
}

post_json() { # post_json <body> [extra header line]
  send POST /api/chat/completions "$1" "${2:-}"
  parse_response
}

want() { # want <id> — is this probe selected (or no --probe given?)
  [ "${#SELECTED[@]}" -eq 0 ] && return 0
  local id
  for id in "${SELECTED[@]}"; do [ "$id" = "$1" ] && return 0; done
  return 1
}

# ---------------------------------------------------------------- R626.P1.stop
probe_P1_stop() {
  local body='{"model":"default","messages":[{"role":"user","content":"Reply with exactly these words and nothing else: one two three four five six seven eight nine ten"}],"stop":[" five"],"max_tokens":40}'
  start_probe R626.P1.stop 'stop-bounded request must be cut at the stop sequence'
  printf 'request-body: %s\n' "$body"
  post_json "$body"
  local content finish
  content="$(json_string content)"
  finish="$(json_string finish_reason)"
  if [ "$STATUS" = 200 ] && [ "$finish" = stop ] && [ -n "$content" ] && ! contains "$content" five \
     && [ "$(json_string served_provider)" = pgx-local ]; then
    end_probe 1 "stop cut the answer at ' five' (content: $content)"
  else
    end_probe 0 "expected 200 pgx-local with the answer cut before ' five', got status=$STATUS content='$content' finish=$finish"
  fi
}

# --------------------------------------------------------------- R626.P1.knobs
probe_P1_knobs() {
  local body='{"model":"default","messages":[{"role":"user","content":"Say OK."}],"top_p":0.9,"presence_penalty":0.0,"parallel_tool_calls":false,"chat_template_kwargs":{"enable_thinking":false},"max_tokens":8}'
  start_probe R626.P1.knobs 'top_p/presence_penalty/parallel_tool_calls/chat_template_kwargs forwarded and accepted'
  printf 'request-body: %s\n' "$body"
  post_json "$body"
  if [ "$STATUS" = 200 ] && [ -n "$(json_string content)" ] && [ "$(json_string served_provider)" = pgx-local ]; then
    end_probe 1 "router accepted the documented knobs and answered 200 from pgx-local"
  else
    end_probe 0 "expected 200 pgx-local, got status=$STATUS"
  fi
}

# ---------------------------------------------------------------- R626.P1.null
probe_P1_null() {
  local body='{"model":"default","messages":[{"role":"user","content":"hi"},{"role":"assistant","tool_calls":[{"id":"c1","type":"function","function":{"name":"get_weather","arguments":"{\"city\":\"Amsterdam\"}"}}]},{"role":"tool","content":"12C","tool_call_id":"c1"},{"role":"assistant","content":null}],"max_tokens":8}'
  start_probe R626.P1.null 'null-replay: the assistant turn with content null reaches upstream as "" and answers 200'
  printf 'request-body: %s\n' "$body"
  post_json "$body"
  if [ "$STATUS" = 200 ] && [ -n "$(json_string content)" ]; then
    end_probe 1 "null-content replay answered 200"
  else
    end_probe 0 "expected 200 for the null-content replay, got status=$STATUS"
  fi
}

# ------------------------------------------------------------ R626.P2.sentinels
probe_P2_sentinels() {
  local bodies=(
    '{"messages":[{"role":"user","content":"Say OK."}],"max_tokens":8}'
    '{"model":"","messages":[{"role":"user","content":"Say OK."}],"max_tokens":8}'
    '{"model":"gemma","messages":[{"role":"user","content":"Say OK."}],"max_tokens":8}'
  )
  local labels=("omitted" "empty" "gemma")
  local ok=1 i
  start_probe R626.P2.sentinels 'omitted / "" / gemma router-pick sentinels answer from pgx-local (local-llm)'
  for i in 0 1 2; do
    printf 'request-body[%s]: %s\n' "${labels[$i]}" "${bodies[$i]}"
    post_json "${bodies[$i]}"
    printf '  %s -> status %s served_provider=%s served_model=%s\n' \
      "${labels[$i]}" "$STATUS" "$(json_string served_provider)" "$(json_string served_model)"
    printf '  %s response-body: %s\n' "${labels[$i]}" "$BODY"
    if [ "$STATUS" != 200 ] || [ "$(json_string served_provider)" != pgx-local ] || [ "$(json_string served_model)" != local-llm ]; then
      ok=0
    fi
  done
  # end_probe prints the last response's headers/body; enough to show its shape
  if [ "$ok" = 1 ]; then
    end_probe 1 "all three router-pick sentinels answered 200 from pgx-local/local-llm"
  else
    end_probe 0 "a router-pick sentinel did not answer 200 from pgx-local/local-llm"
  fi
}

# -------------------------------------------------------------- R626.P2.unknown
probe_P2_unknown() {
  local body='{"model":"claude-sonnet-5-5","messages":[{"role":"user","content":"Say OK."}],"max_tokens":8}'
  start_probe R626.P2.unknown 'an undeclared model is refused 404 unknown_model, not substituted'
  printf 'request-body: %s\n' "$body"
  post_json "$body"
  local cls
  cls="$(header x-ir-error-classification)"
  if [ "$STATUS" = 404 ] && [ "$cls" = unknown_model ]; then
    end_probe 1 "undeclared model refused 404 with x-ir-error-classification: unknown_model"
  else
    end_probe 0 "expected 404 unknown_model, got status=$STATUS classification=$cls"
  fi
}

# ----------------------------------------------------------- R626.P3.upstream502
probe_P3_upstream502() {
  local body='{"model":"definitely-not-a-model-xyz","messages":[{"role":"user","content":"hi"}],"max_tokens":4}'
  start_probe R626.P3.upstream502 'pinned upstream 404 becomes a 502 upstream_error and carries no Retry-After'
  printf 'request-body: %s\n' "$body"
  post_json "$body" 'X-Provider: pgx-local'
  local cls ra
  cls="$(header x-ir-error-classification)"
  ra="$(header retry-after)"
  if [ "$STATUS" = 502 ] && [ "$cls" = upstream_error ] && [ -z "$ra" ]; then
    end_probe 1 "pinned upstream error answered 502 upstream_error with no Retry-After"
  else
    end_probe 0 "expected 502 upstream_error with no Retry-After, got status=$STATUS classification=$cls retry-after='$ra'"
  fi
}

# --------------------------------------------------------- R626.P3.retry_after
# The 503-with-Retry-After classification path. A live 503 requires an upstream 429/503 or a
# queue shed after the 120 s slot wait, neither of which can be induced on a healthy provider
# without saturating it; the live run records that gap, and the offline contract harness proves
# this probe against a stub. Sent only when explicitly selected (model "shed-test").
probe_P3_retry_after() {
  local body='{"model":"shed-test","messages":[{"role":"user","content":"hi"}],"max_tokens":4}'
  start_probe R626.P3.retry_after 'a 503 carries Retry-After and classification queue_rejected'
  printf 'request-body: %s\n' "$body"
  post_json "$body"
  local cls ra
  cls="$(header x-ir-error-classification)"
  ra="$(header retry-after)"
  if [ "$STATUS" = 503 ] && [ "$cls" = queue_rejected ] && [ -n "$ra" ]; then
    end_probe 1 "503 shed carried Retry-After: $ra"
  else
    end_probe 0 "expected 503 queue_rejected with Retry-After, got status=$STATUS classification=$cls retry-after='$ra'"
  fi
}

# ----------------------------------------------------------- R626.P3.live503
# Bounded queue-shed probe against a single router pod: the mini3-local provider has
# max_concurrent 1, so a long tier-low request holds its only slot and a second tier-low request
# waits out the router's 120 s provider slot timeout and must answer 503 queue_rejected with
# Retry-After. Takes ~2 minutes and occupies one provider slot for that window; opt-in.
probe_P3_live503() {
  local hold='{"model":"tier-low","messages":[{"role":"user","content":"Write a very long, detailed 6000-word essay about the history of computing. Do not summarise; produce continuous prose."}],"max_tokens":8192}'
  local second='{"model":"tier-low","messages":[{"role":"user","content":"Say OK."}],"max_tokens":8}'
  start_probe R626.P3.live503 'bounded queue-shed: a second tier-low request waits out the 120 s slot timeout and answers 503 queue_rejected with Retry-After'
  printf 'holder-request-body: %s\n' "$hold"
  send_raw_to "$tmp/holder.raw" "$hold" &
  local holder=$!
  sleep 3
  printf 'second-request-start: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo unknown)"
  printf 'request-body: %s\n' "$second"
  post_json "$second"
  printf 'second-request-end: %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo unknown)"
  kill "$holder" 2>/dev/null || true
  wait "$holder" 2>/dev/null || true
  rm -f "$tmp/holder.raw"
  local cls ra
  cls="$(header x-ir-error-classification)"
  ra="$(header retry-after)"
  if [ "$STATUS" = 503 ] && [ "$cls" = queue_rejected ] && [ -n "$ra" ]; then
    end_probe 1 "bounded queue shed answered 503 queue_rejected with Retry-After: $ra"
  else
    end_probe 0 "expected 503 queue_rejected with Retry-After, got status=$STATUS classification=$cls retry-after='$ra'"
  fi
}

if [ "${#SELECTED[@]}" -eq 0 ]; then
  SELECTED=()
  run_default=1
else
  run_default=0
fi

# Validate selected ids first so a typo fails loudly.
if [ "$run_default" = 0 ]; then
  for id in "${SELECTED[@]}"; do
    case "$id" in
      R626.P1.stop|R626.P1.knobs|R626.P1.null|R626.P2.sentinels|R626.P2.unknown|R626.P3.upstream502|R626.P3.retry_after|R626.P3.live503) ;;
      *) echo "router_live_probe: unknown probe id $id" >&2; exit 2 ;;
    esac
  done
fi

# Default live-safe set excludes R626.P3.retry_after (offline stub classifier check) and
# R626.P3.live503 (the ~120 s bounded queue-shed probe, opt-in with --probe).
if [ "$run_default" = 1 ]; then
  probe_P1_stop; probe_P1_knobs; probe_P1_null; probe_P2_sentinels; probe_P2_unknown; probe_P3_upstream502
else
  for id in "${SELECTED[@]}"; do
    case "$id" in
      R626.P1.stop) probe_P1_stop ;;
      R626.P1.knobs) probe_P1_knobs ;;
      R626.P1.null) probe_P1_null ;;
      R626.P2.sentinels) probe_P2_sentinels ;;
      R626.P2.unknown) probe_P2_unknown ;;
      R626.P3.upstream502) probe_P3_upstream502 ;;
      R626.P3.retry_after) probe_P3_retry_after ;;
      R626.P3.live503) probe_P3_live503 ;;
    esac
  done
fi

if [ "$FAILED" -ne 0 ]; then
  printf 'router_live_probe: FAIL — at least one probe failed\n'
  exit 1
fi
printf 'router_live_probe: PASS — every selected probe passed\n'
