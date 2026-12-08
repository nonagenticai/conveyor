#!/usr/bin/env bash
# Fixture matrix for the official BPMN 2.0 validation (conveyor#1577). Offline:
#   1. a conformant source passes the official schema and the semantic rules;
#   2. a gateway outcome with no target is refused, naming the gateway, the outcome and the fix;
#   3. an unresolved flow endpoint is named;
#   4. an unnamed gateway outcome is refused as ambiguous;
#   5. an unbounded cycle is refused, naming the official loop bound to add;
#   6. a cycle bounded with standardLoopCharacteristics/loopMaximum passes;
#   7. a schema-invalid element is refused by the official schema, naming the element;
#   8. the ratchet fails when a finding class grows and holds when it does not;
#   9. the authored population holds its committed baseline;
#  10. conveyor#1692's exported shape — a message flow in its own collaboration — passes the
#      official schema;
#  11. the same flow inside the process is refused by the schema (tMessageFlow is not a
#      flowElement).
# No network, no git state: the schema is vendored under vendor/bpmn20/xsd/.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 -I scripts/ci/bpmn-validate.py"
F="scripts/ci/fixtures/bpmn"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run() { # run <outfile> <args...>; sets CODE
  local out="$1"
  shift
  set +e
  $P "$@" >"$out" 2>&1
  CODE=$?
  set -e
}

# ── bv.1 (P5.1) — a conformant source passes ─────────────────────────────────────────────
run "$tmp/valid.txt" --source "$F/valid.bpmn"
if [ "$CODE" -eq 0 ] && grep -q "0 finding(s)" "$tmp/valid.txt"; then
  ok "bpmn-schema-valid bv.1 a conformant source passes the official schema and the semantic rules"
else
  bad "bv.1 the valid fixture did not pass: $(cat "$tmp/valid.txt")"
fi

# ── bv.2 (P5.2) — a gateway outcome with no target names gateway, outcome and fix ───────
run "$tmp/missing.txt" --source "$F/gateway_missing_target.bpmn"
if [ "$CODE" -ne 0 ] \
  && grep -q "gateway_ok" "$tmp/missing.txt" \
  && grep -q "f4" "$tmp/missing.txt" \
  && grep -q "matches no element" "$tmp/missing.txt" \
  && grep -q "existing flow-node id" "$tmp/missing.txt"; then
  ok "bpmn-schema-error-named bv.2 a missing target is refused, naming the gateway, the outcome and the fix"
else
  bad "bv.2 the missing target was not named with gateway, outcome and fix: $(cat "$tmp/missing.txt")"
fi

# ── bv.3 — an unresolved flow endpoint is named ─────────────────────────────────────────
run "$tmp/unresolved.txt" --source "$F/unresolved_flow_endpoint.bpmn"
if [ "$CODE" -ne 0 ] && grep -q "unresolved_endpoint f2" "$tmp/unresolved.txt" \
  && grep -q "missing_task" "$tmp/unresolved.txt"; then
  ok "bv.3 an unresolved flow endpoint is named with its ref"
else
  bad "bv.3 the unresolved endpoint was not named: $(cat "$tmp/unresolved.txt")"
fi

# ── bv.4 — an unnamed gateway outcome is ambiguous ──────────────────────────────────────
run "$tmp/ambiguous.txt" --source "$F/ambiguous_outcome.bpmn"
if [ "$CODE" -ne 0 ] && grep -q "gateway_ambiguous" "$tmp/ambiguous.txt" \
  && grep -q "outcome f3 has no name" "$tmp/ambiguous.txt"; then
  ok "bv.4 an unnamed gateway outcome is refused as ambiguous"
else
  bad "bv.4 the ambiguous outcome was not named: $(cat "$tmp/ambiguous.txt")"
fi

# ── bv.5 — an unbounded cycle is refused ────────────────────────────────────────────────
run "$tmp/unbounded.txt" --source "$F/unbounded_loop.bpmn"
if [ "$CODE" -ne 0 ] && grep -q "gateway_loop" "$tmp/unbounded.txt" \
  && grep -q "loopMaximum" "$tmp/unbounded.txt"; then
  ok "bv.5 an unbounded cycle is refused, naming the official loop bound to add"
else
  bad "bv.5 the unbounded cycle was not named: $(cat "$tmp/unbounded.txt")"
fi

# ── bv.6 — a bounded cycle passes ───────────────────────────────────────────────────────
run "$tmp/bounded.txt" --source "$F/bounded_loop.bpmn"
if [ "$CODE" -eq 0 ] && grep -q "0 finding(s)" "$tmp/bounded.txt"; then
  ok "bv.6 a cycle bounded with standardLoopCharacteristics/loopMaximum passes"
else
  bad "bv.6 the bounded loop did not pass: $(cat "$tmp/bounded.txt")"
fi

# ── bv.7 — the official schema refuses an invalid element ───────────────────────────────
run "$tmp/schema.txt" --source "$F/schema_invalid.bpmn"
if [ "$CODE" -ne 0 ] && grep -q "xsd" "$tmp/schema.txt" \
  && grep -q "bogusElement" "$tmp/schema.txt"; then
  ok "bv.7 the official schema refuses an invalid element and names it"
else
  bad "bv.7 the schema-invalid fixture was not refused as expected: $(cat "$tmp/schema.txt")"
fi

# ── bv.8 — the ratchet: a class may shrink, never grow ──────────────────────────────────
run "$tmp/base-zero.txt" --source "$F/valid.bpmn" --write-baseline "$tmp/zero.json"
run "$tmp/grew.txt" --source "$F/ambiguous_outcome.bpmn" --baseline "$tmp/zero.json"
if [ "$CODE" -eq 1 ] && grep -q "ambiguous_outcome grew 0 -> 1" "$tmp/grew.txt"; then
  ok "bv.8a a finding class that grows fails the ratchet"
else
  bad "bv.8a the ratchet did not fail on a grown class: $(cat "$tmp/grew.txt")"
fi
run "$tmp/base-current.txt" --source "$F/ambiguous_outcome.bpmn" --write-baseline "$tmp/current.json"
run "$tmp/held.txt" --source "$F/ambiguous_outcome.bpmn" --baseline "$tmp/current.json"
if [ "$CODE" -eq 0 ] && grep -q "baseline held" "$tmp/held.txt"; then
  ok "bv.8b the ratchet holds when no class grows"
else
  bad "bv.8b the ratchet did not hold: $(cat "$tmp/held.txt")"
fi

# ── bv.9 — the authored population holds its committed baseline ─────────────────────────
run "$tmp/population.txt" --baseline docs/architecture/bpmn-validation-baseline.json \
  --report "$tmp/population.json"
if [ "$CODE" -eq 0 ] && grep -q "baseline held" "$tmp/population.txt"; then
  ok "bv.9 the authored population holds its committed baseline"
else
  bad "bv.9 the authored population grew past its baseline: $(cat "$tmp/population.txt")"
fi

# ── bv.10 (conveyor#1692) — an exported message flow lives in a collaboration ───────────
run "$tmp/export-collaboration.txt" --source "$F/model_export_collaboration.bpmn"
if [ "$CODE" -eq 0 ] && grep -q "0 finding(s)" "$tmp/export-collaboration.txt"; then
  ok "bv.10 an exported model's message flow sits in a collaboration and passes the schema"
else
  bad "bv.10 the exported shape did not validate: $(cat "$tmp/export-collaboration.txt")"
fi

# ── bv.11 — the same flow inside the process is refused by the official schema ──────────
run "$tmp/message-in-process.txt" --source "$F/message_flow_in_process.bpmn"
if [ "$CODE" -ne 0 ] && grep -q "messageFlow" "$tmp/message-in-process.txt"; then
  ok "bv.11 a message flow inside a process is refused by the official schema, naming it"
else
  bad "bv.11 the illegal placement was not refused: $(cat "$tmp/message-in-process.txt")"
fi

if [ "$fail" -ne 0 ]; then
  echo "bpmn_validate: FAILED"
  exit 1
fi
echo "bpmn_validate: passed"
