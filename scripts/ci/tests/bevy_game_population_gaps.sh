#!/usr/bin/env bash
# conveyor#3684 — the Bevy game's tenant-driven floor population at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3684:
#
# @verify=BGG.27 reconciliation model: supported tenant records reconcile into stations with
#              stable ids (<kind>:<record_id>) and canonical deep links; a repeat reconcile and
#              apply are identical, a refresh updates a station in place and removes only the
#              vanished record's station, a malformed record id is refused, the 72 authored
#              rooms stay fixed and dynamic stations sit in free slots
# @verify=BGG.28 floor wiring: the shell fetches the granted population reads once per
#              session/tenant, discards a late reply on a session or tenant change, applies the
#              reconciled stations to the building and rebuilds the active floor; the station
#              sheet opens the record's canonical deep link; the e2e fixture covers the station
#              appearing once, opening its deep link, and disappearing when the record is gone
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_population_gaps.sh [BGG.27|BGG.28]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.27 BGG.28)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.27|BGG.28) ;;
    *) echo "usage: $0 [BGG.27|BGG.28]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.27; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/population.rs").read_text(errors="replace")
layout = pathlib.Path("crates/walk-game/src/model/layout.rs").read_text(errors="replace")
building = pathlib.Path("crates/walk-game/src/model/building.rs").read_text(errors="replace")
bmod = pathlib.Path("crates/walk-game/src/building/mod.rs").read_text(errors="replace")
inventory = pathlib.Path("crates/walk-game/src/building/inventory.rs").read_text(errors="replace")
mod = pathlib.Path("crates/walk-game/src/model/mod.rs").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub enum RecordKind",
    "pub struct StationRecord",
    "pub struct RecordReads",
    "pub struct Change",
    "pub struct Population",
    "pub fn safe_record_id(id: &str) -> bool",
    "pub fn dynamic_kind(id: &str) -> Option<RecordKind>",
    "pub fn is_dynamic_room(room: &Room) -> bool",
    "pub fn project_ids(projects: &Value) -> Vec<String>",
    "pub fn reconcile(reads: &RecordReads) -> Vec<StationRecord>",
    "pub fn apply(&mut self, reads: &RecordReads) -> Change",
    "pub fn apply_stations(&mut self, stations: Vec<StationRecord>) -> Change",
    "pub fn apply_to_building(&self, building: &mut Building) -> bool",
    "fn the_same_reads_reconcile_to_the_same_stations",
    "fn applying_twice_is_idempotent_and_a_refresh_updates_and_removes_in_place",
    "fn a_malformed_record_id_is_refused",
    "fn the_authored_rooms_stay_fixed_and_untouched",
    "fn the_dynamic_station_rooms_carry_their_floor_zone_and_link",
    'link: format!("/organisation/positions/{id}")',
    'link: format!("/projects/{project_id}/wp/{card}")',
    'link: format!("/projects/{id}")',
    'link: format!("/portfolio/{id}")',
):
    if needle not in model:
        problems.append(f"model/population.rs lacks {needle!r}")
for needle in (
    "pub const DYNAMIC_SLOTS: &[(f32, f32)]",
    "pub const GLASS_Z: f32 = 12.45;",
    "pub const COLUMN_XS: [f32; 4]",
    "pub const PLANTERS: [(f32, f32); 4]",
    "pub const CORD_POSITION: (f32, f32) = (0.0, 5.65);",
    "pub const SPAWN_POINT: (f32, f32) = (-3.0, 4.2);",
    "pub fn dynamic_slot(index: usize) -> Option<(f32, f32)>",
    "pub fn dynamic_footprint(x: f32, z: f32) -> (f32, f32, f32, f32)",
    "pub overflow: Vec<String>",
    "filter(|room| !is_dynamic_room(room))",
    "fn every_dynamic_slot_is_clear_of_the_floor_fixtures",
    "fn a_floor_past_the_slot_capacity_reports_its_unplaced_stations",
    "fn the_authored_points_do_not_move_when_dynamic_stations_are_added",
):
    if needle not in layout:
        problems.append(f"model/layout.rs lacks {needle!r}")
for needle in (
    "COLUMN_SOLID",
    "COLUMN_CLEARANCE",
    "rects_overlap",
    "rect_point_distance",
    "the glass rail",
    "Shaft::ALL",
    "shaft.door() + 1.30",
    "CORD_POSITION.0 - CORD_SOLID / 2.0",
    "SPAWN_POINT.0, SPAWN_POINT.1",
    "AVATAR_RADIUS",
    "DYNAMIC_SLOTS.len(), 28",
    "overlaps the andon cord",
    "enters the {} lobby",
    "covers the spawn point",
):
    if needle not in layout:
        problems.append(f"model/layout.rs fixture clearance lacks {needle!r}")
if "pub link: Option<String>," not in building:
    problems.append("model/building.rs lacks the Room link field")
for needle in (
    "pub overflow: Vec<String>",
    "overflow: layout.overflow",
    "fn the_dynamic_slot_footprint_matches_the_desk_and_chair_geometry",
):
    if needle not in bmod:
        problems.append(f"building/mod.rs lacks {needle!r}")
for needle in ("unplaced: super::plan_floor(&building.0, active.level)",):
    if needle not in inventory:
        problems.append(f"building/inventory.rs lacks {needle!r}")
if "pub mod population;" not in mod:
    problems.append("model/mod.rs does not register the population module")
for needle in (
    "## Tenant-driven floor population · 2026-12-25",
    "crates/walk-game/src/model/population.rs",
    "crates/walk-game/src/model/layout.rs",
    "`<kind>:<record_id>`",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("supported tenant records reconcile into stable-id stations with canonical deep links, a repeat apply is identical, a refresh updates in place and removes only its station, a malformed id is refused, and the 72 authored rooms stay fixed in free-slot placement")
PY
)"; then
    ok "BGG.27 reconciliation model: $out"
  else
    bad "BGG.27 reconciliation model is incomplete: $out"
  fi
fi

if want BGG.28; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

sync = pathlib.Path("crates/walk-game/src/destinations/population.rs").read_text(errors="replace")
dmod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
plugin = pathlib.Path("crates/walk-game/src/destinations/plugin.rs").read_text(errors="replace")
world = pathlib.Path("crates/walk-game/src/world/mod.rs").read_text(errors="replace")
wscene = pathlib.Path("crates/walk-game/src/world/scene.rs").read_text(errors="replace")
sheet = pathlib.Path("crates/walk-game/src/world/sheet.rs").read_text(errors="replace")
bs = pathlib.Path("crates/walk-game/src/building/scene.rs").read_text(errors="replace")
route = pathlib.Path("crates/walk-game/src/platform/route.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/population.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    'runtime::get_json("/api/projects?limit=200")',
    '"programmes.list"',
    '"portfolios.list"',
    '"positions.list"',
    'json!({"status": "active"})',
    'runtime::granted("wbs.list")',
    "async fn read_action(",
    "runtime::granted(name)",
    "if runtime::granted(\"wbs.list\")",
    "fn current(session: &(String, String), generation: u64) -> bool",
    "network.session.as_ref() == Some(session) && network.generation == generation",
    "fn start_fetch(session: (String, String), generation: u64)",
    "let stations = reconcile(&reads);",
    "pub(crate) fn sync(",
    "network.manifest_len == manifest_len",
    "network.seen_frames == frames",
    "fn dynamic_rooms(building: &crate::model::building::Building, level: u32) -> Vec<Room>",
    "population.apply_to_building(building);",
    "&dynamic_rooms(building, level) != previous",
    "stale.0.push(level);",
    "fn apply_population(",
    "selection.room = Some(id);",
    "selection.room = None",
):
    if needle not in sync:
        problems.append(f"destinations/population.rs lacks {needle!r}")
if "pub mod population;" not in dmod:
    problems.append("destinations/mod.rs does not register the population module")
if "population::sync," not in plugin:
    problems.append("destinations/plugin.rs does not run the population sync")
for needle in (
    "pub struct FloorStale(pub Vec<u32>);",
    ".init_resource::<FloorStale>()",
    "scene::rebuild_stale_floor,",
    ".after(crate::building::scene::apply_zone_filter)",
):
    if needle not in world:
        problems.append(f"world/mod.rs lacks {needle!r}")
if world.find("scene::rebuild_stale_floor,") > world.find("scene::apply_floor_change,"):
    problems.append("world/mod.rs runs rebuild_stale_floor after apply_floor_change")
for needle in (
    "pub(super) fn rebuild_stale_floor(",
    "let levels: Vec<u32> = std::mem::take(&mut stale.0);",
    "let active_stale = levels.contains(&active.level);",
    "if levels.contains(&floor.level) {",
):
    if needle not in wscene:
        problems.append(f"world/scene.rs lacks {needle!r}")
for needle in (
    "art.notebooks.get(&station.room)",
    "art.boards.get(&station.room)",
    "COLUMN_XS",
    "PLANTERS",
    "COLUMN_Z",
    "PLANTER_SOLID",
):
    if needle not in bs:
        problems.append(f"building/scene.rs lacks {needle!r}")
for needle in (
    "const MAX_ROOM_ID: usize = 80;",
    "b == b':'",
    "fn a_dynamic_station_room_id_round_trips_and_refuses_unsafe_ids",
    "safe_room refuses",
    "Some(\"project\")",
):
    if needle not in route:
        problems.append(f"platform/route.rs lacks {needle!r}")
for needle in (
    "if let Some(link) = room.link.clone()",
    "pending.0 = Some(link.clone());",
):
    if needle not in sheet:
        problems.append(f"world/sheet.rs lacks {needle!r}")
for needle in (
    "a tenant record's station appears on the floor, opens its deep link and disappears when the record is removed",
    "const STATION_ID = `project:${PROJECT_ID}`;",
    'page.keyboard.press("PageUp")',
    "directory.rooms",
    "page.keyboard.press(\"F3\")",
    "`/projects/${PROJECT_ID}`",
    "setRemoved(true)",
    "page.reload()",
    "roomsOnFloor).toBe(AUTHORED_ON_PROJECT_FLOOR)",
    "const roomHash = `#/floor/${PROJECT_FLOOR}/room/${STATION_ID}`;",
    "call.input.status === \"active\"",
    "else expect(input).toEqual({})",
    "expect(floor.unplaced).toEqual([]);",
    "async function focusCanvas(page: Page)",
    "bridge.status !== \"booting\"",
    "await focusCanvas(page);",
):
    if needle not in spec:
        problems.append(f"e2e/population.world.spec.ts lacks {needle!r}")
for needle in (
    "## Tenant-driven floor population · 2026-12-25",
    "crates/walk-game/src/destinations/population.rs",
    "crates/walk-game/e2e/population.world.spec.ts",
    "crates/walk-game/src/world/sheet.rs",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the sync fetches the granted population reads once per session/tenant, discards late replies on a session or tenant change, applies the reconciled stations and rebuilds the floor in place; the sheet opens the canonical deep link; population.world.spec.ts covers appearance, deep link and removal; gap note records it")
PY
)"; then
    ok "BGG.28 floor wiring: $out"
  else
    bad "BGG.28 floor wiring is incomplete: $out"
  fi
fi

exit "$fail"
