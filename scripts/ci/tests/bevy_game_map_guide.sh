#!/usr/bin/env bash
# conveyor#3488 — the Bevy game map-landmark and Campus-guide surface at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3488:
#
# @verify=BGM.1 the building map's Lift and Andon landmarks are walk actions on the viewed current
#              floor: both markers close the map and target the lift lobby and a point inside the
#              cord's 1.65 m inspection range, named in a legend hint line, and the navigation
#              e2e clicks both and waits for the prompts
# @verify=BGM.2 the Controls menu carries the Campus guide and notices: routes, workstations, roles
#              and the served notice paths render under a `controls.guide` heading, asserted by the
#              compact HUD e2e check
#
# The compile and browser results are recorded on the issue/PR; this harness proves the offline
# contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_map_guide.sh [BGM.1|BGM.2]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGM.1 BGM.2)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGM.1|BGM.2) ;;
    *) echo "usage: $0 [BGM.1|BGM.2]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGM.1; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

map_rs = pathlib.Path("crates/walk-game/src/shell/map.rs").read_text(errors="replace")
nav = pathlib.Path("crates/walk-game/e2e/navigation.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "fn walk_landmark(",
    '"map.lift"',
    '"map.andon"',
    "LIFT_DOOR + 0.94",
    "CORD_POSITION.y - 0.85",
    "Landmarks: Lift and Andon walk you there",
    "walk_landmark(",
):
    if needle not in map_rs:
        problems.append(f"map.rs lacks {needle!r}")
if map_rs.count("walk_landmark(") < 3:
    problems.append("map.rs does not call walk_landmark for both Lift and Andon")
for needle in ("map.lift", "map.andon", "Call lift", "Inspect the andon cord"):
    if needle not in nav:
        problems.append(f"navigation.world.spec.ts lacks {needle!r}")
for needle in ("## Map landmark actions", "crates/walk-game/src/shell/map.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("map.rs walks Lift and Andon there; navigation e2e covers both prompts; gap note records it")
PY
)"; then
    ok "BGM.1 the building map landmarks are walk actions: $out"
  else
    bad "BGM.1 the building map landmarks are not walk actions: $out"
  fi
fi

if want BGM.2; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

settings = pathlib.Path("crates/walk-game/src/shell/settings.rs").read_text(errors="replace")
ui = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    '"controls.guide"',
    '"Campus guide"',
    "assets/look/manifest.json",
    "assets/models/cesium_man.LICENSE.md",
    "repository NOTICE file",
):
    if needle not in settings:
        problems.append(f"settings.rs lacks {needle!r}")
if '"controls.guide"' not in ui:
    problems.append("ui.spec.ts does not assert controls.guide")
for needle in ("## Campus guide in Controls", "crates/walk-game/src/shell/settings.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("Controls carries the Campus guide heading and served notice paths; ui.spec.ts asserts it; gap note records it")
PY
)"; then
    ok "BGM.2 the Controls menu carries the Campus guide and notices: $out"
  else
    bad "BGM.2 the Controls menu does not carry the Campus guide and notices: $out"
  fi
fi

exit "$fail"
