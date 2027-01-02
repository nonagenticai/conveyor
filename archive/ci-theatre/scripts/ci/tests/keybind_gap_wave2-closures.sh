#!/usr/bin/env bash
# keybind_gap_wave2-closures.sh — gap unit #3491 key binding harness (wave-2 tranche closures
# #3134, #3136, #3142 and the canonical token refresh #3394).
#
# @verify=KBR.WAVE2.3134 — #3134 T10P1.1..T10P2.5 tagged on dedicated T10 live-governance tests
# @verify=KBR.WAVE2.3136 — #3136 OPSP1.1, OPSP3.1, OPSP4.1, OPSP4.2 tagged on dedicated ops-proof tests
# @verify=KBR.WAVE2.3142 — #3142 T20P1.1..T20P3.2 tagged on dedicated T20 closure-evidence tests
# @verify=KBR.WAVE2.3394 — #3394 TOKEN-CANONICAL.P1.1..P2.4 tagged on dedicated canonical-token tests
#
# Usage: bash scripts/ci/tests/keybind_gap_wave2-closures.sh [KBR.WAVE2.3134|KBR.WAVE2.3136|KBR.WAVE2.3142|KBR.WAVE2.3394]
#
# Offline binding witness only: no compiling `cargo` runs here. scenario_attest executes this
# harness on a cold ubuntu-latest checkout with a 300 s bound (`--run-exec`); the dedicated Rust
# tests in crates/actions/tests/keybind_gap_wave2_closures_{t10,ops,t20}.rs and
# apps/server/tests/keybind_gap_wave2_closures_tokens.rs compile and run in preflight.yml and the
# ci-public checks-shard nextest suites. This harness asserts every listed key carries a literal
# @verify=<KEY> tag on a non-ignored test, runs the fast offline scenario evidence verifiers, and
# runs verify_id_audit on its own verdict lines; the `ok: <id>` lines print only on success.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|KBR.WAVE2.3134|KBR.WAVE2.3136|KBR.WAVE2.3142|KBR.WAVE2.3394) ;;
  *)
    echo "keybind_gap_wave2-closures: unknown scenario: $only" >&2
    exit 2
    ;;
esac

T10_FILE="crates/actions/tests/keybind_gap_wave2_closures_t10.rs"
OPS_FILE="crates/actions/tests/keybind_gap_wave2_closures_ops.rs"
T20_FILE="crates/actions/tests/keybind_gap_wave2_closures_t20.rs"
TOKEN_FILE="apps/server/tests/keybind_gap_wave2_closures_tokens.rs"

fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

for file in "$T10_FILE" "$OPS_FILE" "$T20_FILE" "$TOKEN_FILE"; do
  if [ ! -f "$ROOT/$file" ]; then
    echo "FAIL: $file is missing" >&2
    exit 1
  fi
  if grep -q '#\[ignore' "$ROOT/$file"; then
    echo "FAIL: a mapped dedicated test in $file is #[ignore]d" >&2
    exit 1
  fi
done

check_keys() {
  local file="$1"
  shift
  local key
  for key in "$@"; do
    if ! grep -qF "@verify=${key}" "$ROOT/$file"; then
      bad "literal @verify=${key} is missing from $file"
    fi
  done
}

check_keys "$T10_FILE" \
  T10P1.1 T10P1.2 T10P1.3 T10P1.4 T10P1.5 T10P2.1 T10P2.2 T10P2.3 T10P2.4 T10P2.5
check_keys "$OPS_FILE" OPSP1.1 OPSP3.1 OPSP4.1 OPSP4.2
check_keys "$T20_FILE" \
  T20P1.1 T20P1.2 T20P1.3 T20P2.1 T20P2.2 T20P3.1 T20P3.2
check_keys "$TOKEN_FILE" \
  TOKEN-CANONICAL.P1.1 TOKEN-CANONICAL.P1.2 TOKEN-CANONICAL.P2.1 \
  TOKEN-CANONICAL.P2.2 TOKEN-CANONICAL.P2.3 TOKEN-CANONICAL.P2.4

run_evidence() {
  local id="$1"
  shift
  local out rc
  out="$("$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id verifier exited $rc: $(printf '%s' "$out" | tail -n 3 | tr '\n' ' ')"
    return 0
  fi
  if ! printf '%s\n' "$out" | grep -qF "ok: $id"; then
    bad "$id verifier printed no ok: $id line"
  fi
}

if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3134" ]; then
  for id in T10P1.1 T10P1.2 T10P1.3 T10P1.4 T10P1.5 T10P2.1 T10P2.2 T10P2.3 T10P2.4 T10P2.5; do
    run_evidence "$id" env T10_REQUIRE_LIVE=1 bash "$ROOT/scripts/ci/tests/t10_live_governance.sh" "$id"
  done
fi

if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3136" ]; then
  for id in OPSP1.1 OPSP3.1 OPSP4.1 OPSP4.2; do
    run_evidence "$id" bash "$ROOT/scripts/ci/tests/t6_t7_t14_live_proofs.sh" "$id"
  done
fi

if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3142" ]; then
  for id in T20P1.1 T20P1.2 T20P1.3 T20P2.1 T20P2.2 T20P3.1 T20P3.2; do
    run_evidence "$id" bash "$ROOT/scripts/ci/tests/t20_closure_evidence.sh" "$id"
  done
fi

if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3394" ]; then
  # The dedicated token tests assert the canonical-only contract that survives #3334 (migration
  # 0267 dropped the legacy alias rows). Check the source seam they exercise is still present.
  for needle in \
    'Self::Laya => &[DECISION_MODEL_TOKEN_SECRET]' \
    'Self::Inference => &[LLM_MEDIUM_TOKEN_SECRET]'
  do
    if ! grep -qF "$needle" "$ROOT/apps/server/src/admin/upstream_tokens.rs"; then
      bad "the canonical managed-secret seam $needle is missing from apps/server/src/admin/upstream_tokens.rs"
    fi
  done
fi

if ! python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id \
  --json "$ROOT/scripts/ci/tests/keybind_gap_wave2-closures.sh" >/dev/null; then
  bad "verify_id_audit refused the harness verdict lines"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3134" ]; then
  echo "ok: KBR.WAVE2.3134 T10P1.1..T10P2.5 are tagged on dedicated T10 live-governance tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3136" ]; then
  echo "ok: KBR.WAVE2.3136 OPSP1.1, OPSP3.1, OPSP4.1 and OPSP4.2 are tagged on dedicated ops-proof tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3142" ]; then
  echo "ok: KBR.WAVE2.3142 T20P1.1..T20P3.2 are tagged on dedicated T20 closure-evidence tests"
fi
if [ -z "$only" ] || [ "$only" = "KBR.WAVE2.3394" ]; then
  echo "ok: KBR.WAVE2.3394 TOKEN-CANONICAL.P1.1..P2.4 are tagged on dedicated canonical-token tests"
fi
