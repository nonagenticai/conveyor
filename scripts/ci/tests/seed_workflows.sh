#!/usr/bin/env bash
# #2098 — seed, workflow and retention catalogue checks.
#
# Modes:
#   (default)          the workflow catalogue ships; print its workflow count
#   --bus-proof        the care-bus proof is a committed test beside the build
#   --rls              the benchmark RLS probe is the committed CI test
#   --retention        both ninety-day prune schedule rows exist
#   --laya             LIVE: pin the laya request/response shape (needs CONVEYOR_SESSION)
#   --router-rehearsal LIVE: one router rehearsal and its receipt
#                      (needs CONVEYOR_ROUTER_URL, CONVEYOR_ROUTER_TOKEN, CONVEYOR_ROUTER_MODEL)
#   --decisions        the recorded seed decisions hold (SEED.2/5/9/11/12/13)
#   --reproduce        the seed reproduction's byte comparison (SEED.7)
#   --self-test        prove each failure fixture is refused
#
# A live mode exits 2 with the missing prerequisite named; it is never 0 without a
# successful call.  No mode claims a live run that was not made.
#
# SEED_WORKFLOWS_ROOT=<dir> points the tree checks at a fixture (used by --self-test).

set -uo pipefail

SELF="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")"
ROOT="${SEED_WORKFLOWS_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)}"

usage() {
  sed -n '2,18p' "$SELF"
}

# @verify=SEED.1 — the workflow catalogue ships from the tree.
check_default() {
  local cat="$ROOT/seed/processes/workflows/catalogue.yaml" keys titles defs
  if [[ ! -f "$cat" ]]; then
    echo "GAP: seed/processes/workflows/catalogue.yaml is not shipped" >&2
    return 1
  fi
  keys=$(grep -cE '^  - key: ' "$cat")
  titles=$(grep -cE '^    title: ' "$cat")
  defs=$(grep -cE '^    definition:' "$cat")
  if (( keys == 0 )); then
    echo "GAP: the catalogue ships with no workflow entries" >&2
    return 1
  fi
  if [[ "$keys" != "$titles" || "$keys" != "$defs" ]]; then
    echo "GAP: catalogue shape: $keys keys, $titles titles, $defs definitions" >&2
    return 1
  fi
  echo "seed/processes/workflows/catalogue.yaml ships with $keys workflows"
}

# @verify=SEED.4 — the care-bus proof lives beside the build.
check_bus_proof() {
  local test="$ROOT/crates/actions/tests/bus_delivery.rs"
  local note="$ROOT/docs/evidence/seed-workflows/bus-proof.md" n
  if [[ ! -f "$test" ]]; then
    echo "GAP: the committed bus proof is absent: crates/actions/tests/bus_delivery.rs" >&2
    return 1
  fi
  n=$(grep -cE '^async fn ' "$test")
  if (( n < 5 )); then
    echo "GAP: crates/actions/tests/bus_delivery.rs carries $n committed tests; expected at least 5" >&2
    return 1
  fi
  if [[ ! -f "$note" ]]; then
    echo "GAP: the bus proof receipt is absent: docs/evidence/seed-workflows/bus-proof.md" >&2
    return 1
  fi
  if ! grep -q 'bus_delivery.rs' "$note"; then
    echo "GAP: docs/evidence/seed-workflows/bus-proof.md does not name bus_delivery.rs" >&2
    return 1
  fi
  echo "bus proof beside the build: crates/actions/tests/bus_delivery.rs ($n committed tests); receipt docs/evidence/seed-workflows/bus-proof.md"
}

# @verify=SEED.8 — the benchmark RLS probe is a committed CI test.
check_rls() {
  local test="$ROOT/crates/api/tests/benchmark_rls.rs"
  if [[ ! -f "$test" ]]; then
    echo "GAP: the benchmark RLS CI test is absent: crates/api/tests/benchmark_rls.rs" >&2
    return 1
  fi
  if ! grep -q 'fn the_benchmark_tables_are_isolated_and_the_seed_is_immutable' "$test"; then
    echo "GAP: crates/api/tests/benchmark_rls.rs no longer carries the_benchmark_tables_are_isolated_and_the_seed_is_immutable" >&2
    return 1
  fi
  echo "RLS CI test: crates/api/tests/benchmark_rls.rs::the_benchmark_tables_are_isolated_and_the_seed_is_immutable (executed by ci-public.yml's nextest shards)"
}

# @verify=SEED.10 — both ninety-day prune schedule rows exist.
check_retention() {
  local file="$ROOT/seed/tenant-install.json"
  if [[ ! -f "$file" ]]; then
    echo "GAP: seed/tenant-install.json is absent" >&2
    return 1
  fi
  python3 - "$file" <<'PY'
import json
import sys

path = sys.argv[1]
try:
    data = json.load(open(path, encoding="utf-8"))
except Exception as exc:  # noqa: BLE001 - the message is the gap
    print(f"GAP: {path} is not valid JSON: {exc}", file=sys.stderr)
    sys.exit(1)
rows = {row.get("kind"): row for row in data.get("schedules", []) if row.get("enabled")}
need = ["inference_call.prune", "prompt_audit.prune"]
missing = [kind for kind in need if kind not in rows]
if missing:
    print("GAP: seed/tenant-install.json schedules lack: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
for kind in need:
    print(f"{kind}: cron {rows[kind]['cron']}, enabled")
PY
}

# @verify=SEED.3 — the live laya call pins the request shape (deployment-gated).
check_laya() {
  local session="${CONVEYOR_SESSION:-}"
  if [[ -z "$session" ]]; then
    echo "PREREQUISITE: CONVEYOR_SESSION (a session bearer allowed to invoke laya.invoke) is not set; SEED.3 is a live call and is not run without it" >&2
    return 2
  fi
  local url="${CONVEYOR_ACTIONS_URL:-https://conveyor.nonagentic.ai/api/actions}"
  local response code
  response=$(mktemp) || return 1
  code=$(curl -sS -o "$response" -w '%{http_code}' --max-time 60 -X POST "$url" \
    -H "Authorization: Bearer $session" -H 'Content-Type: application/json' \
    -d '{"action":"laya.invoke","output":{}}') || code="000"
  if [[ "$code" != 2* ]]; then
    echo "GAP: laya.invoke returned HTTP $code and did not complete" >&2
    head -c 400 "$response" >&2 || true
    echo >&2
    rm -f "$response"
    return 1
  fi
  python3 - "$ROOT" "$response" "$url" <<'PY'
import datetime
import json
import pathlib
import sys

root, response_path, url = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    response = json.load(open(response_path, encoding="utf-8"))
except Exception as exc:  # noqa: BLE001
    print(f"GAP: laya.invoke returned non-JSON: {exc}", file=sys.stderr)
    sys.exit(1)
request = {"action": "laya.invoke", "output": {}}
stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
out = pathlib.Path(root) / "docs/evidence/seed-workflows" / f"laya-invoke-{stamp}.json"
out.parent.mkdir(parents=True, exist_ok=True)
payload = {"recorded_at": stamp, "url": url, "request": request, "response": response}
out.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
print(f"laya request shape pinned: {out.relative_to(pathlib.Path(root))}")
PY
}

# @verify=SEED.6 — the live-router rehearsal completes (needs the router credentials).
check_router_rehearsal() {
  local missing="" var
  for var in CONVEYOR_ROUTER_URL CONVEYOR_ROUTER_TOKEN CONVEYOR_ROUTER_MODEL; do
    if [[ -z "${!var:-}" ]]; then
      missing="$missing $var"
    fi
  done
  if [[ -n "$missing" ]]; then
    echo "PREREQUISITE:$missing must be set (docs/decisions/0033-seed-catalogue-decisions.md D-SEED-7); SEED.6 is a live rehearsal and is not run without them" >&2
    return 2
  fi
  local request response code
  request=$(mktemp) || return 1
  response=$(mktemp) || return 1
  python3 - "$CONVEYOR_ROUTER_MODEL" > "$request" <<'PY'
import json
import sys

print(json.dumps({
    "model": sys.argv[1],
    "messages": [{"role": "user", "content": "Reply with pong. This is the conveyor seed rehearsal."}],
    "max_tokens": 8,
}))
PY
  code=$(curl -sS -o "$response" -w '%{http_code}' --max-time 120 -X POST "$CONVEYOR_ROUTER_URL" \
    -H "Authorization: Bearer $CONVEYOR_ROUTER_TOKEN" -H 'Content-Type: application/json' \
    -d @"$request") || code="000"
  rm -f "$request"
  if [[ "$code" != 2* ]]; then
    echo "GAP: the router returned HTTP $code and the rehearsal did not complete" >&2
    head -c 400 "$response" >&2 || true
    echo >&2
    rm -f "$response"
    return 1
  fi
  python3 - "$ROOT" "$response" "$CONVEYOR_ROUTER_MODEL" <<'PY'
import datetime
import json
import pathlib
import sys

root, response_path, model = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    response = json.load(open(response_path, encoding="utf-8"))
except Exception as exc:  # noqa: BLE001
    print(f"GAP: the router returned non-JSON: {exc}", file=sys.stderr)
    sys.exit(1)
provider_id = response.get("provider_response_id") or response.get("id")
if not provider_id:
    print("GAP: the router response carries no provider response id", file=sys.stderr)
    sys.exit(1)
stamp = datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
out = pathlib.Path(root) / "docs/evidence/seed-workflows" / f"router-rehearsal-{stamp}.json"
out.parent.mkdir(parents=True, exist_ok=True)
receipt = {"recorded_at": stamp, "model": model, "provider_response_id": provider_id, "response": response}
out.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
print(f"router rehearsal receipt: {out.relative_to(pathlib.Path(root))} (provider response id {provider_id})")
PY
}

check_self_test() {
  local tmp rc
  tmp=$(mktemp -d) || return 1
  trap "rm -rf '$tmp'" EXIT

  mkdir -p "$tmp/seed/processes/workflows"
  SEED_WORKFLOWS_ROOT="$tmp" bash "$SELF" >/dev/null 2>"$tmp/err"
  rc=$?
  if (( rc == 0 )); then
    echo "GAP: self-test: the missing-catalogue fixture passed" >&2
    return 1
  fi
  if ! grep -q 'is not shipped' "$tmp/err"; then
    echo "GAP: self-test: the missing-catalogue fixture did not name the catalogue" >&2
    return 1
  fi
  echo "self-test ok: default refused a missing catalogue (exit $rc)"

  printf '{"schedules": []}\n' > "$tmp/seed/tenant-install.json"
  SEED_WORKFLOWS_ROOT="$tmp" bash "$SELF" --retention >/dev/null 2>"$tmp/err"
  rc=$?
  if (( rc == 0 )) || ! grep -q 'inference_call.prune' "$tmp/err"; then
    echo "GAP: self-test: the missing-prune-rows fixture was not refused naming a row (exit $rc)" >&2
    return 1
  fi
  echo "self-test ok: --retention refused missing prune rows (exit $rc)"

  SEED_WORKFLOWS_ROOT="$tmp" bash "$SELF" --bus-proof >/dev/null 2>"$tmp/err"
  rc=$?
  if (( rc == 0 )) || ! grep -q 'bus proof is absent' "$tmp/err"; then
    echo "GAP: self-test: the missing-bus-proof fixture was not refused naming the proof (exit $rc)" >&2
    return 1
  fi
  echo "self-test ok: --bus-proof refused a missing proof artifact (exit $rc)"

  env -u CONVEYOR_SESSION SEED_WORKFLOWS_ROOT="$tmp" bash "$SELF" --laya >/dev/null 2>"$tmp/err"
  rc=$?
  if (( rc != 2 )) || ! grep -q 'CONVEYOR_SESSION' "$tmp/err"; then
    echo "GAP: self-test: --laya without a bearer did not exit 2 naming CONVEYOR_SESSION (exit $rc)" >&2
    return 1
  fi
  echo "self-test ok: --laya exits 2 naming CONVEYOR_SESSION without a bearer"

  env -u CONVEYOR_ROUTER_URL -u CONVEYOR_ROUTER_TOKEN -u CONVEYOR_ROUTER_MODEL \
    SEED_WORKFLOWS_ROOT="$tmp" bash "$SELF" --router-rehearsal >/dev/null 2>"$tmp/err"
  rc=$?
  if (( rc != 2 )) || ! grep -q 'CONVEYOR_ROUTER_URL' "$tmp/err"; then
    echo "GAP: self-test: --router-rehearsal without credentials did not exit 2 naming them (exit $rc)" >&2
    return 1
  fi
  echo "self-test ok: --router-rehearsal exits 2 naming the router credentials"
}

# The recorded seed decisions (SEED.2, SEED.5, SEED.9, SEED.11, SEED.12, SEED.13),
# run as one test: each mode of check_seed_workflows.py exits 0 or this fails.
check_decisions() {
  local script="$ROOT/scripts/ci/check_seed_workflows.py" failed=0
  if [[ ! -f "$script" ]]; then
    echo "GAP: scripts/ci/check_seed_workflows.py is absent" >&2
    return 1
  fi
  # @verify=SEED.2 — an unbacked built claim is refused (the v1-s13-1 ledger row)
  python3 "$script" --ledger v1-s13-1 || failed=1
  # @verify=SEED.5 — the S13 map questions carry dated decisions
  python3 "$script" --map-decisions || failed=1
  # @verify=SEED.9 — the absent sandbox proof is carried, not claimed
  python3 "$script" --sandbox || failed=1
  # @verify=SEED.11 — the S11 zero seed and the gate receipt are recorded
  python3 "$script" --procedure-defaults || failed=1
  # @verify=SEED.12 — the S11 refusal codes and migration references match the tree
  python3 "$script" --plan-drift || failed=1
  # @verify=SEED.13 — the S15 arm and the Tranche 6 authorisation are recorded
  python3 "$script" --decisions || failed=1
  return "$failed"
}

# @verify=SEED.7 — the seed reproduction validates the committed JSON locks.
check_reproduce() {
  local tool="$ROOT/tools/seed-benchmark/reproduce.py"
  if [[ ! -f "$tool" ]]; then
    echo "GAP: tools/seed-benchmark/reproduce.py is absent" >&2
    return 1
  fi
  python3 "$tool" --byte-compare
}

case "${1:-}" in
  "")
    check_default
    ;;
  --bus-proof)
    check_bus_proof
    ;;
  --rls)
    check_rls
    ;;
  --retention)
    check_retention
    ;;
  --laya)
    check_laya
    ;;
  --router-rehearsal)
    check_router_rehearsal
    ;;
  --decisions)
    check_decisions
    ;;
  --reproduce)
    check_reproduce
    ;;
  --self-test)
    check_self_test
    ;;
  -h | --help)
    usage
    ;;
  *)
    echo "usage: bash scripts/ci/tests/seed_workflows.sh [--bus-proof|--rls|--retention|--laya|--router-rehearsal|--decisions|--reproduce|--self-test]" >&2
    exit 64
    ;;
esac
exit $?
