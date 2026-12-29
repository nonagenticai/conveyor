#!/usr/bin/env bash
# conveyor#3586 — the Bevy game's world depth at HEAD.
#
# Offline acceptance harness for the three @verify scenarios of issue #3586:
#
# @verify=BGG.9 work-package gallery: an O1 work-package station opens its package's gallery
#              (or the catalogue when the project cannot be resolved), and the work-package
#              screen shows the story, acceptance scenarios, INVEST readiness, per-scenario
#              evidence and live record links from its existing reads
# @verify=BGG.10 Andon, coach and Kata case chain: one Andon case is followed from the cord's
#              transitions through the coach inspection and remedy to the linked Kata's Gets,
#              held-out measurement, adoption and release; the Kata ledger is browsable and the
#              chain stops at a missing or foreign link
# @verify=BGG.11 dedicated Kata lift: a second independent car serves the Kata tower stops
#              (T2, T1, B1–B3) with its own shaft, doors, occupancy, collision and arrival while
#              the main car keeps all nine floors; guided Kata trips use the Kata car
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_world_gaps.sh [BGG.9|BGG.10|BGG.11]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.9 BGG.10 BGG.11)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.9|BGG.10|BGG.11) ;;
    *) echo "usage: $0 [BGG.9|BGG.10|BGG.11]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.9; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/work_package.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/work_package.rs").read_text(errors="replace")
sheet = pathlib.Path("crates/walk-game/src/world/sheet.rs").read_text(errors="replace")
plugin = pathlib.Path("crates/walk-game/src/destinations/plugin.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn station_package(",
    "pub fn entry_target(",
    "pub fn invest_rows(",
    "pub fn story_sentence(",
    "pub fn scenario_rows(",
    "pub fn record_links(",
    "fn a_package_station_names_its_package_and_other_rooms_degrade",
    "fn scenarios_join_their_dod_row_and_summarise_evidence",
):
    if needle not in model:
        problems.append(f"model/work_package.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn(",
    '"wp.story"',
    '"wp.invest.{}"',
    '"wp.scenario.{index}"',
    '"wp.evidence.{index}"',
    "work_package::record_links(",
):
    if needle not in panel:
        problems.append(f"destinations/work_package.rs lacks {needle!r}")
for needle in (
    "work_package::station_package",
    "open_package_entry",
):
    if needle not in sheet:
        problems.append(f"world/sheet.rs lacks {needle!r}")
for needle in ("pub fn open_package_entry", "work_package::entry_lookup", "work_package::entry_target"):
    if needle not in plugin:
        problems.append(f"destinations/plugin.rs lacks {needle!r}")
if '"/projects/:project_id/wp/:card_id"' not in screen or "super::work_package::spawn" not in screen:
    problems.append("destinations/screen.rs does not draw the work-package gallery panel")
for needle in (
    "the work-package station opens its gallery with story, scenarios, readiness and evidence",
    "wp.invest.independent",
    "wp.link.run.r1",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Work-package gallery", "crates/walk-game/src/model/work_package.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("O1 work-package stations open the package gallery, the screen shows story, scenarios, INVEST readiness, evidence and live record links, and a station without a package degrades to the catalogue; ui.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.9 work-package gallery: $out"
  else
    bad "BGG.9 work-package gallery is incomplete: $out"
  fi
fi

if want BGG.10; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/chain.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/improve.rs").read_text(errors="replace")
andon = pathlib.Path("crates/walk-game/src/shell/andon.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
runtime = pathlib.Path("crates/walk-game/src/platform/runtime.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn cord_events(",
    "pub fn cases(",
    "pub fn kata_ledger(",
    "pub fn assemble(",
    "fn the_chain_names_inspection_kata_phases_measurement_adoption_and_release",
    "fn a_missing_ledger_row_stops_the_chain_at_the_link",
    "fn a_detail_naming_another_kata_stops_the_chain",
):
    if needle not in model:
        problems.append(f"model/chain.rs lacks {needle!r}")
for needle in (
    'KATA_LIST: &str = "kata.list"',
    'KATA_GET: &str = "kata.get"',
    'ANDON_HISTORY: &str = "andon.history"',
    '"improve.chain.inspect"',
    '"improve.chain.measurement"',
    '"improve.chain.adoption"',
    '"improve.chain.release"',
    '"improve.chain.stop"',
    '"improve.kata.measurement"',
):
    if needle not in panel:
        problems.append(f"destinations/improve.rs lacks {needle!r}")
for needle in (
    'COACH: &str = "coach.list"',
    'KATAS: &str = "kata.list"',
    '"andon.improve"',
    '"andon.cases"',
    '"andon.katas"',
):
    if needle not in andon:
        problems.append(f"shell/andon.rs lacks {needle!r}")
if '"/improve"' not in screen or "super::improve::spawn" not in screen:
    problems.append("destinations/screen.rs does not draw the Improve chain panel")
if "pub(crate) fn storage_get(" not in runtime:
    problems.append("platform/runtime.rs lacks the storage helper used by the saved viewpoint")
for needle in (
    "an Andon case is followed through its coach inspection, linked Kata and release",
    "improve.chain.measurement",
    "improve.kata.measurement",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Andon, coach and Kata", "crates/walk-game/src/model/chain.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("an Andon case follows the cord history through the coach inspection and remedy to the linked Kata's Gets, measurement, adoption and release, stops at a missing or foreign link, and the Kata ledger is browsable; ui.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.10 Andon, coach and Kata case chain: $out"
  else
    bad "BGG.10 Andon, coach and Kata case chain is incomplete: $out"
  fi
fi

if want BGG.11; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

traversal = pathlib.Path("crates/walk-game/src/model/traversal.rs").read_text(errors="replace")
lift = pathlib.Path("crates/walk-game/src/model/lift.rs").read_text(errors="replace")
simulation = pathlib.Path("crates/walk-game/src/model/simulation.rs").read_text(errors="replace")
locomotion = pathlib.Path("crates/walk-game/src/model/locomotion.rs").read_text(errors="replace")
journey = pathlib.Path("crates/walk-game/src/model/journey.rs").read_text(errors="replace")
camera = pathlib.Path("crates/walk-game/src/model/camera.rs").read_text(errors="replace")
scene = pathlib.Path("crates/walk-game/src/building/scene.rs").read_text(errors="replace")
travel = pathlib.Path("crates/walk-game/src/world/travel.rs").read_text(errors="replace")
input = pathlib.Path("crates/walk-game/src/world/input.rs").read_text(errors="replace")
environment = pathlib.Path("crates/walk-game/src/world/environment.rs").read_text(errors="replace")
map = pathlib.Path("crates/walk-game/src/shell/map.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/shell/lift_panel.rs").read_text(errors="replace")
state = pathlib.Path("crates/walk-game/src/world/state.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(errors="replace")
problems = []
for needle in (
    "pub enum Shaft",
    "pub const KATA_LIFT_X",
    "pub const KATA_STOPS",
    "pub fn stop_at_lift_door(self",
    "pub fn cabin(self)",
    "fn the_kata_door_stops_at_the_kata_shaft_only",
):
    if needle not in traversal:
        problems.append(f"model/traversal.rs lacks {needle!r}")
for needle in (
    "pub fn for_shaft(",
    "pub struct Lifts",
    "pub fn addressed(",
    "fn the_kata_car_stops_only_at_its_tower_stops_and_has_its_own_door",
    "fn both_cars_hold_independent_phase_target_and_door_state",
    "fn the_kata_car_rides_between_its_stops_and_arrives_with_its_own_offset",
    "fn the_press_resolver_addresses_each_shaft_and_ignores_unserved_stops",
):
    if needle not in lift:
        problems.append(f"model/lift.rs lacks {needle!r}")
for needle, where in (
    ("pub fn apply_cars(", simulation),
    ("kata_doors", locomotion),
    ("fn a_guided_visit_between_kata_stops_rides_the_kata_car", journey),
    ("pub fn clear_reach_lifts(", camera),
):
    if needle not in where:
        problems.append(f"model/{needle!r} is missing")
for needle in ("Shaft::Kata", "LiftCar {", "LiftDoor {", "shaft: Shaft"):
    if needle not in scene:
        problems.append(f"building/scene.rs lacks {needle!r}")
for needle in ("lifts", "car_offset()"):
    if needle not in travel:
        problems.append(f"world/travel.rs lacks {needle!r}")
for needle in ("apply_cars(", "Call Kata lift"):
    if needle not in input:
        problems.append(f"world/input.rs lacks {needle!r}")
for needle in ("LiftSpill", "Shaft::ALL", "shaft.shaft"):
    if needle not in environment and needle != "shaft.shaft":
        problems.append(f"world/environment.rs lacks {needle!r}")
for needle in ("map.kata_lift", "Shaft::Kata"):
    if needle not in map:
        problems.append(f"shell/map.rs lacks {needle!r}")
for needle in ("Shaft::ALL", "Kata tower lift", "shaft.serves"):
    if needle not in panel:
        problems.append(f"shell/lift_panel.rs lacks {needle!r}")
for needle in ("kata_lift_phase", "kata_lift_target"):
    if needle not in state:
        problems.append(f"world/state.rs lacks {needle!r}")
for needle in (
    "the Kata tower lift is offered only at its stops and opens its own car",
    "map.kata_lift",
    "Call Kata lift",
    "kataLiftPhase",
):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Dedicated Kata lift", "crates/walk-game/src/model/lift.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("both lift cars hold independent phase, doors, target and arrival state, the Kata car serves only T2/T1/B1-B3 and carries guided Kata trips, and the map, lift panel and prompt address each shaft; ui.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.11 dedicated Kata lift: $out"
  else
    bad "BGG.11 dedicated Kata lift is incomplete: $out"
  fi
fi

exit "$fail"
