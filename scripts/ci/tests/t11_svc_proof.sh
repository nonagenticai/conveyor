#!/usr/bin/env bash
# T11 (#4332) — Metrics and metering (AS-20): the behavioural @verify scenarios of the AS-20
# output and of each T11 baseline requirement, each bound to the Rust test that proves it.
#
# svc-20.1..svc-20.4 are the AS-20 output's scenarios; con-05, con-06, con-07, rq-03, rq-09,
# rq-10, rq-13 and rq-14 are the requirement scenarios, each bound to the test that carries the
# requirement's in-source @verify tag (T11-CON05.1, T11-RQ09.46, …). rq-08 is deliberately
# absent: recording usage for the `laya` judge is not built (see #4065).
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d (or,
# where no single test fn carries the whole scenario, that the file defines at least one
# un-ignored #[test]/#[tokio::test] fn); the AS-20 scenarios also require AS-20 to still declare
# them, and the requirement scenarios require the in-source @verify tag to still be present. The
# Rust proofs themselves run in preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t11_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the T11 manifest's [[scenario]] commands pass
#   (crates/actions/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

AS_DOC="docs/plans/architecture/services/AS-20-metrics-and-metering.md"

ROWS=(
  "svc-20.1|crates/actions/tests/metrics.rs|flow_recomputes_and_knowledge_rates_are_null_without_rows|a flow metric recomputes from rows"
  "svc-20.2|crates/actions/tests/metrics.rs|a_threshold_update_without_measured_evidence_is_refused|a threshold change without measured evidence is refused"
  "svc-20.3|crates/actions/tests/metrics.rs|reconciliation_is_exact_or_opens_an_incident|a billing mismatch opens an incident"
  "svc-20.4|crates/store/tests/metrics_.rs||a usage read is tenant-scoped"
)

# The requirement scenarios: each is the test that carries the requirement's in-source @verify
# tag, so removing or renaming the test (or dropping its tag) fails the harness.
REQ_ROWS=(
  "con-05|crates/api/tests/platform_provisioning.rs|super_admin_only_and_the_create_sequence_writes_the_local_rows|@verify=T11-CON05.1|tenant provisioning stays with the estate automation"
  "con-06|crates/actions/tests/framework_targets.rs|the_large_solution_level_stays_excluded|@verify=T11-CON06.1|the large-solution level stays excluded"
  "con-07|crates/actions/tests/metrics.rs|reconciliation_reads_billing_through_its_service_and_holds_no_database_link|@verify=T11-CON07.1|billing is read through its service, holding no database link"
  "rq-03|crates/actions/tests/benefit_lifecycle.rs|a_benefit_profile_without_any_one_of_the_six_field_groups_is_refused|@verify=T11-RQ03.1|a benefit without one of the six field groups is refused"
  "rq-09|crates/actions/tests/c1.rs|a_case_edited_and_restored_during_a_run_measures_nothing|@verify=T11-RQ09.46|a case edited and restored during a run measures nothing"
  "rq-10|crates/actions/tests/metrics.rs|a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold|@verify=T11-RQ10.1|a level moves only when the evidence crosses the recorded threshold"
  "rq-13|crates/actions/tests/campaign_join.rs|campaign_model_cost_rolls_up_to_its_project_and_programme_and_nowhere_else|@verify=T11-RQ13.1|a campaign model's cost rolls up to its project and programme"
  "rq-14|crates/store/tests/rls_domain.rs|every_table_forces_tenant_row_level_security_or_is_listed_as_platform_data|@verify=T11-RQ14.4|every tenant table forces RLS or is listed as platform data"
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

file_has_live_test() { # <file>: exit 0 when the file defines at least one non-ignored Rust test
  python3 -I - "$1" <<'PY'
import importlib.util, re, sys
from pathlib import Path
path = sys.argv[1]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
attr = re.compile(r"#\[\s*(?:tokio::)?test\b[^\]]*\]")
fn = re.compile(r"\b(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(")
live = []
for match in attr.finditer(source):
    tail = source[match.end():]
    found = fn.search(tail)
    if not found:
        continue
    if attr.search(tail[: found.start()]):
        continue
    name = found.group(1)
    if not module.rust_test_ignored(source, name):
        live.append(name)
if not live:
    raise SystemExit(1)
PY
}

run_scenario() { # <id> <file> <fn> <description>
  local id="$1" file="$2" fn="$3" desc="$4"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  if [ -n "$fn" ]; then
    if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
      bad "$id — $file does not define $fn"
      return
    fi
    if ! not_ignored "$file" "$fn"; then
      bad "$id — $file::$fn is #[ignore]d (an ignored test proves nothing)"
      return
    fi
  else
    if ! file_has_live_test "$file"; then
      bad "$id — $file defines no un-ignored #[test]/#[tokio::test] fn"
      return
    fi
  fi
  if ! grep -Fq "@verify=$id" "$AS_DOC"; then
    bad "$id — $AS_DOC carries no @verify=$id"
    return
  fi
  if [ -n "$fn" ]; then
    ok "$id $desc — $file::$fn is defined and un-ignored"
  else
    ok "$id $desc — $file defines un-ignored tests"
  fi
  echo "ok: $id"
}

run_req_scenario() { # <id> <file> <fn> <tag> <description>
  local id="$1" file="$2" fn="$3" tag="$4" desc="$5"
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
  if ! grep -Fq "$tag" "$file"; then
    bad "$id — $file carries no $tag"
    return
  fi
  ok "$id $desc — $file::$fn is defined, un-ignored and tagged $tag"
  echo "ok: $id"
}

matched=0
total=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fn desc <<<"$row"
  ref="$file"
  [ -n "$fn" ] && ref="$file::$fn"
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$ref" ]; then
    matched=1
    total=$((total + 1))
    run_scenario "$id" "$file" "$fn" "$desc"
  fi
done
for row in "${REQ_ROWS[@]}"; do
  IFS='|' read -r id file fn tag desc <<<"$row"
  ref="$file::$fn"
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$ref" ]; then
    matched=1
    total=$((total + 1))
    run_req_scenario "$id" "$file" "$fn" "$tag" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "t11_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t11_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t11_svc_proof: $only ok"
else
  echo "t11_svc_proof: all $total scenarios ok"
fi
