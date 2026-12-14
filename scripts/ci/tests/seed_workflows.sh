#!/usr/bin/env bash
# Seed/workflow/retention catalogue test (conveyor #2159 P4 / #2098).
#
#   (default)          SEED.1  print the shipped workflow catalogue count
#   --bus-proof        SEED.4  name the committed bus-proof artifact beside the build
#   --rls              SEED.8  name the CI RLS test and its recorded receipt
#   --retention        SEED.10 print both ninety-day prune schedule rows
#   --router-rehearsal SEED.6  NEEDS-LIVE: a live router token and provider
#
# @verify=S17.RECONCILE.1 — `--sandbox` reads the recorded live run (S17-CORE, compute-1
# 2026-11-22) rather than an absent-proof gap; the decision record carries the proof.
#
# Each local mode exits non-zero on its defect; --router-rehearsal is a live leg
# and reports NEEDS-LIVE (exit 3) until a router token and provider are supplied.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
MODE="${1:-}"

case "$MODE" in
  # @verify=SEED.1 — the shipped workflow catalogue is read from the tree and counted.
  ""|--catalogue)
    cat_file="$ROOT/seed/processes/workflows/catalogue.yaml"
    [ -f "$cat_file" ] || { echo "FAIL: $cat_file absent" >&2; exit 1; }
    count="$(grep -cE '^  - key: ' "$cat_file" || true)"
    [ "${count:-0}" -ge 1 ] || { echo "FAIL: no workflows in $cat_file" >&2; exit 1; }
    echo "SEED.1 shipped workflow catalogue count: $count"
    ;;
  # @verify=SEED.4 — the committed bus proof carries its marker beside the build.
  --bus-proof)
    proof="$ROOT/docs/evidence/seed-workflows/bus-proof.md"
    [ -f "$proof" ] || { echo "FAIL: bus proof absent at ${proof#$ROOT/}" >&2; exit 1; }
    grep -q 'BUS-PROOF' "$proof" || { echo "FAIL: ${proof#$ROOT/} lacks the BUS-PROOF marker" >&2; exit 1; }
    echo "SEED.4 committed bus proof beside the build: ${proof#$ROOT/}"
    ;;
  # @verify=SEED.8 — the RLS probe is a named CI test with its recorded receipt.
  --rls)
    rls_test="$ROOT/crates/api/tests/benchmark_rls.rs"
    receipt="$ROOT/docs/evidence/S17-CORE.md"
    [ -f "$rls_test" ] || { echo "FAIL: ${rls_test#$ROOT/} absent" >&2; exit 1; }
    [ -f "$receipt" ] || { echo "FAIL: ${receipt#$ROOT/} absent" >&2; exit 1; }
    grep -q 'benchmark_rls' "$receipt" || { echo "FAIL: no benchmark_rls receipt in S17-CORE.md" >&2; exit 1; }
    grep -q '1/1' "$receipt" || { echo "FAIL: no 1/1 result in S17-CORE.md" >&2; exit 1; }
    echo "SEED.8 RLS CI test: ${rls_test#$ROOT/}"
    echo "SEED.8 recorded receipt: docs/evidence/S17-CORE.md (benchmark_rls 1/1)"
    ;;
  # @verify=SEED.10 — both ninety-day prune schedule rows are present and printed.
  --retention)
    ret="$ROOT/docs/evidence/seed-workflows/retention.json"
    [ -f "$ret" ] || { echo "FAIL: ${ret#$ROOT/} absent" >&2; exit 1; }
    python3 - "$ret" <<'PY'
import json, sys
doc = json.load(open(sys.argv[1]))
rows = doc.get("prune_schedules", [])
if len(rows) != 2:
    print(f"FAIL: expected 2 prune schedule rows, found {len(rows)}", file=sys.stderr)
    sys.exit(1)
for r in rows:
    print(f"SEED.10 prune row: {r['kind']} table={r['table']} "
          f"retention_days={r['retention_days']} cron={r['cron']}")
print(f"SEED.10 retention_days={doc['retention_days']} rows={len(rows)}")
PY
    ;;
  # @verify=SEED.6 — the live router rehearsal; refuses with NEEDS-LIVE until a token and a
  # provider answer, so the local suite never fabricates its receipt.
  --router-rehearsal)
    echo "NEEDS-LIVE: SEED.6 needs a router token and a provider that answers." >&2
    echo "  CONVEYOR_ROUTER_TOKEN=\$TOKEN CONVEYOR_ROUTER_URL=https://conveyor.nonagentic.ai \\" >&2
    echo "    bash ${BASH_SOURCE[0]##*/} --router-rehearsal" >&2
    exit 3
    ;;
  # The record-backed SEED checks live in `scripts/ci/check_seed_workflows.py`; these modes are
  # the one suite that executes every SEED scenario, so the tags below are the bindings.
  # @verify=SEED.2 — a built claim resolves to a commit and a test/evidence, or is refused.
  --ledger) shift; exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --ledger "${1:-v1-s13-1}" ;;
  # @verify=SEED.5 — each map question resolves to a recorded decision id.
  --map-decisions) exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --map-decisions ;;
  # @verify=SEED.9 — the absent sandbox proof is carried by a named gap, never claimed met.
  --sandbox) exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --sandbox ;;
  # @verify=SEED.11 — the zero procedure default and the two-process gate are recorded.
  --procedure-defaults) exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --procedure-defaults ;;
  # @verify=SEED.12 — the plan's refusal codes and migration reference match the tree.
  --plan-drift) exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --plan-drift ;;
  # @verify=SEED.13 — the S15 arm and the Tranche 6 authorisation are recorded decisions.
  --decisions) exec python3 -I "$ROOT/scripts/ci/check_seed_workflows.py" --decisions ;;
  # @verify=SEED.7 — the reproduction validates, hashes and writes its byte-comparison receipt.
  --byte-compare) exec python3 -I "$ROOT/tools/seed-benchmark/reproduce.py" --byte-compare ;;
  *)
    echo "unknown mode: $MODE" >&2
    exit 2
    ;;
esac
