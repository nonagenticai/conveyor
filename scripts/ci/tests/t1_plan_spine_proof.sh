#!/usr/bin/env bash
# T1 (#4328) — the plan spine acceptance scenarios T1.1-T1.3 and the AS-01/AS-03/AS-05/AS-13 scenarios
#
# @verify=T1.1 — the declared gate is discharged by an executable capability check
# @verify=T1.2 — every closure output names its real gate and commit
# @verify=T1.3 — the live status is corrected to the measured state
# @verify=svc-01.1 — a portfolio is created, read, listed and updated under if-match
# @verify=svc-01.2 — every portfolio action names its scope and effect
# @verify=svc-01.3 — an update without if-match is refused 409
# @verify=svc-01.4 — in-flight reads one portfolio's programmes and solo projects
# @verify=svc-01.5 — in-flight reads one portfolio's programmes and solo projects only
# @verify=svc-03.1 — a WBS edit after a baseline requires an approved change
# @verify=svc-03.2 — a new baseline without a change request is refused
# @verify=svc-03.3 — a change with no impact analysis is refused 422
# @verify=svc-03.4 — a dependency cycle is refused and leaves no edge
# @verify=svc-05.1 — the capability catalogue rows are created and published through the gate
# @verify=svc-05.2 — a tenant edit survives; no seed path overwrites the row
# @verify=svc-05.3 — seven default domains are seeded and listed
# @verify=svc-05.4 — aggregation by C-ID; unlinked rows reported
# @verify=svc-13.1 — a supplied verdict is ignored; facts are recomputed
# @verify=svc-13.2 — attest derives facts without writing certificates
# @verify=svc-13.3 — an unchanged certificate reverifies; tampered sources fail
# @verify=svc-13.4 — the catalogue serves only records rows
#
# Offline: asserts each named Rust test is defined and not #[ignore]d and that the design
# declares the scenario; runs the named offline shell harness or audit unittest and requires
# exit 0. The Rust proofs themselves run in preflight.yml / ci-public; this harness never
# compiles.
#
# Usage: bash scripts/ci/tests/t1_plan_spine_proof.sh [<scenario-id>|<file>::<ref>]
#   <scenario-id> or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "T1.1|py|scripts/ci/tests/test_audit_t1.py|DeclaredGateTests|scripts/ci/tests/test_audit_t1.py|the declared gate is discharged by an executable capability check"
  "T1.2|py|scripts/ci/tests/test_audit_t1.py|OutputProvenanceTests|scripts/ci/tests/test_audit_t1.py|every closure output names its real gate and commit"
  "T1.3|py|scripts/ci/tests/test_audit_t1.py|StatusTruthTests|scripts/ci/tests/test_audit_t1.py|the live status is corrected to the measured state"
  "svc-01.1|rust|crates/actions/tests/portfolio.rs|the_family_creates_reads_lists_and_updates_under_if_match|docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md|a portfolio is created, read, listed and updated under if-match"
  "svc-01.2|rust|crates/actions/tests/portfolio.rs|every_portfolio_action_names_its_scope_and_effect|docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md|every portfolio action names its scope and effect"
  "svc-01.3|rust|crates/actions/tests/portfolio.rs|an_update_without_if_match_is_refused_with_409|docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md|an update without if-match is refused 409"
  "svc-01.4|rust|crates/actions/tests/portfolio.rs|in_flight_reads_one_portfolios_programmes_and_solo_projects|docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md|in-flight reads one portfolio's programmes and solo projects"
  "svc-01.5|rust|crates/store/tests/portfolio.rs|in_flight_reads_one_portfolio_programmes_and_solo_projects_only|docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md|in-flight reads one portfolio's programmes and solo projects only"
  "svc-03.1|rust|crates/actions/tests/plan_spine.rs|a_wbs_edit_after_a_baseline_requires_an_approved_change|docs/plans/architecture/services/AS-03-wbs-baseline-register.md|a WBS edit after a baseline requires an approved change"
  "svc-03.2|rust|crates/api/tests/pm_baseline_change.rs|a_new_baseline_without_a_change_request_is_refused|docs/plans/architecture/services/AS-03-wbs-baseline-register.md|a new baseline without a change request is refused"
  "svc-03.3|rust|crates/actions/tests/spine_gates.rs|a_change_with_no_impact_analysis_is_refused|docs/plans/architecture/services/AS-03-wbs-baseline-register.md|a change with no impact analysis is refused 422"
  "svc-03.4|rust|crates/actions/tests/plan_spine.rs|a_two_node_dependency_cycle_is_refused|docs/plans/architecture/services/AS-03-wbs-baseline-register.md|a dependency cycle is refused and leaves no edge"
  "svc-05.1|shell|scripts/ci/tests/arch_capability_catalogue.sh|CU1.8|docs/plans/architecture/services/AS-05-capability-register.md|the capability catalogue rows are created and published through the gate"
  "svc-05.2|shell|scripts/ci/tests/arch_capability_catalogue.sh|CU1.9|docs/plans/architecture/services/AS-05-capability-register.md|a tenant edit survives; no seed path overwrites the row"
  "svc-05.3|shell|scripts/ci/tests/arch_capability_catalogue.sh|CU1.1|docs/plans/architecture/services/AS-05-capability-register.md|seven default domains are seeded and listed"
  "svc-05.4|shell|scripts/ci/tests/arch_capability_catalogue.sh|CU1.12|docs/plans/architecture/services/AS-05-capability-register.md|aggregation by C-ID; unlinked rows reported"
  "svc-13.1|rust|crates/actions/tests/proofs_record.rs|a_supplied_verdict_is_ignored|docs/plans/architecture/services/AS-13-proof-and-evidence.md|a supplied verdict is ignored; facts are recomputed"
  "svc-13.2|rust|crates/actions/tests/proofs_attest.rs|attest_derives_without_writing|docs/plans/architecture/services/AS-13-proof-and-evidence.md|attest derives facts without writing certificates"
  "svc-13.3|rust|crates/actions/tests/proofs_reverify.rs|an_unchanged_certificate_reverifies|docs/plans/architecture/services/AS-13-proof-and-evidence.md|an unchanged certificate reverifies; tampered sources fail"
  "svc-13.4|rust|crates/actions/tests/proofs_catalogue.rs|the_catalogue_serves_only_records_rows|docs/plans/architecture/services/AS-13-proof-and-evidence.md|the catalogue serves only records rows"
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
  echo "t1_plan_spine_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t1_plan_spine_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t1_plan_spine_proof: $only ok"
else
  echo "t1_plan_spine_proof: all ${#ROWS[@]} scenarios ok"
fi
