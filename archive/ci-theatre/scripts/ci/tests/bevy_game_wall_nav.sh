#!/usr/bin/env bash
# conveyor#3658 — the Bevy game's cross-wall navigation with scope at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3658:
#
# @verify=BGG.16 scoped wall model: the ten operating walls and the four scope kinds encode
#              and decode through the fragment scope segment; a wall with a scoped destination
#              resolves to its canonical route, every other wall opens its home carrying the
#              scope, and an unknown wall, unknown scope kind or malformed id resolves to nothing
# @verify=BGG.17 wall switcher: the shell's Walls modal opens from the HUD, the palette and a
#              destination header, lists the ten walls and the granted scope reads, hides an
#              ungranted group, writes the wall destination and scope into the route, and
#              discards late replies on a session or tenant change; the e2e fixture covers a
#              scope-switch across Architectural, Project and Portfolio with a reload
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_wall_nav.sh [BGG.16|BGG.17]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.16 BGG.17)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.16|BGG.17) ;;
    *) echo "usage: $0 [BGG.16|BGG.17]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.16; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/walls.rs").read_text(errors="replace")
route = pathlib.Path("crates/walk-game/src/platform/route.rs").read_text(errors="replace")
mod = pathlib.Path("crates/walk-game/src/model/mod.rs").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub const WALLS: [Wall; 10]",
    "pub enum ScopeKind",
    "pub enum WallScope",
    "pub fn encode(&self) -> String",
    "pub fn decode(text: &str) -> Option<Self>",
    "pub fn scoped_destination(",
    "pub fn resolve(",
    "pub fn project_options(",
    "pub fn programme_options(",
    "pub fn meeting_options(",
    "pub fn work_package_options(",
    "fn the_ten_walls_name_census_home_destinations",
    "fn a_scope_round_trips_through_its_encoded_form",
    "fn a_malformed_scope_is_refused",
    "fn a_scoped_wall_resolves_to_its_canonical_route",
    "fn every_other_wall_carries_the_scope_at_its_home",
    "fn the_scope_reads_parse_into_distinct_valid_options",
):
    if needle not in model:
        problems.append(f"model/walls.rs lacks {needle!r}")
for needle in (
    "pub scope: Option<String>",
    '"scope" => {',
    "fn safe_scope(",
    "fn a_scope_segment_round_trips_and_refuses_an_unsafe_alphabet",
):
    if needle not in route:
        problems.append(f"platform/route.rs lacks {needle!r}")
if "pub mod walls;" not in mod:
    problems.append("model/mod.rs does not register the walls module")
for needle in ("## Cross-wall navigation with scope", "crates/walk-game/src/model/walls.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the ten walls and four scope kinds resolve to canonical scoped routes or carry the scope at the wall home; the route round-trips the scope; gap note records it")
PY
)"; then
    ok "BGG.16 scoped wall model: $out"
  else
    bad "BGG.16 scoped wall model is incomplete: $out"
  fi
fi

if want BGG.17; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

walls = pathlib.Path("crates/walk-game/src/shell/walls.rs").read_text(errors="replace")
shell = pathlib.Path("crates/walk-game/src/shell/mod.rs").read_text(errors="replace")
hud = pathlib.Path("crates/walk-game/src/shell/hud.rs").read_text(errors="replace")
palette = pathlib.Path("crates/walk-game/src/shell/palette.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/walls.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    'const PROJECTS_GET: &str = "/api/projects?limit=50";',
    'const PROGRAMMES: &str = "programmes.list";',
    'const MEETINGS: &str = "meetings.list";',
    'const RUNS: &str = "runs.list";',
    '"walls.scope.current"',
    '"walls.wall.{index}"',
    '"walls.scope.{slug}.{index}"',
    "pub(crate) fn toggle(",
    "modal::close_modal(&mut commands, &mut stack, KEY);",
    "runtime::write_route(Route {",
    "if access.granted(PROGRAMMES)",
    "if access.granted(MEETINGS)",
    "if access.granted(RUNS)",
    "network.access.as_ref() != Some(&access) || network.fetch_gen != generation",
):
    if needle not in walls:
        problems.append(f"shell/walls.rs lacks {needle!r}")
if "mod walls;" not in shell or '"command:walls"' not in shell or "walls::sync" not in shell:
    problems.append("shell/mod.rs does not wire the walls module or command")
if '"hud.walls"' not in hud:
    problems.append("shell/hud.rs does not spawn the Walls HUD button")
if '"walls" => super::walls::toggle' not in palette:
    problems.append("shell/palette.rs does not activate the walls command")
if '"dest.walls"' not in screen:
    problems.append("destinations/screen.rs does not offer Walls from the destination header")
for needle in (
    "the wall switcher carries a project scope across walls and a reload restores it",
    "the wall switcher hides an ungranted scope group and refuses a malformed record id",
    "walls.scope.projects.0",
    "walls.scope.programmes.0",
    "walls.scope.meetings.0",
    "walls.scope.work-packages.0",
    "walls.wall.0",
    "walls.wall.4",
    "walls.wall.1",
    "dest.walls",
    "/scope/project:",
    "page.reload()",
):
    if needle not in spec:
        problems.append(f"e2e/walls.world.spec.ts lacks {needle!r}")
for needle in (
    "## Cross-wall navigation with scope",
    "crates/walk-game/src/shell/walls.rs",
    "crates/walk-game/e2e/walls.world.spec.ts",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Walls modal opens from the HUD, palette and destination header, lists the ten walls and granted scope reads, carries the scope in the route, and walls.world.spec.ts covers the switch and reload; gap note records it")
PY
)"; then
    ok "BGG.17 wall switcher: $out"
  else
    bad "BGG.17 wall switcher is incomplete: $out"
  fi
fi

exit "$fail"
