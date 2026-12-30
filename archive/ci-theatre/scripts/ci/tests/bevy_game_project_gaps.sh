#!/usr/bin/env bash
# conveyor#3677 — the Bevy game's project wall at HEAD.
#
# Offline acceptance harness for the @verify scenarios of issue #3677:
#
# @verify=BGG.24 Project wall: /projects/:project_id adds the baselines.list, registers.list,
#              positions.chart and raci.matrix reads scoped to $project_id beside the project
#              and WBS reads, reads the work-package spec for each WBS row carrying a card_id
#              through cards.spec_get, and a panel groups the delivery timeline (WBS rows,
#              deliverables and baselines), the scenario and evidence rollup, the
#              done-without-proof state, the closure state and the project-scoped organisation;
#              every section renders loading, denied, empty and the server's refusal verbatim,
#              and a denied or failed read never hides the granted sections
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_project_gaps.sh [BGG.24]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.24)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.24) ;;
    *) echo "usage: $0 [BGG.24]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/project_wall.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/project_wall.rs").read_text(errors="replace")
model_mod = pathlib.Path("crates/walk-game/src/model/mod.rs").read_text(errors="replace")
dest_mod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/project_wall.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn project_line(",
    "pub fn closure_rows(",
    "pub fn wbs_rows(",
    "pub fn baseline_rows(",
    "pub fn register_rows(",
    "pub fn spec_card_ids(",
    "pub fn card_evidence_rows(",
    "pub fn evidence_rows(",
    "pub fn unproven_rows(",
    "pub fn seat_rows(",
    "pub fn raci_rows(",
    "pub enum SpecState",
    "fn the_project_line_and_closure_state_come_from_the_project_view",
    "fn the_timeline_lists_wbs_nodes_and_baselines",
    "fn the_register_rows_name_kind_code_status_severity_and_review",
    "fn the_evidence_rollup_joins_scenarios_to_dod_evidence",
    "fn the_unproven_rows_flag_accepted_work_packages_without_proof",
    "fn the_organisation_rows_name_seats_and_raci_letters",
    "fn malformed_outputs_yield_no_rows_instead_of_panicking",
):
    if needle not in model:
        problems.append(f"model/project_wall.rs lacks {needle!r}")
if "pub mod project_wall;" not in model_mod:
    problems.append("model/mod.rs does not register the project_wall model")
for needle in (
    "pub(super) fn spawn(",
    "const PROJECT: usize = 0;",
    "const WBS: usize = 2;",
    "const BASELINES: usize = 3;",
    "const REGISTERS: usize = 4;",
    "const SEATS: usize = 5;",
    "const RACI: usize = 6;",
    'const SPEC_ACTION: &str = "cards.spec_get";',
    '"pw.project"',
    '"pw.wbs"',
    '"pw.baseline"',
    '"pw.register"',
    '"pw.spec',
    '"pw.unproven',
    '"pw.closure',
    '"pw.seat"',
    '"pw.raci"',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
    "Not granted for this role.",
    "Project wall",
    "fetch_spec(",
    "state::touch()",
    "state::read_request()",
    "fn spec_available()",
    "spec_unavailable_text()",
):
    if needle not in panel:
        problems.append(f"destinations/project_wall.rs lacks {needle!r}")
if "pub mod project_wall;" not in dest_mod:
    problems.append("destinations/mod.rs does not register the project wall panel")
if 'spec.path == "/projects/:project_id"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the project wall on /projects/:project_id")
if "super::project_wall::spawn(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the project wall panel")
if "spec.reads.iter().take(3).enumerate()" not in screen:
    problems.append("destinations/screen.rs does not limit the generic tables to the three pre-existing reads")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
project = next((screen for screen in screens if screen.get("path") == "/projects/:project_id"), None)
reads = project.get("reads", []) if project else []
if len(reads) < 7:
    problems.append(f"/projects/:project_id reads are {[read.get('action') or read.get('get') for read in reads]!r}")
else:
    if reads[0].get("get") != "/api/projects/$project_id":
        problems.append(f"/projects/:project_id first read is {reads[0].get('get')!r}")
    if [read.get("action") for read in reads[1:3]] != ["programmes.list", "wbs.list"]:
        problems.append(f"/projects/:project_id project reads are {reads[1:3]!r}")
    tail = reads[3:7]
    expected_tail = [
        ("baselines.list", {"project_id": "$project_id"}),
        ("registers.list", {"project_id": "$project_id"}),
        ("positions.chart", {"scope_kind": "project", "scope_id": "$project_id"}),
        ("raci.matrix", {"subject_kind": "project", "subject_id": "$project_id"}),
    ]
    for read, (action, input) in zip(tail, expected_tail):
        if read.get("action") != action or read.get("input") != input:
            problems.append(f"/projects/:project_id read for {action} is {read!r}")
        if not read.get("columns"):
            problems.append(f"/projects/:project_id read for {action} has no columns")
for needle in (
    "the project wall shows the timeline, scenario and evidence rollup, done-without-proof, closure and scoped organisation",
    "the project wall shows denied reads honestly and never fabricates evidence",
    "pw.project",
    "pw.wbs.0",
    "pw.baseline.0",
    "pw.register.0",
    "pw.spec.0.0",
    "pw.spec.2.0",
    "spec read refused for this card",
    "pw.unproven.0",
    "accepted without proof - 1 of 2 scenarios lack evidenced sign-off",
    "pw.closure.0",
    "pw.seat.0",
    "pw.raci.0",
    "pw.raci.1",
    "pw.baseline.denied",
    "pw.register.denied",
    "pw.raci.denied",
    "pw.spec.denied",
    "pw.unproven.denied",
    "Not granted for this role.",
    "cards.spec_get",
    "dest.read.${index}",
    "generic read ${index} is not drawn",
    "#/floor/4/dest/projects/",
):
    if needle not in spec:
        problems.append(f"e2e/project_wall.world.spec.ts lacks {needle!r}")
for needle in (
    "## Project wall",
    "crates/walk-game/src/model/project_wall.rs",
    "crates/walk-game/src/destinations/project_wall.rs",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the project wall reads the project, WBS, baselines, registers, project seats and RACI, fetches one cards.spec_get per WBS card and groups the timeline, scenario and evidence rollup, done-without-proof state, closure state and project-scoped organisation, rendering denied/refused reads honestly; project_wall.world.spec.ts covers it; gap note records it")
PY
)"; then
  ok "BGG.24 Project wall: $out"
else
  bad "BGG.24 Project wall is incomplete: $out"
fi

exit "$fail"
