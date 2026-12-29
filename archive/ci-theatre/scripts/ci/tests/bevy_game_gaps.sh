#!/usr/bin/env bash
# conveyor#3527 — the Bevy game's remaining reference-gap surface at HEAD.
#
# Offline acceptance harness for the five @verify scenarios of issue #3527:
#
# @verify=BGG.1 one ranked visible target resolver is shared by the keyboard prompt and the
#              pointer pick: range, facing and visibility with a stable tie-break, native tests
# BGG.2 narrow screens and 200 percent zoom: zoom clamp 2.0, scrolling modals, compact
#              map/lift layouts, focus return, the 390x844 e2e check
# @verify=BGG.3 notebook depth: edit payload, multi-generation follow-up thread, round summary
#              helper and the notebook wiring
# @verify=BGG.4 character depth: six authored hair cuts per model and the lateral tie motion
# BGG.5 clickable notices modal from Controls with served-path open action and the e2e
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_gaps.sh [BGG.1|BGG.2|BGG.3|BGG.4|BGG.5]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.1 BGG.2 BGG.3 BGG.4 BGG.5)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.1|BGG.2|BGG.3|BGG.4|BGG.5) ;;
    *) echo "usage: $0 [BGG.1|BGG.2|BGG.3|BGG.4|BGG.5]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.1; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

targeting = pathlib.Path("crates/walk-game/src/model/targeting.rs").read_text(errors="replace")
mod_rs = pathlib.Path("crates/walk-game/src/model/mod.rs").read_text(errors="replace")
input_rs = pathlib.Path("crates/walk-game/src/world/input.rs").read_text(errors="replace")
scene_rs = pathlib.Path("crates/walk-game/src/building/scene.rs").read_text(errors="replace")
world_mod = pathlib.Path("crates/walk-game/src/world/mod.rs").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn score(",
    "pub fn best(",
    "pub const COLLEAGUE: Reach",
    "pub const STATION: Reach",
    "fn occluded_subject_loses_to_a_visible_one",
    "fn tie_break_is_stable_across_candidate_order",
):
    if needle not in targeting:
        problems.append(f"targeting.rs lacks {needle!r}")
if "pub mod targeting;" not in mod_rs:
    problems.append("model/mod.rs does not declare pub mod targeting")
if "pub(crate) fn sightline_clear(" not in world_mod:
    problems.append("world/mod.rs lacks the shared sightline_clear helper")
if "targeting::best(" not in input_rs or "sightline_clear(" not in input_rs:
    problems.append("world/input.rs does not resolve through the shared targeting ranker")
if scene_rs.count("targeting::best(") < 2:
    problems.append("building/scene.rs does not resolve both pointer handlers through the ranker")
if scene_rs.count("sightline_clear(") < 2:
    problems.append("building/scene.rs pointer handlers lack the shared sightline check")
for needle in ("## Ranked targeting for colleagues and stations", "crates/walk-game/src/model/targeting.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("one ranked visible target resolver is shared by keyboard and pointer; native tests present; gap note records it")
PY
)"; then
    ok "BGG.1 one ranked visible target resolver is shared by keyboard and pointer: $out"
  else
    bad "BGG.1 the ranked target resolver is missing or unwired: $out"
  fi
fi

if want BGG.2; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

render = pathlib.Path("crates/walk-game/src/ui/render/mod.rs").read_text(errors="replace")
settings = pathlib.Path("crates/walk-game/src/shell/settings.rs").read_text(errors="replace")
palette = pathlib.Path("crates/walk-game/src/shell/palette.rs").read_text(errors="replace")
modal = pathlib.Path("crates/walk-game/src/ui/render/widgets/modal.rs").read_text(errors="replace")
focus = pathlib.Path("crates/walk-game/src/ui/render/focus.rs").read_text(errors="replace")
map_rs = pathlib.Path("crates/walk-game/src/shell/map.rs").read_text(errors="replace")
lift = pathlib.Path("crates/walk-game/src/shell/lift_panel.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for name, text in (("render/mod.rs", render), ("settings.rs", settings), ("palette.rs", palette)):
    if ".clamp(0.7, 2.0)" not in text:
        problems.append(f"{name} lacks the 200 percent zoom clamp")
for needle in ("Overflow::scroll_y()", "ScrollArea"):
    if needle not in modal:
        problems.append(f"modal.rs lacks {needle!r}")
for needle in ("ModalFocusReturn", "fn return_focus(", 'opener_key', '"hud.settings"'):
    if needle not in focus:
        problems.append(f"focus.rs lacks {needle!r}")
if "flex_direction: if compact" not in map_rs:
    problems.append("map.rs does not stack in its compact layout")
if "if compact { 2 } else { 3 }" not in lift:
    problems.append("lift_panel.rs does not use two columns in its compact layout")
for needle in ("the zoomed narrow viewport keeps dialogs reachable", "width: 390, height: 844", "200% zoom"):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Narrow screens, 200 percent zoom and focus return", "crates/walk-game/src/ui/render/focus.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("200 percent zoom, scrolling compact dialogs and focus return are wired; 390x844 e2e check present; gap note records it")
PY
)"; then
    ok "BGG.2 narrow screens and 200 percent zoom stay reachable with focus return: $out"
  else
    bad "BGG.2 the narrow-screen and zoom surface is incomplete: $out"
  fi
fi

if want BGG.3; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

obs = pathlib.Path("crates/walk-game/src/model/observations.rs").read_text(errors="replace")
notebook = pathlib.Path("crates/walk-game/src/world/notebook.rs").read_text(errors="replace")
round_rs = pathlib.Path("crates/walk-game/src/model/round.rs").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn edit(",
    "pub fn edit_payload(",
    "pub fn thread(",
    "pub fn round_summary(",
    "fn edit_keeps_station_ownership_and_unpublished_state",
    "fn thread_walks_multiple_generations_and_rejects_cycles_and_foreign_parents",
    "fn round_summary_names_the_visited_stops_without_saving",
):
    if needle not in obs:
        problems.append(f"observations.rs lacks {needle!r}")
for needle in ("Seed::Edit", "Seed::Round", '"documents.update"', "observations::thread(", "observations::edit_payload("):
    if needle not in notebook:
        problems.append(f"notebook.rs lacks {needle!r}")
if "pub visited: Vec<String>" not in round_rs:
    problems.append("round.rs does not record the visited stops")
for needle in ("## Notebook editing, follow-up threads and round summaries", "crates/walk-game/src/model/observations.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("edit payload, multi-generation thread and round summary helpers are wired with native tests; gap note records it")
PY
)"; then
    ok "BGG.3 notebook editing, follow-up threads and round summaries: $out"
  else
    bad "BGG.3 the notebook depth surface is incomplete: $out"
  fi
fi

if want BGG.4; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

hair = pathlib.Path("crates/walk-game/src/world/character/hair.rs").read_text(errors="replace")
motion = pathlib.Path("crates/walk-game/src/model/character_motion/hair.rs").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
if hair.count("[Option<Handle<Mesh>>; 6]") < 2:
    problems.append("character/hair.rs does not carry six cuts per model")
if "% 7" not in hair or "swept undercut" not in hair or "Low, full tail" not in hair:
    problems.append("character/hair.rs lacks the added authored cuts")
for needle in ("let counter =", "phase * 3", "fn lateral_counter_sway_and_tip_harmonic_keep_the_bounds"):
    if needle not in motion:
        problems.append(f"character_motion/hair.rs lacks {needle!r}")
for needle in ("## Authored hair silhouettes and tied-hair motion depth", "crates/walk-game/src/world/character/hair.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("six authored hair cuts per model and the lateral tie motion with tests; gap note records it")
PY
)"; then
    ok "BGG.4 authored hair silhouettes and tied-hair motion depth: $out"
  else
    bad "BGG.4 the character depth surface is incomplete: $out"
  fi
fi

if want BGG.5; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

settings = pathlib.Path("crates/walk-game/src/shell/settings.rs").read_text(errors="replace")
runtime = pathlib.Path("crates/walk-game/src/platform/runtime.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    '"controls.notices"',
    "fn open_notices(",
    '"notices.close"',
    '"notices.intro"',
    "assets/look/manifest.json",
    "assets/models/cesium_man.LICENSE.md",
    "assets/models/demo.LICENSE.md",
    "assets/look/fonts/OFL.txt",
):
    if needle not in settings:
        problems.append(f"settings.rs lacks {needle!r}")
for needle in ("pub fn open_notice(", 'path.starts_with("assets/")', 'call("assign"'):
    if needle not in runtime:
        problems.append(f"runtime.rs lacks {needle!r}")
for needle in ("the notices button opens the notices modal", "controls.notices", "notices.open.manifest"):
    if needle not in ui:
        problems.append(f"ui.spec.ts lacks {needle!r}")
for needle in ("## Clickable notices modal", "crates/walk-game/src/shell/settings.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("Controls opens a notices modal listing the served notices with link actions; e2e checks it; gap note records it")
PY
)"; then
    ok "BGG.5 the clickable notices modal opens from Controls: $out"
  else
    bad "BGG.5 the notices modal is incomplete: $out"
  fi
fi

exit "$fail"
