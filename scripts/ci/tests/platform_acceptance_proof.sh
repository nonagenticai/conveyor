#!/usr/bin/env bash
# conveyor — PLATFORM's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per project acceptance row in acceptance/programme/PLATFORM.toml. Each scenario
# asserts the named Rust test that proves the standing platform gate's declared behaviour is
# defined and is not #[ignore]d. The Rust proofs themselves run in preflight.yml / ci-public;
# this harness never compiles, never touches the network or a database.
#
# @verify=PLATFORM.1 an existing project is chartered, approved by a distinct principal and baselined
# @verify=PLATFORM.2 an approved baseline is frozen and does not move when rows change
# @verify=PLATFORM.3 a project baseline change cannot self-approve
# @verify=PLATFORM.4 a rework verdict reopens a closed project exactly once
# @verify=PLATFORM.5 a closed project without the rework verdict is refused
# @verify=PLATFORM.6 an archived project is not reopenable
# @verify=PLATFORM.7 reopening a project requires a reason and a decision reference
#
# Usage: bash scripts/ci/tests/platform_acceptance_proof.sh [<scenario-id>]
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
  "PLATFORM.1|rust|crates/actions/tests/rework_path.rs::an_existing_project_is_chartered_then_baselined|an existing project is chartered, approved by a distinct principal and baselined"
  "PLATFORM.2|rust|crates/actions/tests/plan_spine.rs::a_baseline_does_not_move_when_rows_change|an approved baseline is frozen and does not move when rows change"
  "PLATFORM.3|rust|crates/actions/tests/plan_spine.rs::a_project_baseline_change_cannot_self_approve|a project baseline change cannot self-approve"
  "PLATFORM.4|rust|crates/actions/tests/rework_path.rs::a_rework_verdict_reopens_a_closed_project_exactly_once|a rework verdict reopens a closed project exactly once"
  "PLATFORM.5|rust|crates/actions/tests/rework_path.rs::a_closed_project_without_the_rework_verdict_is_refused|a closed project without the rework verdict is refused"
  "PLATFORM.6|rust|crates/actions/tests/rework_path.rs::an_archived_project_is_not_reopenable|an archived project is not reopenable"
  "PLATFORM.7|rust|crates/actions/tests/rework_path.rs::the_reason_and_decision_reference_are_required|reopening a project requires a reason and a decision reference"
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
  echo "platform_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "platform_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "platform_acceptance_proof: $only ok"
else
  echo "platform_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
