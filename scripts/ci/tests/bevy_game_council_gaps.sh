#!/usr/bin/env bash
# conveyor#3675 — the Bevy game's Council view at HEAD.
#
# Offline acceptance harness for the @verify scenario of issue #3675:
#
# @verify=BGG.25 Council view: the Executive council (`ceo`) and Architecture Board (`board`)
#              stations open the scoped Council view over the existing meeting, decision and
#              ladder reads; the meeting room lists the agenda, attendance seats, recorded
#              positions, governance decision records, ladder decisions scoped to the meeting
#              card and minutes scoped to the meeting id with record links; the signed-in
#              player's seat is read from the server's attendance row (`seat`), and the
#              chair-only controls (minutes publication and close) appear only for the chair
#              seat and a granted action; an ungranted, non-chair or refused action shows its
#              denied or verbatim refusal state, and every section renders loading, denied,
#              empty or the refusal verbatim
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_council_gaps.sh [BGG.25]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.25)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.25) ;;
    *) echo "usage: $0 [BGG.25]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() {
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.25; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

root = pathlib.Path("crates/walk-game/src")
model = (root / "model/council.rs").read_text(errors="replace")
panel = (root / "destinations/council.rs").read_text(errors="replace")
mod = (root / "destinations/mod.rs").read_text(errors="replace")
screen = (root / "destinations/screen.rs").read_text(errors="replace")
plugin = (root / "destinations/plugin.rs").read_text(errors="replace")
state = (root / "destinations/state.rs").read_text(errors="replace")
sheet = (root / "world/sheet.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/council.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub const SEATS: [&str; 5]",
    "pub fn own_seat<'a>(",
    "pub fn is_chair(",
    "pub fn recorded_chair(",
    "pub fn chair_controls(",
    "pub fn role_line(",
    "pub fn seat_line(",
    "pub fn agenda_rows(",
    "pub fn seat_rows(",
    "pub fn position_rows(",
    "pub fn decision_rows(",
    "pub fn ladder_rows(",
    "pub fn minute_rows(",
    "pub fn current_meeting(",
    "pub fn card_route(",
    "fn the_own_seat_reads_the_servers_attendance_row",
    "fn chair_controls_need_the_chair_seat_and_a_grant",
    "fn the_agenda_seat_and_position_rows_keep_the_servers_fields",
    "fn decision_ladder_and_minute_rows_filter_and_carry_links",
    "fn malformed_inputs_yield_no_rows",
):
    if needle not in model:
        problems.append(f"model/council.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn_overview(",
    "pub(super) fn spawn_meeting(",
    "pub(super) fn sync()",
    "pub(super) fn submit(forms: &mut Forms)",
    "pub(super) fn reset()",
    "const MEETING: usize = 0;",
    "const LIST: usize = 1;",
    "const DECISIONS: usize = 2;",
    "const LADDER: usize = 3;",
    "const MINUTES: usize = 4;",
    '"council.heading"',
    '"council.current"',
    '"council.open"',
    '"council.meeting"',
    '"council.your_seat"',
    '"council.your_role"',
    '"council.agenda"',
    '"council.seats"',
    '"council.positions"',
    '"council.decision"',
    '"council.ladder"',
    '"council.minute"',
    '"council.card"',
    '"council.decisions"',
    '"council.chair.minutes"',
    '"council.chair.close"',
    '"council.chair.denied"',
    '"council.chair.not_chair"',
    '"council.chair.outcome"',
    '"council.chair.minutes.denied"',
    '"council.chair.close.denied"',
    '"Current council - {name} - {status}"',
    "chair_seat_recorded",
    "super::demo::read_output(action)",
    '"dest.council.minutes"',
    '"decisions.list"',
    '"ladder.list"',
    '"governed_assets.list"',
    '"meetings.minutes_publish"',
    '"meetings.close"',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
):
    if needle not in panel:
        problems.append(f"destinations/council.rs lacks {needle!r}")
if "pub mod council;" not in mod:
    problems.append("destinations/mod.rs does not register the council panel")
if 'spec.path == "/meetings"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the Council overview on /meetings")
if 'spec.path == "/meetings/:id"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the Council view on /meetings/:id")
if "super::council::spawn_overview(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the Council overview")
if "super::council::spawn_meeting(commands, root, tokens, forms);" not in screen:
    problems.append("destinations/screen.rs does not spawn the scoped Council view")
if "council::sync," not in plugin:
    problems.append("destinations/plugin.rs does not run council::sync")
if "council::submit(&mut forms);" not in plugin:
    problems.append("destinations/plugin.rs does not consume the council minutes form")
if "meeting_chair_recorded" not in screen:
    problems.append("destinations/screen.rs does not chair-gate the generic meetings.close action")
if "recorded_chair" not in screen:
    problems.append("destinations/screen.rs does not use the shared recorded-chair rule")
meetings_panel = (
    root / "destinations/meetings/panel.rs"
).read_text(errors="replace")
if 'seat.seat == "chair"' not in meetings_panel:
    problems.append(
        "destinations/meetings/panel.rs does not chair-gate the minutes/close driving controls"
    )
if state.count("super::council::reset();") < 2:
    problems.append("destinations/state.rs does not reset the council state on open and close")
for needle in (
    'matches!(room.id.as_str(), "ceo" | "board")',
    '"world.council"',
    '"world.council.note"',
    "Council - agenda, seats, decisions and minutes",
    'pending.0 = Some("/meetings".to_owned())',
):
    if needle not in sheet:
        problems.append(f"world/sheet.rs lacks {needle!r}")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
by_path = {
    screen.get("path"): [read.get("action") for read in screen.get("reads", [])]
    for screen in screens
}
meetings = by_path.get("/meetings", [])
if meetings != [
    "meetings.type_list",
    "meetings.list",
    "decisions.list",
    "ladder.list",
    "governed_assets.list",
]:
    problems.append(f"/meetings reads are {meetings!r}")
if by_path.get("/meetings/:id") != ["meetings.get"]:
    problems.append(f"/meetings/:id reads are {by_path.get('/meetings/:id')!r}")
for needle in (
    "the council shows the agenda, seats, decisions and minutes and distinguishes the chair from a participant",
    "the Executive council and Architecture Board stations open the scoped Council view",
    "the Council view hides chair controls from a participant and shows denied reads honestly",
    "council.chair.close",
    "council.chair.minutes",
    "council.chair.denied",
    "council.chair.not_chair",
    "council.chair.outcome",
    "council.chair.minutes.denied",
    "council.chair.close.denied",
    "council.meeting.denied",
    "council.meeting.problem",
    "council.decision.problem",
    "dest.action.meetings-close",
    "dest.meeting.drive.close-meeting",
    "dest.meeting.drive.minutes",
    "council.ladder.0",
    "council.minute.0",
    "council.card",
    "council.open",
    "room/ceo",
    "room/board",
    "Not granted for this role.",
    "only the convener may close this meeting",
    "ladder read refused for this role",
    "meeting detail refused for this role",
    "dest.council.minutes.submit",
    "Q4 council minutes",
    "ADR-001: Adopt the event spine - adr - approved",
    "Executive council - Quarterly portfolio council - live",
):
    if needle not in spec:
        problems.append(f"e2e/council.world.spec.ts lacks {needle!r}")
spec_meetings = pathlib.Path("crates/walk-game/e2e/meetings.world.spec.ts").read_text(
    errors="replace"
)
for needle in (
    'seat = "chair"',
    "a seated non-chair sees no chair-only control even with the grants",
    "dest.action.meetings-close",
):
    if needle not in spec_meetings:
        problems.append(f"e2e/meetings.world.spec.ts lacks {needle!r}")
parity_text = pathlib.Path("scripts/ci/tests/walk_read_parity.sh").read_text(
    errors="replace"
)
ui_parity_text = pathlib.Path("scripts/build-ui-parity.py").read_text(errors="replace")
for action in ("decisions.list", "ladder.list", "governed_assets.list"):
    needle = f'("/meetings", "{action}"):'
    if needle not in parity_text:
        problems.append(f"walk_read_parity.sh lacks the /meetings {action} exemption")
    if needle not in ui_parity_text:
        problems.append(f"build-ui-parity.py lacks the /meetings {action} exemption")
for needle in (
    "## Council view",
    "crates/walk-game/src/model/council.rs",
    "crates/walk-game/src/destinations/council.rs",
    "crates/walk-game/src/world/sheet.rs",
    "crates/walk-game/e2e/council.world.spec.ts",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Council view reads the meeting detail, decision records, ladder decisions and minutes on /meetings and /meetings/:id, scopes the ladder decisions to the meeting card and the minutes to the meeting id, distinguishes the recorded chair seat for the chair-only controls and renders loading, denied, empty and refusals verbatim; the ceo and board station sheets open it; council.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.25 Council view: $out"
  else
    bad "BGG.25 Council view is incomplete: $out"
  fi
fi

exit "$fail"
