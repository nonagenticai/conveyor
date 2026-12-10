#!/usr/bin/env bash
# T14 estate toolkit live probe — publish, probe, one live call, scale up and back.
#
# conveyor#2092 P4.1 (TOOL.18). The deployed build is the only transport:
#
#   printf '<input>' | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 -T "$CONVEYOR_HOST" \
#     'sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i -c conveyor \
#        deploy/conveyor -- conveyor admin action invoke --tenant nonagentic \
#        --name <action> --input /dev/stdin'
#
# Modes:
#   (default) --read-only   list the toolkit's live rows and record what is observed; no write
#   --execute               run the proof: scale up, tools.publish, tools.probe, tools.call,
#                           scale back; every step and response is recorded
#   --self-test             offline: a fake transport exercises the read-only, execute and
#                           refusal paths; never touches the estate
#
# The host/key are the operator's, from the environment and never committed. The exact command
# is recorded in the receipt with the variables unexpanded, so the receipt can be published.
#
# Inputs for --execute (JSON): {"publish": {...}, "probe": {...}, "call": {...},
#                                 "scale_up": "<shell command>", "scale_back": "<shell command>"}
#
# @verify=TOOL.18
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
namespace="${CONVEYOR_NAMESPACE:-conveyor}"
tenant="${CONVEYOR_TENANT:-nonagentic}"

usage() {
  cat >&2 <<'USAGE'
usage: estate_toolkit_probe.sh [scientific_processor] [--read-only|--execute] [--inputs FILE]
                               [--out FILE] [--self-test]

  --read-only   list the toolkit's live rows and record the observation (default)
  --execute     publish, probe, one live call and scale-up/scale-back; needs --inputs
  --inputs      the JSON payloads and scale commands for --execute
  --out         receipt path (default docs/evidence/t14/live/<date>/<toolkit>.json)
  --self-test   offline fake-transport test; no estate access
USAGE
}

die() { printf 'FAILED: %s\n' "$*" >&2; exit 1; }
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }

transport_command() {
  if [ -n "${CONVEYOR_INVOKE:-}" ]; then
    printf 'CONVEYOR_INVOKE=%s <action>\n' "$CONVEYOR_INVOKE"
    return
  fi
  printf 'printf %s | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 -T "$CONVEYOR_HOST" %s\n' \
    "'<input>'" \
    "'sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n $namespace exec -i -c conveyor deploy/conveyor -- conveyor admin action invoke --tenant $tenant --name <action> --input /dev/stdin'"
}

invoke() {
  # invoke ACTION INPUT — the deployed action surface, or CONVEYOR_INVOKE for the self-test.
  local action="$1" input="$2"
  if [ -n "${CONVEYOR_INVOKE:-}" ]; then
    local -a fake
    read -r -a fake <<<"$CONVEYOR_INVOKE"
    printf '%s' "$input" | "${fake[@]}" "$action"
    return
  fi
  : "${CONVEYOR_SSH_KEY:?export CONVEYOR_SSH_KEY (the operator key)}"
  : "${CONVEYOR_HOST:?export CONVEYOR_HOST (user@host of the control plane)}"
  printf '%s' "$input" | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 -T "$CONVEYOR_HOST" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n $namespace exec -i -c conveyor deploy/conveyor -- conveyor admin action invoke --tenant $tenant --name $action --input /dev/stdin"
}

check_ok() {
  # check_ok RESPONSE STEP — refuse a response that is not JSON or carries an error.
  local response="$1" step="$2"
  printf '%s' "$response" | python3 -I -c '
import json, sys
try:
    document = json.load(sys.stdin)
except json.JSONDecodeError as exc:
    print(f"not JSON: {exc}", file=sys.stderr)
    raise SystemExit(1)
if isinstance(document, dict) and document.get("error"):
    print("error:", document.get("error"), file=sys.stderr)
    raise SystemExit(1)
' || die "$step refused: $response"
}

write_readonly_receipt() {
  local out="$1" toolkit_input="$2" toolkit="$3" list="$4" observed_at="$5" command="$6"
  printf '%s' "$list" | python3 -I -c '
import json, sys
raw, toolkit_input, toolkit, observed_at, command, path = sys.argv[1:7]
document = json.loads(raw)
items = [item for item in document.get("items", []) if item.get("toolkit") == toolkit]
published = any(item.get("status") == "published" for item in items)
receipt = {
    "toolkit_input": toolkit_input,
    "toolkit": toolkit,
    "mode": "read-only",
    "observed_at": observed_at,
    "command": command,
    "published": published,
    "tools": [
        {"tool": item.get("tool"), "status": item.get("status"),
         "toolkit_version": item.get("toolkit_version")}
        for item in sorted(items, key=lambda row: (str(row.get("tool")), row.get("toolkit_version") or 0))
    ],
    "result": ("READ-ONLY: published row observed; publish/probe/call/scale remain unexecuted (NEEDS-LIVE)"
               if published else "no published toolkit row observed"),
}
with open(path, "w", encoding="utf-8") as handle:
    json.dump(receipt, handle, indent=2, sort_keys=True)
    handle.write("\n")
print(json.dumps({"toolkit": toolkit, "published": published, "tools": len(receipt["tools"])}))
' "$list" "$toolkit_input" "$toolkit" "$observed_at" "$command" "$out"
}

execute_proof() {
  local out="$1" toolkit_input="$2" toolkit="$3" inputs="$4" observed_at="$5" command="$6"
  [ -f "$inputs" ] || die "--inputs not found: $inputs"
  local publish probe call scale_up scale_back
  publish=$(python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["publish"]))' "$inputs") \
    || die "--inputs has no 'publish' object"
  probe=$(python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["probe"]))' "$inputs") \
    || die "--inputs has no 'probe' object"
  call=$(python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["call"]))' "$inputs") \
    || die "--inputs has no 'call' object"
  scale_up=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["scale_up"])' "$inputs") \
    || die "--inputs has no 'scale_up' command"
  scale_back=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["scale_back"])' "$inputs") \
    || die "--inputs has no 'scale_back' command"
  [ -n "$scale_up" ] || die "--inputs 'scale_up' is empty"
  [ -n "$scale_back" ] || die "--inputs 'scale_back' is empty"

  local tmp scale_ran=""
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"; if [ -n "${scale_ran:-}" ]; then bash -c "$scale_back" >/dev/null 2>&1 || true; fi' EXIT

  bash -c "$scale_up" >"$tmp/scale-up.log" 2>&1 || die "scale_up failed: $(cat "$tmp/scale-up.log")"
  scale_ran=1
  invoke tools.publish "$publish" >"$tmp/publish.json" || die "tools.publish transport failed"
  check_ok "$(cat "$tmp/publish.json")" tools.publish
  invoke tools.probe "$probe" >"$tmp/probe.json" || die "tools.probe transport failed"
  check_ok "$(cat "$tmp/probe.json")" tools.probe
  invoke tools.call "$call" >"$tmp/call.json" || die "tools.call transport failed"
  check_ok "$(cat "$tmp/call.json")" tools.call
  bash -c "$scale_back" >"$tmp/scale-back.log" 2>&1 || die "scale_back failed: $(cat "$tmp/scale-back.log")"
  scale_ran=""
  trap - EXIT

  python3 -I - "$out" "$toolkit_input" "$toolkit" "$observed_at" "$command" "$tmp" <<'PY'
import json, sys
out, toolkit_input, toolkit, observed_at, command, tmp = sys.argv[1:7]
def read(name):
    with open(f"{tmp}/{name}", encoding="utf-8") as handle:
        text = handle.read().strip()
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        return text
receipt = {
    "toolkit_input": toolkit_input,
    "toolkit": toolkit,
    "mode": "execute",
    "observed_at": observed_at,
    "command": command,
    "scale_up": read("scale-up.log"),
    "publish": read("publish.json"),
    "probe": read("probe.json"),
    "call": read("call.json"),
    "scale_back": read("scale-back.log"),
    "result": "LIVE PROOF: publish, probe, one live call and scale-up/scale-back executed",
}
with open(out, "w", encoding="utf-8") as handle:
    json.dump(receipt, handle, indent=2, sort_keys=True)
    handle.write("\n")
print(json.dumps({"toolkit": toolkit, "result": receipt["result"]}))
PY
  rm -rf "$tmp"
}

self_test() {
  local tmp failures=0 status
  tmp=$(mktemp -d)
  cat >"$tmp/fake" <<'FAKE'
#!/usr/bin/env bash
case "$1" in
  tools.list)
    printf '%s' '{"items":[{"toolkit":"scientific","tool":"verify","status":"published","toolkit_version":1}]}'
    ;;
  *) printf '%s' '{"ok":true}' ;;
esac
FAKE
  cat >"$tmp/fake-empty" <<'FAKE'
#!/usr/bin/env bash
printf '%s' '{"items":[]}'
FAKE
  cat >"$tmp/inputs.json" <<'JSON'
{"publish":{"toolkit":"scientific_processor"},"probe":{"toolkit":"scientific_processor"},"call":{"tool":"scientific.verify"},"scale_up":"true","scale_back":"true"}
JSON
  chmod +x "$tmp/fake" "$tmp/fake-empty"

  if ! CONVEYOR_INVOKE="$tmp/fake" "$0" scientific_processor --out "$tmp/read.json" >/dev/null 2>&1; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: read-only success path\n' >&2
  elif ! grep -q '"published": true' "$tmp/read.json"; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: read-only receipt is not published\n' >&2
  fi

  if CONVEYOR_INVOKE="$tmp/fake-empty" "$0" scientific_processor --out "$tmp/empty.json" >/dev/null 2>&1; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: missing toolkit was not refused\n' >&2
  fi

  if ! CONVEYOR_INVOKE="$tmp/fake" "$0" scientific_processor --execute --inputs "$tmp/inputs.json" --out "$tmp/exec.json" >/dev/null 2>&1; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: execute path\n' >&2
  elif ! grep -q '"result": "LIVE PROOF' "$tmp/exec.json"; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: execute receipt lacks the result\n' >&2
  fi

  set +e
  CONVEYOR_INVOKE="$tmp/fake" "$0" scientific_processor --execute --out "$tmp/no-inputs.json" >/dev/null 2>&1
  status=$?
  set -e
  if [ "$status" -ne 2 ]; then
    failures=$((failures + 1)); printf 'SELFTEST FAILED: --execute without --inputs exited %s, want 2\n' "$status" >&2
  fi

  rm -rf "$tmp"
  if [ "$failures" -ne 0 ]; then
    printf 'SELFTEST: %s failure(s)\n' "$failures" >&2
    return 1
  fi
  printf 'SELFTEST: OK (4 cases)\n'
  return 0
}

toolkit_input="scientific_processor"
mode="read-only"
inputs=""
out=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --read-only) mode="read-only" ;;
    --execute) mode="execute" ;;
    --inputs) [ "$#" -ge 2 ] || { usage; exit 2; }; inputs="$2"; shift ;;
    --out) [ "$#" -ge 2 ] || { usage; exit 2; }; out="$2"; shift ;;
    --self-test) self_test; exit $? ;;
    -h|--help) usage; exit 0 ;;
    --*) usage; exit 2 ;;
    *) [ "$toolkit_input" = "scientific_processor" ] || { usage; exit 2; }; toolkit_input="$1" ;;
  esac
  shift
done

case "$toolkit_input" in
  scientific_processor|scientific) toolkit="scientific" ;;
  *) toolkit="$toolkit_input" ;;
esac

if [ "$mode" = "execute" ] && [ -z "$inputs" ]; then
  usage
  exit 2
fi
if [ -z "$out" ]; then
  out="$root/docs/evidence/t14/live/$(date -u +%Y-%m-%d)/$toolkit_input.json"
fi
mkdir -p "$(dirname "$out")"
command="$(transport_command)"
observed_at="$(now)"

if [ "$mode" = "read-only" ]; then
  list="$(invoke tools.list '{"page":{"limit":200}}')" || die "tools.list transport failed"
  summary="$(write_readonly_receipt "$out" "$toolkit_input" "$toolkit" "$list" "$observed_at" "$command")"
  printf '%s\nreceipt=%s\n' "$summary" "$out"
  if printf '%s' "$summary" | grep -q '"published": true'; then
    printf '%s\n' "NEEDS-LIVE: publish/probe/call/scale not executed (use --execute with --inputs)"
    printf '%s\n' "RESULT: READ-ONLY OK"
    exit 0
  fi
  die "no published row for toolkit '$toolkit' (input '$toolkit_input')"
fi

execute_proof "$out" "$toolkit_input" "$toolkit" "$inputs" "$observed_at" "$command"
printf 'receipt=%s\nRESULT: LIVE-PROOF OK\n' "$out"
