#!/usr/bin/env bash
# conveyor — DESIGN-PUBLISH's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per project acceptance row in acceptance/programme/DESIGN-PUBLISH.toml. Each
# scenario asserts the named Rust test that proves the declared closure gate's behaviour is
# defined and is not #[ignore]d. The Rust proofs themselves run in preflight.yml / ci-public;
# this harness never compiles, never touches the network or a database.
#
# @verify=DESIGNPUBLISH.1 every declared output published lets a project close
# @verify=DESIGNPUBLISH.2 an unpublished expected output blocks close
# @verify=DESIGNPUBLISH.3 a missing closure review blocks close
# @verify=DESIGNPUBLISH.4 a programme project closes through the one closure gate
# @verify=DESIGNPUBLISH.5 a rule-only approved closure gate is superseded by a distinct approver
# @verify=DESIGNPUBLISH.6 a human decision on the superseding closure gate closes the project
#
# Usage: bash scripts/ci/tests/design_publish_acceptance_proof.sh [<scenario-id>]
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
  "DESIGNPUBLISH.1|rust|crates/actions/tests/closure_gate.rs::all_outputs_published_close_proceeds|every declared output published lets a project close"
  "DESIGNPUBLISH.2|rust|crates/actions/tests/closure_gate.rs::an_expected_output_blocks_close|an unpublished expected output blocks close"
  "DESIGNPUBLISH.3|rust|crates/actions/tests/closure_gate.rs::a_missing_closure_review_blocks_close|a missing closure review blocks close"
  "DESIGNPUBLISH.4|rust|crates/actions/tests/programme_close.rs::a_programme_project_closes_through_the_one_gate|a programme project closes through the one closure gate"
  "DESIGNPUBLISH.5|rust|crates/actions/tests/close_gate.rs::a_rule_only_approved_closure_gate_is_superseded|a rule-only approved closure gate is superseded by a distinct approver"
  "DESIGNPUBLISH.6|rust|crates/actions/tests/close_gate.rs::a_human_decision_on_the_superseding_gate_closes|a human decision on the superseding closure gate closes the project"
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
  echo "design_publish_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "design_publish_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "design_publish_acceptance_proof: $only ok"
else
  echo "design_publish_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
