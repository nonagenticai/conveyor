#!/usr/bin/env bash
# T3 (#4328) — the PM job acceptance scenarios T3.1-T3.3 and the AS-08 scenarios svc-08.1-svc-08.4
#
# @verify=T3.1 — the declared gate is discharged by an executable capability check
# @verify=T3.2 — every closure output names its real gate and commit
# @verify=T3.3 — the live status is corrected to the measured state
# @verify=svc-08.1 — a project row and a linked charter artefact
# @verify=svc-08.2 — the PM gate refuses without its proof
# @verify=svc-08.3 — a unit proof needs its certificate; the baseline is unchanged
# @verify=svc-08.4 — closure with an open item is refused 409 closure_open_items_present
#
# Offline: asserts each named Rust test is defined and not #[ignore]d and that the design
# declares the scenario; runs the named offline shell harness or audit unittest and requires
# exit 0. The Rust proofs themselves run in preflight.yml / ci-public; this harness never
# compiles.
#
# Usage: bash scripts/ci/tests/t3_pm_job_proof.sh [<scenario-id>|<file>::<ref>]
#   <scenario-id> or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "T3.1|py|scripts/ci/tests/test_audit_t3.py|DeclaredGateTests|scripts/ci/tests/test_audit_t3.py|the declared gate is discharged by an executable capability check"
  "T3.2|py|scripts/ci/tests/test_audit_t3.py|OutputProvenanceTests|scripts/ci/tests/test_audit_t3.py|every closure output names its real gate and commit"
  "T3.3|py|scripts/ci/tests/test_audit_t3.py|StatusTruthTests|scripts/ci/tests/test_audit_t3.py|the live status is corrected to the measured state"
  "svc-08.1|rust|crates/actions/tests/project_types.rs|each_spec_project_type_creates_with_phases_and_gates|docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md|a project row and a linked charter artefact"
  "svc-08.2|rust|crates/actions/tests/pm_gate_proof.rs|a_required_kind_is_refused_without_it_and_accepted_with_it|docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md|the PM gate refuses without its proof"
  "svc-08.3|rust|crates/actions/tests/pm_gate_unit_proof.rs|required_unit_needs_certificate|docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md|a unit proof needs its certificate; the baseline is unchanged"
  "svc-08.4|rust|crates/actions/tests/programme_close.rs|close_refuses_open_item|docs/plans/architecture/services/AS-08-project-lifecycle-and-pm.md|closure with an open item is refused 409 closure_open_items_present"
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
  echo "t3_pm_job_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t3_pm_job_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t3_pm_job_proof: $only ok"
else
  echo "t3_pm_job_proof: all ${#ROWS[@]} scenarios ok"
fi
