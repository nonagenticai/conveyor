#!/usr/bin/env bash
# conveyor — GEMBA-WALK's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per GEMBA-WALK acceptance row in acceptance/programme/GEMBA-WALK.toml. Each row
# binds to the committed offline proof that exercises the walk's declared behaviour: a committed
# harness run whole (exit 0 and its success marker), a committed check run and its success
# marker, a committed audit unittest run by its test method, or a named Rust test asserted
# defined and not #[ignore]d. The Rust proofs themselves run in preflight.yml / ci-public; this
# harness never compiles, never touches the network or a database.
#
# Not bound: scripts/ci/tests/walk_grounding.sh fails at HEAD (the frozen census carries actions
# the served-spec lock does not); its manifest check GEMBA-WALK-walk-grounding stays declared
# and red — no scenario claims that proof here.
#
# @verify=GEMBAWALK.1 the declared gate is discharged by an executable capability check
# @verify=GEMBAWALK.2 every closure output names its recorded gate and commit
# @verify=GEMBAWALK.3 the live status is closed only when P1 and P2 pass
# @verify=GEMBAWALK.4 the walk coverage instrument, the frozen census and the claims integrity gate pass
# @verify=GEMBAWALK.5 the walk-gate decision names the census and never vetoes the suite
# @verify=GEMBAWALK.6 the motivation skill edges and the recorded operator proof pass
# @verify=GEMBAWALK.7 the six gate clauses map to 55 named existing checks and tests
# @verify=GEMBAWALK.8 the content-bound gate evidence covers all 55 named checks and tests
# @verify=GEMBAWALK.9 the nine-floor building is consistent
# @verify=GEMBAWALK.10 stairs connect only adjacent floors
# @verify=GEMBAWALK.11 the walk-world replay is deterministic
# @verify=GEMBAWALK.12 fixed ticks follow elapsed time
# @verify=GEMBAWALK.13 the wasm boundary JSON round trip matches native
# @verify=GEMBAWALK.14 the game stairs follow canonical links and swept landings
# @verify=GEMBAWALK.15 every look asset matches its committed hash
# @verify=GEMBAWALK.16 a destructive command requires approval
#
# Usage: bash scripts/ci/tests/gemba_walk_acceptance_proof.sh [<scenario-id>]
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
  "GEMBAWALK.1|py|scripts/ci/tests/test_audit_gemba_walk.py::GembaWalkAcceptance.test_declared_gate_is_discharged_by_an_executable_capability_check|the declared gate is discharged by an executable capability check"
  "GEMBAWALK.2|py|scripts/ci/tests/test_audit_gemba_walk.py::GembaWalkAcceptance.test_every_closure_output_names_its_recorded_gate_and_commit|every closure output names its recorded gate and commit"
  "GEMBAWALK.3|py|scripts/ci/tests/test_audit_gemba_walk.py::GembaWalkAcceptance.test_live_status_is_closed_only_when_p1_and_p2_pass|the live status is closed only when P1 and P2 pass"
  "GEMBAWALK.4|cmd|ok: self-test reports 0 failing::bash scripts/ci/tests/walk_coverage.sh|the walk coverage instrument, the frozen census and the claims integrity gate pass"
  "GEMBAWALK.5|cmd|walk-gate decision: 20/20 passing::bash scripts/ci/tests/walk_gate_decision.sh|the walk-gate decision names the census and never vetoes the suite"
  "GEMBAWALK.6|cmd|gemba-walk motivation: all offline checks passed::bash scripts/ci/tests/gemba_walk_motivation.sh|the motivation skill edges and the recorded operator proof pass"
  "GEMBAWALK.7|cmd|6 clauses and 55 named checks/tests are mapped::python3 -I scripts/check-gemba-walk-gate.py --self-test|the six gate clauses map to 55 named existing checks and tests"
  "GEMBAWALK.8|cmd|covers all 55 named checks/tests::python3 -I scripts/check-gemba-walk-gate.py --check|the content-bound gate evidence covers all 55 named checks and tests"
  "GEMBAWALK.9|rust|crates/walk-world/tests/nine_floor.rs::building_is_consistent|the nine-floor building is consistent"
  "GEMBAWALK.10|rust|crates/walk-world/tests/nine_floor.rs::stairs_connect_only_adjacent_floors|stairs connect only adjacent floors"
  "GEMBAWALK.11|rust|crates/walk-world/tests/replay.rs::replay_is_deterministic|the walk-world replay is deterministic"
  "GEMBAWALK.12|rust|crates/walk-world/tests/clock.rs::fixed_ticks_follow_elapsed_time|fixed ticks follow elapsed time"
  "GEMBAWALK.13|rust|crates/walk-world/tests/wasm_boundary.rs::wasm_json_roundtrip_matches_native|the wasm boundary JSON round trip matches native"
  "GEMBAWALK.14|rust|crates/walk-game/tests/fixed_traversal.rs::game_stairs_follow_canonical_links_and_swept_landings|the game stairs follow canonical links and swept landings"
  "GEMBAWALK.15|rust|crates/walk-game/tests/look_assets.rs::every_output_matches_its_committed_hash|every look asset matches its committed hash"
  "GEMBAWALK.16|rust|crates/walk-world/tests/command.rs::destructive_requires_approval|a destructive command requires approval"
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
  echo "gemba_walk_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "gemba_walk_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "gemba_walk_acceptance_proof: $only ok"
else
  echo "gemba_walk_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
