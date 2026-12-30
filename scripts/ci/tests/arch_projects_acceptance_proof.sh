#!/usr/bin/env bash
# conveyor — the five ARCH-* projects' acceptance proof harness (close plan P1.3 / B2).
#
# One scenario per project acceptance row in acceptance/programme/ARCH-*.toml. Each scenario
# either runs the committed offline harness (with its scenario filter) that proves the project's
# declared behaviour, or asserts the named Rust test is defined and is not #[ignore]d. The Rust
# proofs themselves run in preflight.yml / ci-public; this harness never compiles, never touches
# the network or a database.
#
# @verify=ARCHPRINCIPLES.1 the adopted principles catalogue is PF-1 v5 (AP-01…AP-33); snapshot, SPEC §3 and the artefact agree
# @verify=ARCHPRINCIPLES.2 every AP-01…AP-33 entry has a derivation edge and an existing realization path
# @verify=ARCHPRINCIPLES.3 dual control: a distinct approver decides the artefact gate the requester opened
# @verify=ARCHPRINCIPLES.4 a model element carries a validated trace link to the operational record it governs
# @verify=ARCHPRELIM.1 typed ADM artefacts are model-backed and verified from committed source and tests
# @verify=ARCHPRELIM.2 the ADM phase gate requires the mandatory approved artefacts before a phase advances
# @verify=ARCHPRELIM.3 a model-bound stale mandatory artefact is reported not-evidenced in phase progress
# @verify=ARCHPRELIM.4 the governance baseline: Design Board charter, PR-ARCH procedures and the waiver review calendar
# @verify=ARCHBIZ.1 the Phase B business layer catalogue and matrix agree with the Phase B model
# @verify=ARCHBIZ.2 a draft or stale model binding on a typed ADM artefact is refused and writes no row
# @verify=ARCHBIZ.3 the capability catalogue and domain vocabulary are served from the database
# @verify=ARCHBIZ.4 ADM phase coverage: Phase D technology baseline/target and technology_standards catalogue
# @verify=ARCHDATA.1 the full-scope data architecture review names the measured landscape
# @verify=ARCHDATA.2 every governed catalogued table carries owner, classification and retention; gaps are named
# @verify=ARCHDATA.3 the capability catalogue maps every legacy capability domain to its corrected new domain
# @verify=ARCHDATA.4 an approved request provisions the tenant, the first user and the one-time licence token once
# @verify=ARCHDATA.5 a new tenant table carries RLS ENABLE+FORCE and a tenant_isolation policy (structural tenant isolation)
# @verify=ARCHMODEL.1 the programme Motivation/Strategy model core validates structurally
# @verify=ARCHMODEL.2 the published mirror binds the model revision by content hash
# @verify=ARCHMODEL.3 strategy sets and campaigns join the programme and project by tenant-composite keys
# @verify=ARCHMODEL.4 benefits.trace reads the motivation-to-benefit path as a tenant read
# @verify=ARCHMODEL.5 the strategy-architect allowlist holds the machine-grantable actions incl. strategy.claim.approve
# @verify=ARCHMODEL.6 a model element traces to the operational record it governs (requirements catalog trace links)
#
# Usage: bash scripts/ci/tests/arch_projects_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   harness  spec = scripts/ci/tests/<harness>.sh:<scenario-filter>  (runs the committed offline harness)
#   rust     spec = <rust-test-file>::<fn-name>            (asserts the test is defined, not ignored)
ROWS=(
  "ARCHPRINCIPLES.1|harness|scripts/ci/tests/arch_pf1_v5.sh:PU1.1|the adopted principles catalogue is PF-1 v5 (AP-01…AP-33); snapshot, SPEC §3 and the artefact agree"
  "ARCHPRINCIPLES.2|harness|scripts/ci/tests/arch_principles_derivation.sh:PU3.1|every AP-01…AP-33 entry has a derivation edge and an existing realization path"
  "ARCHPRINCIPLES.3|rust|crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact|dual control: a distinct approver decides the artefact gate the requester opened"
  "ARCHPRINCIPLES.4|harness|scripts/ci/tests/arch_trace_ends.sh:CU2.1|a model element carries a validated trace link to the operational record it governs"
  "ARCHPRELIM.1|harness|scripts/ci/tests/arch_model_artefacts.sh:CU3.1|typed ADM artefacts are model-backed and verified from committed source and tests"
  "ARCHPRELIM.2|harness|scripts/ci/tests/t9_adm_phase_gate.sh:ADMP1.1|the ADM phase gate requires the mandatory approved artefacts before a phase advances"
  "ARCHPRELIM.3|harness|scripts/ci/tests/arch_phase_model_stale.sh:PGST.1|a model-bound stale mandatory artefact is reported not-evidenced in phase progress"
  "ARCHPRELIM.4|harness|scripts/ci/tests/governance_followup.sh:GOVP.1|the governance baseline: Design Board charter, PR-ARCH procedures and the waiver review calendar"
  "ARCHBIZ.1|harness|scripts/ci/tests/business_layer_extension.sh:BA1.1|the Phase B business layer catalogue and matrix agree with the Phase B model"
  "ARCHBIZ.2|harness|scripts/ci/tests/arch_model_artefacts.sh:CU3.2|a draft or stale model binding on a typed ADM artefact is refused and writes no row"
  "ARCHBIZ.3|harness|scripts/ci/tests/arch_capability_catalogue.sh:CU1.1|the capability catalogue and domain vocabulary are served from the database"
  "ARCHBIZ.4|harness|scripts/ci/tests/adm_phase_coverage.sh:ADMC.1|ADM phase coverage: Phase D technology baseline/target and technology_standards catalogue"
  "ARCHDATA.1|harness|scripts/ci/tests/data_architecture_review.sh:DATA-REV.1|the full-scope data architecture review names the measured landscape"
  "ARCHDATA.2|rust|crates/actions/tests/data_governance.rs::governance_rows_roundtrip_and_coverage_names_an_ungoverned_table|every governed catalogued table carries owner, classification and retention; gaps are named"
  "ARCHDATA.3|harness|scripts/ci/tests/arch_capability_catalogue.sh:CU1.2|the capability catalogue maps every legacy capability domain to its corrected new domain"
  "ARCHDATA.4|harness|scripts/ci/tests/tenant_rollup.sh:RUP-TENANT.4|an approved request provisions the tenant, the first user and the one-time licence token once"
  "ARCHDATA.5|harness|scripts/ci/tests/c1_baseline_model_decision.sh:C1BL.1|a new tenant table carries RLS ENABLE+FORCE and a tenant_isolation policy (structural tenant isolation)"
  "ARCHMODEL.1|harness|scripts/ci/tests/arch_programme_model_core.sh:CU9.1|the programme Motivation/Strategy model core validates structurally"
  "ARCHMODEL.2|harness|scripts/ci/tests/arch_programme_model_bindings.sh:CU6.1|the published mirror binds the model revision by content hash"
  "ARCHMODEL.3|harness|scripts/ci/tests/arch_strategy_join.sh:CU4.1|strategy sets and campaigns join the programme and project by tenant-composite keys"
  "ARCHMODEL.4|harness|scripts/ci/tests/arch_benefits_trace.sh:CU5.1|benefits.trace reads the motivation-to-benefit path as a tenant read"
  "ARCHMODEL.5|harness|scripts/ci/tests/arch_strategy_architect.sh:CU7.1|the strategy-architect allowlist holds the machine-grantable actions incl. strategy.claim.approve"
  "ARCHMODEL.6|harness|scripts/ci/tests/arch_trace_ends.sh:CU2.1|a model element traces to the operational record it governs (requirements catalog trace links)"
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

run_harness() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local path="${spec%%:*}" scenario="${spec#*:}"
  if [ ! -f "$path" ]; then
    bad "$id" "missing harness $path"
    return
  fi
  local out rc
  out="$(bash "$path" "$scenario" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$path $scenario exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  if ! printf '%s\n' "$out" | grep -Fq "ok: $scenario " && ! printf '%s\n' "$out" | grep -Fq "PASS: $scenario "; then
    bad "$id" "$path $scenario printed no success line for $scenario"
    return
  fi
  ok "$id" "$desc — $path $scenario passed"
}

run_rust() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" fn="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
    bad "$id" "$file does not define $fn"
    return
  fi
  if ! not_ignored "$file" "$fn"; then
    bad "$id" "$file::$fn is #[ignore]d (an ignored test proves nothing)"
    return
  fi
  ok "$id" "$desc — $file::$fn is defined and un-ignored"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      harness) run_harness "$id" "$spec" "$desc" ;;
      rust) run_rust "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "arch_projects_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "arch_projects_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "arch_projects_acceptance_proof: $only ok"
else
  echo "arch_projects_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
