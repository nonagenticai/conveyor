#!/usr/bin/env bash
# conveyor — SPEC-V2's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per SPEC-V2 acceptance row in acceptance/programme/SPEC-V2.toml. Each row binds
# to the committed offline proof that exercises the project's declared behaviour: a committed
# check that runs and must exit 0 with its success marker, a committed audit unittest run by
# its test class, or a named Rust test asserted defined and not #[ignore]d. The Rust proof
# itself runs in preflight.yml / ci-public; this harness never compiles, never touches the
# network or a database.
#
# @verify=SPEC-V2.1 the declared gate is discharged by an executable capability check
# @verify=SPEC-V2.2 every closure output names its real gate and commit
# @verify=SPEC-V2.3 the live status matches the measured delivery: closed only when P1 and P2 pass; otherwise active with gaps
# @verify=SPEC-V2.4 a missing closure review blocks close
# @verify=SPEC-V2.5 an unpublished expected output blocks close
# @verify=SPEC-V2.6 every declared output published lets a project close
# @verify=SPEC-V2.7 a draft, deleted or foreign output does not count toward close
# @verify=SPEC-V2.8 the p0 class without the tranche review is refused
# @verify=SPEC-V2.9 a close appends one project updated event
# @verify=SPEC-V2.10 a project closed with a human closure decision
# @verify=SPEC-V2.11 a programme project closes through the one gate
# @verify=SPEC-V2.12 close refuses without a closure gate
# @verify=SPEC-V2.13 close refuses a pending closure
# @verify=SPEC-V2.14 a human decision on the superseding gate closes
# @verify=SPEC-V2.15 a project closes only after the closure gate
#
# Usage: bash scripts/ci/tests/spec_v2_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   cmd  spec = <success-marker>::<command>   (runs the committed offline check)
#   py   spec = <file>::<Class[.method]>       (runs the committed audit unittest)
#   rust spec = <file>::<fn>                   (asserts the test is defined, not #[ignore]d)
ROWS=(
  "SPEC-V2.1|py|scripts/ci/tests/test_audit_spec_v2.py::DeclaredGateTests|the declared gate is discharged by an executable capability check"
  "SPEC-V2.2|py|scripts/ci/tests/test_audit_spec_v2.py::OutputProvenanceTests|every closure output names its real gate and commit"
  "SPEC-V2.3|py|scripts/ci/tests/test_audit_spec_v2.py::StatusTruthTests|the live status matches the measured delivery: closed only when P1 and P2 pass; otherwise active with gaps"
  "SPEC-V2.4|rust|crates/actions/tests/closure_gate.rs::a_missing_closure_review_blocks_close|a missing closure review blocks close"
  "SPEC-V2.5|rust|crates/actions/tests/closure_gate.rs::an_expected_output_blocks_close|an unpublished expected output blocks close"
  "SPEC-V2.6|rust|crates/actions/tests/closure_gate.rs::all_outputs_published_close_proceeds|every declared output published lets a project close"
  "SPEC-V2.7|rust|crates/actions/tests/closure_gate.rs::a_draft_deleted_or_foreign_output_does_not_count|a draft, deleted or foreign output does not count toward close"
  "SPEC-V2.8|rust|crates/actions/tests/closure_gate.rs::the_p0_class_without_the_tranche_review_is_refused|the p0 class without the tranche review is refused"
  "SPEC-V2.9|rust|crates/actions/tests/closure_gate.rs::a_close_appends_one_project_updated_event|a close appends one project updated event"
  "SPEC-V2.10|rust|crates/actions/tests/closure_evidence.rs::gemba_walk_closed_with_a_human_closure_decision|a project closed with a human closure decision"
  "SPEC-V2.11|rust|crates/actions/tests/programme_close.rs::a_programme_project_closes_through_the_one_gate|a programme project closes through the one gate"
  "SPEC-V2.12|rust|crates/actions/tests/programme_close.rs::close_refuses_without_a_closure_gate|close refuses without a closure gate"
  "SPEC-V2.13|rust|crates/actions/tests/programme_close.rs::close_refuses_a_pending_closure|close refuses a pending closure"
  "SPEC-V2.14|rust|crates/actions/tests/close_gate.rs::a_human_decision_on_the_superseding_gate_closes|a human decision on the superseding gate closes"
  "SPEC-V2.15|rust|crates/api/tests/pm_close_gate.rs::a_project_closes_only_after_the_closure_gate|a project closes only after the closure gate"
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

run_cmd() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local marker="${spec%%::*}" command="${spec#*::}"
  local out rc
  out="$(bash -c "$command" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$command exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  if ! printf '%s\n' "$out" | grep -Fq "$marker"; then
    bad "$id" "$command printed no '$marker'"
    return
  fi
  ok "$id" "$desc — $command passed"
}

run_py() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" ref="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  if ! grep -Fq "@verify=$id" "$file"; then
    bad "$id" "$file carries no @verify=$id"
    return
  fi
  local out rc
  out="$(python3 -I "$file" "$ref" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$file $ref exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$ref passed"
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
      cmd) run_cmd "$id" "$spec" "$desc" ;;
      py) run_py "$id" "$spec" "$desc" ;;
      rust) run_rust "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "spec_v2_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "spec_v2_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "spec_v2_acceptance_proof: $only ok"
else
  echo "spec_v2_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
