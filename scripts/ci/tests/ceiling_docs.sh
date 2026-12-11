#!/usr/bin/env bash
# #2163: the merged contract and the S18 evidence file state the deployed turn ceiling (32) and
# carry the measured probe receipts. Every assertion names its drift; a failure exits non-zero.
#
# @verify=CEILDOC.1 — the contract refuses max_iterations > 32 and no stale > 20 remains; the
# S15 slice plan names the widened caps. This is the line #2042's audit returned NO on.
# @verify=CEILDOC.2 — the evidence file carries the measured runs and their numbers, and
# SESSRETRY.2 is recorded as met; the live equality with the API is the deployment-gated arm.
set -uo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

contract=docs/plans/01-CONTRACT.md
s15=docs/plans/slices/S15-capability-knowledge-memory.md
ev=docs/evidence/2026-12-09-s18-followups.md

# P1 — the contract's create|update refusal names the bound the binary enforces.
chk "contract refuses max_iterations > 32" "$(grep -cF 'max_iterations > 32' "$contract")" 1
chk "contract carries no stale max_iterations > 20" "$(grep -cF 'max_iterations > 20' "$contract")" 0
chk "S15 names the widened turn cap" "$(grep -cF '1..=32' "$s15")" 1
chk "S15 carries no stale 1..=20" "$(grep -cF '1..=20' "$s15")" 0

# P2 — the evidence file carries the measured receipts (live equality is deployment-gated).
chk "run 01a2616f recorded" "$(grep -cF '01a2616f-3fcf-7973-8895-66ef3b939b2b' "$ev")" 1
chk "run 01a261a4 recorded" "$(grep -cF '01a261a4-1352-7775-aa20-cd0dc420a84e' "$ev")" 1
chk "the measurement's counts recorded" "$(grep -cF '6 resolved, 1 unresolved,' "$ev")" 1
chk "turn_limit count recorded (7 of 8)" "$(grep -cF '`agent.turn_limit: the agent used its 20 of 20 turns` **7**' "$ev")" 1
chk "SESSRETRY.2 recorded as met" "$(grep -cF '(`SESSRETRY.2`) is **met**' "$ev")" 1

echo "ceiling_docs: $pass passed; $fail failed"
[ "$fail" -eq 0 ]
