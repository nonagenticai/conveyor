#!/usr/bin/env bash
# conveyor — CODING-DRILL's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per project acceptance row in acceptance/programme/CODING-DRILL.toml. Each
# scenario asserts the named Rust test that proves the coding job/workspace capability's declared
# behaviour is defined and is not #[ignore]d. The Rust proofs themselves run in preflight.yml /
# ci-public; this harness never compiles, never touches the network or a database.
#
# The gate's record clauses (the project row stays active in tranche 14, its decision record is
# accepted) are snapshot facts discharged by CODING-DRILL-capability-gate, not behavioural
# scenarios; only the behavioural coding-job/workspace proofs are declared here.
#
# @verify=CODINGDRILL.1 a coding job carries the caller's tenant and verbatim body
# @verify=CODINGDRILL.2 a granted agent reaches coding through the broker
# @verify=CODINGDRILL.3 a coding job created from a run is recorded on the run
# @verify=CODINGDRILL.4 the coding create schema mirrors the coding contract
# @verify=CODINGDRILL.5 every workspace action dispatches to its coding route with the tenant
#
# Usage: bash scripts/ci/tests/coding_drill_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   harness  spec = <harness-script.sh>:<scenario-filter>  (runs the committed offline harness)
#   rust     spec = <rust-test-file>::<fn-name>            (asserts the test is defined, not ignored)
ROWS=(
  "CODINGDRILL.1|rust|crates/actions/tests/coding_jobs.rs::a_coding_job_carries_the_callers_tenant_and_verbatim_body|a coding job carries the caller's tenant and verbatim body"
  "CODINGDRILL.2|rust|crates/actions/tests/coding_jobs.rs::a_granted_agent_reaches_coding_through_the_broker|a granted agent reaches coding through the broker"
  "CODINGDRILL.3|rust|crates/actions/tests/coding_jobs.rs::a_coding_job_created_from_a_run_is_recorded_on_the_run|a coding job created from a run is recorded on the run"
  "CODINGDRILL.4|rust|crates/actions/tests/coding_jobs.rs::the_create_schema_mirrors_the_coding_contract|the coding create schema mirrors the coding contract"
  "CODINGDRILL.5|rust|crates/actions/tests/coding_workspaces.rs::every_workspace_action_dispatches_to_its_coding_route_with_the_tenant|every workspace action dispatches to its coding route with the tenant"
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
  local script="${spec%%:*}" scenario="${spec#*:}"
  local path="scripts/ci/tests/$script"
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
  if ! printf '%s\n' "$out" | awk -v id="$scenario" '
    /^[[:space:]]*(ok|PASS):/ {
      line = $0
      sub(/^[[:space:]]*(ok|PASS):[[:space:]]*/, "", line)
      if (line == id || index(line, id " ") == 1) found = 1
    }
    END { exit(found ? 0 : 1) }
  '; then
    bad "$id" "$path $scenario printed no success line for $scenario"
    return
  fi
  ok "$id" "$desc — $script $scenario passed"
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
  echo "coding_drill_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "coding_drill_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "coding_drill_acceptance_proof: $only ok"
else
  echo "coding_drill_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
