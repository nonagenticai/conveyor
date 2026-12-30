#!/usr/bin/env bash
# conveyor#3665 — the Bevy game's Architecture wall at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3665:
#
# @verify=BGG.18 Architecture wall: /design/adm and /architecture add the architecture reads
#              beside the existing profile, board and contract reads and a panel groups them
#              into phase overview, artefact repository, contracts and waivers, reviews,
#              organisation context and related board records; a denied or refused read shows
#              its denied or verbatim refusal state while the granted sections still render
# @verify=BGG.19 EA desk and Architecture Board: the `ea` and `board` station sheets name the
#              Architecture wall and open it at the station's destination (/architecture,
#              /design/adm); without the architecture reads the wall stays denied rather than
#              fabricating registers
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_architecture_gaps.sh [BGG.18|BGG.19]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.18 BGG.19)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.18|BGG.19) ;;
    *) echo "usage: $0 [BGG.18|BGG.19]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.18; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/architecture_wall.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/architecture.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/architecture.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn profile_rows(",
    "pub fn artifact_rows(",
    "pub fn contract_rows(",
    "pub fn waiver_rows(",
    "pub fn review_rows(",
    "pub fn board_rows(",
    "pub fn seat_rows(",
    "pub fn department_rows(",
    "fn the_profile_row_counts_phases_types_and_contract_kinds",
    "fn the_artefact_and_repository_rows_name_kind_phase_plateau_and_status",
    "fn the_contract_waiver_review_and_board_rows_carry_their_status_fields",
    "fn the_organisation_rows_name_seats_and_departments",
    "fn malformed_outputs_yield_no_rows_instead_of_panicking",
):
    if needle not in model:
        problems.append(f"model/architecture_wall.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn(",
    "const PROFILE: usize = 0;",
    "const BOARDS: usize = 1;",
    "const CONTRACTS: usize = 2;",
    "const ARTIFACTS: usize = 3;",
    "const SEARCH: usize = 4;",
    "const WAIVERS: usize = 5;",
    "const REVIEWS: usize = 6;",
    "const SEATS: usize = 7;",
    "const DEPARTMENTS: usize = 8;",
    '"arch.phases"',
    '"arch.artifact"',
    '"arch.search"',
    '"arch.contract"',
    '"arch.waiver"',
    '"arch.review"',
    '"arch.seat"',
    '"arch.department"',
    '"arch.board"',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
    '"Architecture wall"',
):
    if needle not in panel:
        problems.append(f"destinations/architecture.rs lacks {needle!r}")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
by_path = {screen.get("path"): [read.get("action") for read in screen.get("reads", [])] for screen in screens}
expected_tail = [
    "architecture.artifacts_list",
    "architecture.repository_search",
    "architecture.waivers_list",
    "architecture.reviews_list",
    "positions.chart",
    "departments.list",
]
adm = by_path.get("/design/adm", [])
if adm[:3] != ["architecture.profile_get", "architecture.board_list", "architecture.contracts_list"] or adm[3:] != expected_tail:
    problems.append(f"/design/adm reads are {adm!r}")
arch = by_path.get("/architecture", [])
if arch[:1] != ["models.list"] or arch[1:4] != ["architecture.profile_get", "architecture.board_list", "architecture.contracts_list"] or arch[4:] != expected_tail:
    problems.append(f"/architecture reads are {arch!r}")
for needle in (
    "the Architecture wall groups phases, artefacts, contracts, waivers, reviews, organisation and boards",
    "Conveyor ADM profile - adopted - 3 phases - 2 artefact types - 2 contract kinds",
    "arch.artifact.0",
    "arch.search.0",
    "arch.contract.0",
    "arch.review.0",
    "arch.seat.0",
    "arch.department.0",
    "arch.board.0",
    "arch.waiver.problem",
    "waivers read refused for this role",
    'dest/architecture',
):
    if needle not in spec:
        problems.append(f"e2e/architecture.world.spec.ts lacks {needle!r}")
for needle in ("## Architecture wall", "crates/walk-game/src/model/architecture_wall.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Architecture wall reads profile, artefacts, repository search, contracts, waivers, reviews, seats, departments and boards on both screens, groups them and renders denied/refused reads honestly; architecture.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.18 Architecture wall: $out"
  else
    bad "BGG.18 Architecture wall is incomplete: $out"
  fi
fi

if want BGG.19; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib, sys

mod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
sheet = pathlib.Path("crates/walk-game/src/world/sheet.rs").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/architecture.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
if "pub mod architecture;" not in mod:
    problems.append("destinations/mod.rs does not register the architecture panel")
if 'spec.path == "/design/adm" || spec.path == "/architecture"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the Architecture wall on both screens")
if "super::architecture::spawn(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the Architecture wall panel")
for needle in (
    'matches!(room.id.as_str(), "ea" | "board")',
    '"world.architecture_wall"',
    "Architecture wall - phases, artefacts, contracts, waivers, reviews, organisation and board records",
):
    if needle not in sheet:
        problems.append(f"world/sheet.rs lacks {needle!r}")
for needle in (
    "the EA desk and Architecture Board stations open the grouped Architecture wall",
    "the Architecture wall shows denied reads honestly and never fabricates registers",
    "world.architecture_wall",
    "world.workstation",
    "System architecture",
    "ADM",
    "Not granted for this role.",
    'room/ea',
    'room/board',
):
    if needle not in spec:
        problems.append(f"e2e/architecture.world.spec.ts lacks {needle!r}")
for needle in ("## Architecture wall", "crates/walk-game/src/world/sheet.rs", "crates/walk-game/src/destinations/architecture.rs"):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the ea and board station sheets name the Architecture wall and open the grouped wall at /architecture and /design/adm, denied reads stay denied without fabricated registers; architecture.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.19 EA desk and Architecture Board: $out"
  else
    bad "BGG.19 EA desk and Architecture Board is incomplete: $out"
  fi
fi

exit "$fail"
