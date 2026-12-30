#!/usr/bin/env bash
# conveyor — REMED's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per REMED acceptance row in acceptance/programme/REMED.toml, one per work package
# WP0-WP10 of owner decision OD-49. Each row binds to the committed offline proof that exercises
# that work package's delivered behaviour: a committed offline harness run with its scenario
# filter, a committed unittest run by its test method, or a committed check run and its success
# marker. Offline: no network, no clock, no database, no compile.
#
# @verify=REMED.1 WP0 — a branch ref parses to its level, a task branch parses as kind task and an unknown shape is refused
# @verify=REMED.2 WP1 — one PR per work package; a second PR or a task-owned PR/branch is refused
# @verify=REMED.3 WP2 — one conveyor project projects to one board with the required fields and lineage states
# @verify=REMED.4 WP3 — the anchor title carries the tranche, project, work-package name and wp8
# @verify=REMED.5 WP4 — the merge-queue ruleset gate requires HEADGREEN/build-1 and fails closed
# @verify=REMED.6 WP5 — a work package is Ready only when it has no unaccepted needs prerequisite
# @verify=REMED.7 WP6 — REMED is a traced tranche 0 project under C-04 with 11 deterministic work packages
# @verify=REMED.8 WP7 — the owner-direction note records the direction, the proposed project CLAUDE-SETUP and the WBS skeleton
# @verify=REMED.9 WP8 — seed/programme.json carries the 86 A3 projects at the A3 tranches and the typed needs edges
# @verify=REMED.10 WP9 — verify-project resolves the evidence root past the design-pack pages and refuses a scenario-run receipt missing source_sha/scenario_files or with a changed scenario file
# @verify=REMED.11 WP10 — the CODET-8 re-audit keys are literal @verify tags on the keybind_gap_coding_toolkit tests
#
# Usage: bash scripts/ci/tests/remed_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   harness spec = scripts/ci/tests/<script>.sh:<filter>  (runs the committed offline harness with its filter)
#   cmd     spec = <success-marker>::<command> (runs the committed offline check)
#   py      spec = <file>::<Class[.method]>     (runs the committed unittest by its selector)
ROWS=(
  "REMED.1|harness|scripts/ci/tests/branch_model.sh:BM.1|WP0 — a branch ref parses to its level, a task branch parses as kind task and an unknown shape is refused"
  "REMED.2|harness|scripts/ci/tests/work_package_lineage.sh:WPPR.3|WP1 — one PR per work package; a second PR or a task-owned PR/branch is refused"
  "REMED.3|harness|scripts/ci/tests/project_board.sh:PB.1|WP2 — one conveyor project projects to one board with the required fields and lineage states"
  "REMED.4|harness|scripts/ci/tests/wp_titles.sh:WPT.1|WP3 — the anchor title carries the tranche, project, work-package name and wp8"
  "REMED.5|py|scripts/ci/tests/test_queue_sweep.py::SelectSuperseded.test_ruleset_gate_requires_headgreen_build_1_and_fails_closed|WP4 — the merge-queue ruleset gate requires HEADGREEN/build-1 and fails closed"
  "REMED.6|cmd|ok: programme-plan Ready::python3 -I scripts/ci/tests/programme_plan_ready.py|WP5 — a work package is Ready only when it has no unaccepted needs prerequisite"
  "REMED.7|harness|scripts/ci/tests/owner_decisions_record.sh:ODREC.6|WP6 — REMED is a traced tranche 0 project under C-04 with 11 deterministic work packages"
  "REMED.8|cmd|ok: P1.1::python3 -I scripts/ci/tests/test_claude_code_setup_docs.py P1.1|WP7 — the owner-direction note records the direction, the proposed project CLAUDE-SETUP and the WBS skeleton"
  "REMED.9|harness|scripts/ci/tests/seed_rebaseline.sh:A3SEED.1|WP8 — seed/programme.json carries the 86 A3 projects at the A3 tranches and the typed needs edges"
  "REMED.10|harness|scripts/ci/tests/wave2_acceptance_truth.sh:W2BEH.4|WP9 — verify-project resolves the evidence root past the design-pack pages and refuses a scenario-run receipt missing source_sha/scenario_files or with a changed scenario file"
  "REMED.11|cmd|ok: CODET.8 literal tag::grep -qF '@verify=CODET.8' crates/actions/tests/keybind_gap_coding_toolkit.rs && echo 'ok: CODET.8 literal tag on the keybind_gap_coding_toolkit test'|WP10 — the CODET-8 key is a literal @verify tag on the keybind_gap_coding_toolkit test"
)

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
  if ! printf '%s\n' "$out" | grep -Fq "ok: $scenario" && ! printf '%s\n' "$out" | grep -Fq "PASS: $scenario"; then
    bad "$id" "$path $scenario printed no success line for $scenario"
    return
  fi
  ok "$id" "$desc — $path $scenario passed"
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
  local out rc
  out="$(python3 -I "$file" "$ref" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$file $ref exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$ref passed"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      harness) run_harness "$id" "$spec" "$desc" ;;
      cmd) run_cmd "$id" "$spec" "$desc" ;;
      py) run_py "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "remed_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "remed_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "remed_acceptance_proof: $only ok"
else
  echo "remed_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
