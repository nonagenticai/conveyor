#!/usr/bin/env bash
# T0 (#4299) — model and contracts: the 12 behavioural @verify scenarios of AS-10 (board and
# card), AS-11 (run) and AS-12 (approval), and T0MODEL.1-6 (job, version, agreement and run), each
# bound to the Rust test that proves it. T0MODEL.7 is scripts/ci/tests/test_one_store.py.
#
# @verify=svc-10.1 — a card is created in a board
# @verify=svc-10.2 — an invalid transition is refused
# @verify=svc-10.3 — a spec missing the delivery-item shape is refused
# @verify=svc-10.4 — completion without evidence is refused
# @verify=svc-11.1 — a run records its executor and binding pin at creation
# @verify=svc-11.2 — a finished run refuses a nudge and writes no nudge row
# @verify=svc-11.3 — runs.get names the driving job or returns null
# @verify=svc-11.4 — a checkpoint edit is versioned and a stale edit writes nothing
# @verify=svc-12.1 — a standalone gate authorises exactly the call it names
# @verify=svc-12.2 — the requester cannot decide the gate that judges their own request
# @verify=svc-12.3 — a destructive gate refuses an evidence-less request unless a waiver is recorded
# @verify=svc-12.4 — approval policy is tenant data with a strict default and no stored self-approval allowance
# @verify=T0MODEL.1 — a job exists once
# @verify=T0MODEL.2 — only an active job can be published
# @verify=T0MODEL.3 — publishing unchanged content gives no second version
# @verify=T0MODEL.4 — a run on a withdrawn agreement is refused
# @verify=T0MODEL.5 — a waiting run stops when its agreement is withdrawn
# @verify=T0MODEL.6 — a new kind of executor needs no change to the run itself
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d, and
# that the AS service design still declares the scenario (a T0MODEL id has no service design: its
# test file carries the id). The Rust proofs themselves run in
# preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t0_model_contracts_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the T0 manifest's [[scenario]] commands pass
#   (crates/actions/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ROWS=(
  "svc-10.1|crates/actions/tests/board.rs|the_twelve_board_actions_work_over_http|a card is created in a board"
  "svc-10.2|crates/actions/tests/board_satellites.rs|cards_move_obeys_the_matrix_emits_one_event_and_races_on_one_if_match|an invalid transition is refused"
  "svc-10.3|crates/actions/tests/card_done_gate.rs|a_spec_missing_the_delivery_item_shape_is_refused_by_type|a spec missing the delivery-item shape is refused"
  "svc-10.4|crates/actions/tests/card_done_gate.rs|a_work_package_without_evidence_is_refused_and_not_done|completion without evidence is refused"
  "svc-11.1|crates/actions/tests/runs.rs|the_run_carries_its_executor_and_binding_pin|a run records its executor and binding pin at creation"
  "svc-11.2|crates/actions/tests/runs_nudge.rs|a_nudge_to_a_finished_run_is_refused_with_its_state_named|a finished run refuses a nudge and writes no nudge row"
  "svc-11.3|crates/actions/tests/runs_job_link.rs|the_driving_job_travels_with_the_run|runs.get names the driving job or returns null"
  "svc-11.4|crates/actions/tests/runs.rs|checkpoint_edit_is_versioned_and_refuses_stale|a checkpoint edit is versioned and a stale edit writes nothing"
  "svc-12.1|crates/actions/tests/approval_standalone.rs|a_standalone_gate_authorises_the_call_it_names|a standalone gate authorises exactly the call it names"
  "svc-12.2|crates/actions/tests/approval_standalone.rs|a_second_principal_decides_a_gate_the_first_requested|the requester cannot decide the gate that judges their own request"
  "svc-12.3|crates/actions/tests/approval_evidence.rs|a_destructive_gate_refuses_an_evidence_less_request|a destructive gate refuses an evidence-less request unless a waiver is recorded"
  "svc-12.4|crates/actions/tests/approval_policies.rs|the_default_policy_is_required|approval policy is tenant data with a strict default and no stored self-approval allowance"
  "T0MODEL.1|crates/actions/tests/named_verbs.rs|a_job_is_created_once_as_a_draft|a job exists once"
  "T0MODEL.2|crates/actions/tests/named_verbs.rs|only_an_active_job_is_published_as_a_fixed_version|only an active job can be published"
  "T0MODEL.3|crates/store/tests/organisation.rs|release_hash_is_deterministic_and_publish_is_idempotent|publishing unchanged content gives no second version"
  "T0MODEL.4|apps/server/tests/organisation_gate.rs|run_on_a_retired_binding_is_refused_409_before_the_insert|a run on a withdrawn agreement is refused"
  "T0MODEL.5|crates/actions/tests/executor_runtime.rs|a_retired_binding_refuses_before_any_model_call|a waiting run stops when its agreement is withdrawn"
  "T0MODEL.6|crates/store/tests/organisation.rs|third_executor_kind_registers_without_editing_the_run_path|a new kind of executor needs no change to the run itself"
)

not_ignored() { # <file> <fn-name>: exit 0 when the test is not #[ignore]d
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
if module.rust_test_ignored(source, name):
    raise SystemExit(1)
PY
}

run_scenario() { # <id> <file> <fn> <description>
  local id="$1" file="$2" fn="$3" desc="$4"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
    bad "$id — $file does not define $fn"
    return
  fi
  if ! not_ignored "$file" "$fn"; then
    bad "$id — $file::$fn is #[ignore]d (an ignored test proves nothing)"
    return
  fi
  if [[ "$id" == T0MODEL.* ]]; then
    if ! grep -Eq "@verify=${id//./\\.}( |\$)" "$file"; then
      bad "$id — $file does not carry @verify=$id"
      return
    fi
  elif ! grep -Fq "@verify=$id" docs/plans/architecture/services/AS-10-board-and-card.md \
    && ! grep -Fq "@verify=$id" docs/plans/architecture/services/AS-11-run.md \
    && ! grep -Fq "@verify=$id" docs/plans/architecture/services/AS-12-approval.md; then
    bad "$id — no AS-10/AS-11/AS-12 design carries @verify=$id"
    return
  fi
  ok "$id $desc — $file::$fn is defined and un-ignored"
  echo "ok: $id"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fn desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$file::$fn" ]; then
    matched=1
    run_scenario "$id" "$file" "$fn" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "t0_model_contracts_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t0_model_contracts_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t0_model_contracts_proof: $only ok"
else
  echo "t0_model_contracts_proof: all ${#ROWS[@]} scenarios ok"
fi
