#!/usr/bin/env bash
# conveyor#3676 — the Bevy game's Board flow panel at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3676:
#
# @verify=BGG.22 lane WIP policy and flow summary: /board/:board_id reads boards.get and
#              metrics.flow {project_id} beside the board and card reads and the panel groups
#              each lane's wip_limit against its card_count (a lane without a limit says so),
#              the throughput and blocked summary from metrics.flow, the blocked cards on the
#              board; a denied or refused read shows its denied or verbatim state while the
#              other sections still render
# @verify=BGG.23 coach queue and collaboration: /board/:board_id reads coach.list and
#              messages.list, lists the coach queue items for its project, opens an item at the
#              Improve screen, and an ungranted or refused read shows its denied or verbatim
#              refusal state while the board stays usable
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_board_gaps.sh [BGG.22|BGG.23]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.22 BGG.23)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.22|BGG.23) ;;
    *) echo "usage: $0 [BGG.22|BGG.23]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.22; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib

model = pathlib.Path("crates/walk-game/src/model/board_flow.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/board_flow.rs").read_text(errors="replace")
screen_rs = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
dest_mod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
model_mod = pathlib.Path("crates/walk-game/src/model/mod.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/board_flow.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn lane_rows(",
    "pub fn flow_rows(",
    "pub fn blocked_rows(",
    "fn the_lane_rows_show_each_wip_limit_against_the_card_count_and_never_invent_one",
    "fn the_flow_rows_report_throughput_blocked_time_and_unavailable_metrics",
    "fn blocked_rows_name_each_card_with_a_blocked_task_and_its_blocker",
    "fn malformed_outputs_yield_no_rows_instead_of_panicking",
):
    if needle not in model:
        problems.append(f"model/board_flow.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn(",
    "const CARDS: usize = 1;",
    "const LANES: usize = 2;",
    "const FLOW: usize = 3;",
    '"board.policy"',
    '"board.flow"',
    '"board.blocked"',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
    '"Board flow"',
    "board_flow::lane_rows",
    "board_flow::flow_rows",
    "board_flow::blocked_rows",
    '"Lane WIP policy"',
    '"Flow summary"',
    '"Blocked cards"',
):
    if needle not in panel:
        problems.append(f"destinations/board_flow.rs lacks {needle!r}")
for needle in (
    'spec.path == "/board/:board_id"',
    "super::board_flow::spawn",
):
    if needle not in screen_rs:
        problems.append(f"destinations/screen.rs lacks {needle!r}")
if "pub mod board_flow;" not in dest_mod:
    problems.append("destinations/mod.rs lacks 'pub mod board_flow;'")
if "pub mod board_flow;" not in model_mod:
    problems.append("model/mod.rs lacks 'pub mod board_flow;'")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
row = next((screen for screen in screens if screen.get("path") == "/board/:board_id"), {})
reads = row.get("reads", [])
actions = [read.get("action") for read in reads]
if actions != ["boards.get", "metrics.flow", "coach.list", "messages.list"]:
    problems.append(f"/board/:board_id reads are {actions!r}")
else:
    if reads[0].get("input") != {"id": "$board_id"}:
        problems.append(f"boards.get input is {reads[0].get('input')!r}")
    pointer = reads[1].get("input", {}).get("project_id")
    if not (isinstance(pointer, str) and pointer.startswith("@0:/")):
        problems.append(
            f"metrics.flow project_id pointer is {pointer!r}; it must be a '/'-rooted JSON pointer"
        )
    if reads[1].get("input") != {"project_id": "@0:/board/project_id"}:
        problems.append(f"metrics.flow input is {reads[1].get('input')!r}")
sections = row.get("sections", [])
if not sections or sections[0].get("kind") != "board":
    problems.append("/board/:board_id board section is missing")
else:
    board = sections[0].get("board", {})
    cards = sections[0].get("cards", {})
    if board.get("get") != "/api/boards/$board_id":
        problems.append(f"board section get is {board.get('get')!r}")
    if cards.get("get") != "/api/boards/$board_id/cards?limit=200":
        problems.append(f"cards section get is {cards.get('get')!r}")
for needle in (
    "the board shows each lane's WIP limit against its card count and the flow and blocked summary",
    "Active - 2 cards - WIP limit 1 - over limit",
    "Waiting - 1 card - no WIP limit",
    "Done - 1 card - WIP limit 5",
    "WIP - 3",
    "Throughput - 4",
    "Blocked time - 120s",
    "Lead time - 600s",
    "Flow efficiency - 50%",
    "queue_time - not computed - no ledger yet",
    "Draft spec - blocked - waiting on platform",
    "Ship - blocked",
):
    if needle not in spec:
        problems.append(f"e2e/board_flow.world.spec.ts lacks {needle!r}")
for needle in (
    "## Kanban board flow · 2026-12-25",
    "Board flow panel beside its lanes and cards",
    "/board/:board_id",
    "model/board_flow.rs",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("\n".join(problems))
    raise SystemExit(1)
print("BGG.22 ok")
PY
)"; then
    ok BGG.22
  else
    echo "$out" >&2
    bad BGG.22
  fi
fi

if want BGG.23; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib

model = pathlib.Path("crates/walk-game/src/model/board_flow.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/board_flow.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/board_flow.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn coach_rows(",
    "pub fn collab_rows(",
    "fn coach_rows_keep_only_the_board_cards_interruptions_and_name_triage_and_remedy",
    "fn collab_rows_keep_threads_on_board_cards",
):
    if needle not in model:
        problems.append(f"model/board_flow.rs lacks {needle!r}")
for needle in (
    "const COACH: usize = 4;",
    "const MESSAGES: usize = 5;",
    '"board.coach"',
    '"board.collab"',
    '"{key}.open.{row_index}"',
    '"/improve"',
    '"Open in Improve"',
    "{key}.unscoped",
    "board_flow::coach_rows",
    "board_flow::collab_rows",
    "ReadStatus::Failed(problem)",
):
    if needle not in panel:
        problems.append(f"destinations/board_flow.rs lacks {needle!r}")
import json
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
row = next((screen for screen in screens if screen.get("path") == "/board/:board_id"), {})
actions = [read.get("action") for read in row.get("reads", [])]
for action in ("coach.list", "messages.list"):
    if action not in actions:
        problems.append(f"/board/:board_id reads lack {action!r}: {actions!r}")
for needle in (
    "the board shows its coach queue and opens an item at the Improve screen",
    "run.timeout|agent - open - untriaged - no remedy recorded",
    "gate.rejected|review - remedied - conveyor_defect - retry",
    "Draft spec - open - card thread - seat pos12345",
    "board.coach.open.1",
    "/dest/improve",
    "Improve",
    "coach.list refused for this role",
    "Not granted for this role.",
    "the board shows a refused coach read verbatim and keeps its cards usable",
    "the board shows an ungranted flow and coach read as denied",
):
    if needle not in spec:
        problems.append(f"e2e/board_flow.world.spec.ts lacks {needle!r}")
for needle in (
    "## Kanban board flow · 2026-12-25",
    "Open in Improve",
    "coach.list",
    "messages.list",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("\n".join(problems))
    raise SystemExit(1)
print("BGG.23 ok")
PY
)"; then
    ok BGG.23
  else
    echo "$out" >&2
    bad BGG.23
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
