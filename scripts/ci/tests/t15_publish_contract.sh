#!/usr/bin/env bash
# T15 (#3139) — tools.publish requires a passing recorded replay and an unskippable binding
# ceiling: the offline half of the acceptance scenarios.
#
# @verify=PUBP1.1 — tools.publish refuses a validated draft with no passing recorded
#   tool_authoring.test result (422 contract_test_required; no version, no gate).
# @verify=PUBP1.2 — a failing replay is recorded and refused; a passing replay is persisted at
#   the draft's content hash and admits publication; a content change invalidates it.
# @verify=PUBP2.1 — tools.publish without binding_id is refused (422 binding_required; no
#   version, no gate) rather than skipping the effect-ceiling check.
#
# PUBP2.2 is proved by the Rust test
# `crates/actions/tests/tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`
# (403 effect_ceiling on a destructive draft under a write binding; no version written).
#
# The Rust tests run in ci-public (`cargo test -p conveyor-actions --test tool_authoring`); this
# harness asserts the proving test targets and the T15 gate mappings exist and that the gate's
# self-test passes, including the reconciled 2026-12-23 open-item targets (openapi31, TOOL.9
# promotion platform_version and #3431 BYO tenant-endpoint probe). No cargo, no database, no
# network.
#
# Usage: bash scripts/ci/tests/t15_publish_contract.sh [PUBP1.1|PUBP1.2|PUBP2.1|PUBP2.2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

have() { # file literal
  if ! grep -Fq -- "$2" "$1"; then
    bad "missing $2 in $1"
    return 1
  fi
  return 0
}

gate_self_test() {
  local out
  if ! out="$(python3 -I scripts/check-t15-tool-gate.py --self-test 2>&1)"; then
    bad "check-t15-tool-gate.py --self-test failed: $out"
    return 1
  fi
  case "$out" in
    *"contract clauses"*) ;;
    *)
      bad "the T15 gate self-test does not bind the contract clauses: $out"
      return 1
      ;;
  esac
  case "$out" in
    *"reconciled clauses"*) ;;
    *)
      bad "the T15 gate self-test does not bind the reconciled open-item clauses: $out"
      return 1
      ;;
  esac
  return 0
}

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

case "$only" in
  "" | PUBP1.1 | PUBP1.2 | PUBP2.1 | PUBP2.2) ;;
  *) echo "t15_publish_contract: unknown scenario: $only" >&2; exit 2 ;;
esac

gate_self_test || true

# Reconciled 2026-12-23 closure-review open items: the dedicated OpenAPI 3.1 typed-refusal
# fixture (T15-R1), the promotion platform_version stamp (TOOL.9), and the BYO tenant-endpoint
# probe with no environment fallback (#3431).
before=$fail
have crates/actions/tests/openapi31.rs 'an_openapi31_typed_ref_is_refused' || true
have crates/actions/tests/openapi31.rs 'openapi_typed_ref' || true
have crates/actions/tests/tool_promotion.rs 'a_promotion_stamps_the_platform_version' || true
have crates/actions/tests/jeveration_text_to_image.rs 'tools_probe_reads_the_tenant_jeveration_endpoint' || true
have crates/actions/tests/jeveration_text_to_image.rs 'tools_probe_does_not_fall_back_to_env_for_byo' || true
have scripts/check-t15-tool-gate.py 'RECONCILED_CLAUSES' || true
if [ "$fail" -eq "$before" ]; then
  ok "reconciled 2026-12-23 open-item targets and gate mapping exist"
fi

if runs PUBP1.1; then
  before=$fail
  have crates/actions/tests/tool_authoring.rs \
    'publication_refuses_a_draft_with_no_passing_recorded_replay' || true
  have crates/actions/src/tool_authoring.rs 'contract_test_required' || true
  have scripts/check-t15-tool-gate.py \
    'publication_refuses_a_draft_with_no_passing_recorded_replay' || true
  if [ "$fail" -eq "$before" ]; then
    ok "PUBP1.1 recorded-replay refusal target and gate mapping exist"
  fi
fi

if runs PUBP1.2; then
  before=$fail
  have crates/actions/tests/tool_authoring.rs \
    'a_failing_replay_is_recorded_and_a_passing_replay_admits_publication' || true
  have crates/actions/tests/tool_authoring.rs \
    'publication_requires_a_passing_replay_for_every_operation' || true
  have crates/actions/src/tool_authoring.rs 'set_draft_meta_tx' || true
  have crates/actions/src/tool_authoring.rs 'contract_tests' || true
  have crates/actions/src/tool_authoring.rs 'contract_test_failed' || true
  have scripts/check-t15-tool-gate.py \
    'a_failing_replay_is_recorded_and_a_passing_replay_admits_publication' || true
  if [ "$fail" -eq "$before" ]; then
    ok "PUBP1.2 replay record/admission targets and gate mapping exist"
  fi
fi

if runs PUBP2.1; then
  before=$fail
  have crates/actions/tests/tool_authoring.rs \
    'publishing_without_a_binding_is_refused_without_a_version_or_gate' || true
  have crates/actions/src/tool_authoring.rs 'binding_required' || true
  have scripts/check-t15-tool-gate.py \
    'publishing_without_a_binding_is_refused_without_a_version_or_gate' || true
  if [ "$fail" -eq "$before" ]; then
    ok "PUBP2.1 missing-binding refusal target and gate mapping exist"
  fi
fi

if runs PUBP2.2; then
  before=$fail
  have crates/actions/tests/tool_authoring.rs \
    'the_publishing_job_cannot_widen_its_own_effect_ceiling' || true
  have crates/actions/src/tool_authoring.rs 'effect_ceiling' || true
  have scripts/check-t15-tool-gate.py \
    'the_publishing_job_cannot_widen_its_own_effect_ceiling' || true
  if [ "$fail" -eq "$before" ]; then
    ok "PUBP2.2 ceiling-widening target and gate mapping exist"
  fi
fi

exit "$fail"
