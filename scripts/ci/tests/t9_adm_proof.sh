#!/usr/bin/env bash
# T9 (#4328) — the TOGAF ADM capability behavioural @verify scenarios (AS-06, AS-07, AS-15) and the three T9 acceptance scenarios (T9.1-T9.3)
#
# @verify=T9.1 — the declared gate is discharged by an executable capability check
# @verify=T9.2 — every closure output names its real gate and commit
# @verify=T9.3 — the live status is corrected to the measured state
# @verify=svc-06.1 — an artefact is created with its type and approved
# @verify=svc-06.2 — a phase advance missing a mandatory artefact is refused
# @verify=svc-06.3 — a contract with incomplete metadata is refused
# @verify=svc-06.4 — a supersede leaves the predecessor unchanged
# @verify=svc-07.1 — a model is created in a declared language and an unknown language is refused
# @verify=svc-07.2 — element counts and unique canonical keys are enforced
# @verify=svc-07.3 — a missing trace binding is listed unbound and nothing is invented
# @verify=svc-07.4 — a duplicate traces link fails named
# @verify=svc-15.1 — a draft board cannot decide before its commissioning decision
# @verify=svc-15.2 — a board sitting opens a meeting and pending approval and decides the subject
# @verify=svc-15.3 — a board decides a model subject by its published content hash
# @verify=svc-15.4 — a delegated board decision records the delegation it cites
#
# Offline: asserts each named Rust test is defined and not #[ignore]d and that the design
# declares the scenario; runs the named offline shell harness or audit unittest and requires
# exit 0. The Rust proofs themselves run in preflight.yml / ci-public; this harness never
# compiles.
#
# Usage: bash scripts/ci/tests/t9_adm_proof.sh [<scenario-id>|<file>::<ref>]
#   <scenario-id> or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "T9.1|py|scripts/ci/tests/test_audit_t9.py|DeclaredGateTests|scripts/ci/tests/test_audit_t9.py|the declared gate is discharged by an executable capability check"
  "T9.2|py|scripts/ci/tests/test_audit_t9.py|OutputProvenanceTests|scripts/ci/tests/test_audit_t9.py|every closure output names its real gate and commit"
  "T9.3|py|scripts/ci/tests/test_audit_t9.py|StatusTruthTests|scripts/ci/tests/test_audit_t9.py|the live status is corrected to the measured state"
  "svc-06.1|rust|crates/actions/tests/architecture_artifacts.rs|create_and_update_return_the_stored_entries|docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md|an artefact is created with its type and approved"
  "svc-06.2|rust|crates/store/tests/architecture_gates.rs|a_phase_closes_on_the_adopted_profile_or_the_standard|docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md|a phase advance missing a mandatory artefact is refused"
  "svc-06.3|rust|crates/actions/tests/architecture_contracts.rs|a_contract_request_without_metadata_is_refused_with_422|docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md|a contract with incomplete metadata is refused"
  "svc-06.4|rust|crates/actions/tests/architecture_supersede_entries.rs|superseding_leaves_the_predecessor_row_and_version_unchanged|docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md|a supersede leaves the predecessor unchanged"
  "svc-07.1|rust|crates/actions/tests/model_bpmn.rs|models_create_accepts_bpmn_and_refuses_an_unknown_language|docs/plans/architecture/services/AS-07-models-and-views.md|a model is created in a declared language and an unknown language is refused"
  "svc-07.2|shell|scripts/ci/tests/arch_programme_model_bindings.sh|CU6.6|docs/plans/architecture/services/AS-07-models-and-views.md|element counts and unique canonical keys are enforced"
  "svc-07.3|shell|scripts/ci/tests/arch_programme_model_bindings.sh|CU6.5|docs/plans/architecture/services/AS-07-models-and-views.md|a missing trace binding is listed unbound and nothing is invented"
  "svc-07.4|shell|scripts/ci/tests/arch_programme_model_bindings.sh|CU6.7|docs/plans/architecture/services/AS-07-models-and-views.md|a duplicate traces link fails named"
  "svc-15.1|rust|crates/store/tests/architecture_board.rs|a_draft_board_cannot_decide_a_contract|docs/plans/architecture/services/AS-15-architecture-board-sitting.md|a draft board cannot decide before its commissioning decision"
  "svc-15.2|rust|crates/actions/tests/pr-arch-14.rs|convene_and_sit|docs/plans/architecture/services/AS-15-architecture-board-sitting.md|a board sitting opens a meeting and pending approval and decides the subject"
  "svc-15.3|shell|scripts/ci/tests/arch_model_artefacts.sh|CU3.6|docs/plans/architecture/services/AS-15-architecture-board-sitting.md|a board decides a model subject by its published content hash"
  "svc-15.4|rust|crates/actions/tests/pr-arch-14.rs|delegated_decision_and_edit_refusal|docs/plans/architecture/services/AS-15-architecture-board-sitting.md|a delegated board decision records the delegation it cites"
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

run_scenario() { # <id> <kind> <file> <ref> <doc> <description>
  local id="$1" kind="$2" file="$3" ref="$4" doc="$5" desc="$6"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  case "$kind" in
    rust)
      if ! grep -Eq "(async )?fn ${ref}\(" "$file"; then
        bad "$id — $file does not define $ref"
        return
      fi
      if ! not_ignored "$file" "$ref"; then
        bad "$id — $file::$ref is #[ignore]d (an ignored test proves nothing)"
        return
      fi
      if ! grep -Fq "@verify=$id" "$doc"; then
        bad "$id — $doc carries no @verify=$id"
        return
      fi
      ok "$id $desc — $file::$ref is defined and un-ignored"
      echo "ok: $id"
      ;;
    shell)
      local out
      out="$(bash "$file" "$ref" 2>&1)"
      if [ $? -ne 0 ]; then
        bad "$id — $file $ref exited non-zero: $(printf '%s' "$out" | tail -1)"
        return
      fi
      ok "$id $desc — $file $ref passed"
      echo "ok: $id"
      ;;
    py)
      if ! grep -Fq "@verify=$id" "$file"; then
        bad "$id — $file carries no @verify=$id"
        return
      fi
      local out
      out="$(python3 -I "$file" "$ref" 2>&1)"
      if [ $? -ne 0 ]; then
        bad "$id — $file $ref exited non-zero: $(printf '%s' "$out" | tail -1)"
        return
      fi
      ok "$id $desc — $file $ref passed"
      echo "ok: $id"
      ;;
    *)
      bad "$id — unknown kind $kind"
      ;;
  esac
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind file ref doc desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$file::$ref" ]; then
    matched=1
    run_scenario "$id" "$kind" "$file" "$ref" "$doc" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "t9_adm_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t9_adm_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t9_adm_proof: $only ok"
else
  echo "t9_adm_proof: all ${#ROWS[@]} scenarios ok"
fi
