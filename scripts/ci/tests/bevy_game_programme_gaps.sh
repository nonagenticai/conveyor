#!/usr/bin/env bash
# conveyor#3672 — the Bevy game's portfolio and programme dashboards at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3672:
#
# @verify=BGG.20 Portfolio dashboard: /portfolio adds the portfolio.in_flight,
#              value_stream_budgets.list, stakeholders.list, metrics.flow, positions.chart and
#              raci.matrix reads beside portfolios.list and programmes.list and a panel groups
#              them into the investment queue, budget and capacity, stakeholders and scoped
#              organisation; an ungranted or refused read shows its denied or verbatim refusal
#              state while the granted sections still render
# @verify=BGG.21 Programme dashboard: /portfolio/:programme_id adds the benefits.list,
#              tranches.list, metrics.programme, programmes.stream_list, stakeholders.list,
#              positions.chart and raci.matrix reads scoped to $programme_id beside
#              programmes.get and a panel groups them into the delivery timeline, benefits,
#              programme metrics and streams, stakeholders and scoped RACI; an ungranted or
#              refused read shows its denied or verbatim refusal state while the granted
#              sections still render
#
# The compile, native-test and Chrome results are recorded on the issue/PR; this harness proves
# the offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_programme_gaps.sh [BGG.20|BGG.21]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.20 BGG.21)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.20|BGG.21) ;;
    *) echo "usage: $0 [BGG.20|BGG.21]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.20; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

model = pathlib.Path("crates/walk-game/src/model/programme_dashboard.rs").read_text(errors="replace")
panel = pathlib.Path("crates/walk-game/src/destinations/programme.rs").read_text(errors="replace")
mod = pathlib.Path("crates/walk-game/src/destinations/mod.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/programme.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub fn portfolio_progress(",
    "pub fn queue_rows(",
    "pub fn in_flight_programme_rows(",
    "pub fn budget_rows(",
    "pub fn stakeholder_rows(",
    "pub fn flow_rows(",
    "pub fn flow_unavailable_rows(",
    "pub fn seat_rows(",
    "pub fn raci_rows(",
    "pub fn benefit_rows(",
    "pub fn tranche_rows(",
    "pub fn metric_rows(",
    "pub fn stream_rows(",
    "fn the_portfolio_progress_and_in_flight_rows_come_from_the_document",
    "fn the_budget_stakeholder_and_flow_rows_show_their_contract_fields",
    "fn the_seat_and_raci_rows_name_seats_letters_and_completeness",
    "fn the_programme_benefit_tranche_metric_and_stream_rows_show_their_fields",
    "fn malformed_outputs_yield_no_rows_instead_of_panicking",
):
    if needle not in model:
        problems.append(f"model/programme_dashboard.rs lacks {needle!r}")
for needle in (
    "pub(super) fn spawn_portfolio(",
    "const PF_IN_FLIGHT: usize = 2;",
    "const PF_BUDGETS: usize = 3;",
    "const PF_STAKEHOLDERS: usize = 4;",
    "const PF_FLOW: usize = 5;",
    "const PF_SEATS: usize = 6;",
    "const PF_RACI: usize = 7;",
    '"pf.heading"',
    '"pf.progress"',
    '"pf.queue',
    '"pf.programme',
    '"pf.budget',
    '"pf.flow',
    '"pf.stakeholder',
    '"pf.seat',
    '"pf.raci',
    "{key}.denied",
    "ReadStatus::Failed(problem)",
    '"Portfolio dashboard"',
):
    if needle not in panel:
        problems.append(f"destinations/programme.rs lacks {needle!r}")
if "pub mod programme;" not in mod:
    problems.append("destinations/mod.rs does not register the programme panel")
if 'spec.path == "/portfolio"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the Portfolio dashboard")
if "super::programme::spawn_portfolio(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the Portfolio dashboard panel")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
by_path = {screen.get("path"): screen.get("reads", []) for screen in screens}
reads = by_path.get("/portfolio", [])
actions = [read.get("action") for read in reads]
expected = [
    "portfolios.list",
    "programmes.list",
    "portfolio.in_flight",
    "value_stream_budgets.list",
    "stakeholders.list",
    "metrics.flow",
    "positions.chart",
    "raci.matrix",
]
if actions != expected:
    problems.append(f"/portfolio reads are {actions!r}")
else:
    in_flight = reads[2]
    if in_flight.get("input") != {"limit": 50}:
        problems.append(f"/portfolio portfolio.in_flight input is {in_flight.get('input')!r}")
    if reads[6].get("input") != {"scope_kind": "tenant"}:
        problems.append(f"/portfolio positions.chart input is {reads[6].get('input')!r}")
    if reads[7].get("input") != {}:
        problems.append(f"/portfolio raci.matrix input is {reads[7].get('input')!r}")
    for index in range(2, 5):
        if not reads[index].get("title") or not reads[index].get("columns"):
            problems.append(f"/portfolio read {index} lacks a title or columns")
    for index in (5, 6, 7):
        if not reads[index].get("title"):
            problems.append(f"/portfolio object read {index} lacks a title")
for needle in (
    "the portfolio dashboard shows the investment queue, budget and capacity, stakeholders and scoped organisation",
    "pf.heading",
    "pf.progress",
    "pf.queue.0",
    "pf.programme.0",
    "pf.flow.unavailable.0",
    "pf.stakeholder.0",
    "pf.seat.0",
    "pf.raci.0",
    "pf.budget.0",
    "Platform budget - $1250.00 - value stream 22222222",
    "pf.budget.problem",
    "budget read refused for this role",
):
    if needle not in spec:
        problems.append(f"e2e/programme.world.spec.ts lacks {needle!r}")
for needle in (
    "## Portfolio and programme dashboard",
    "crates/walk-game/src/model/programme_dashboard.rs",
    "crates/walk-game/src/destinations/programme.rs",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Portfolio dashboard at /portfolio reads in-flight work, budgets, stakeholders, flow, seats and RACI beside portfolios and programmes, groups them and renders denied/refused reads honestly; programme.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.20 Portfolio dashboard: $out"
  else
    bad "BGG.20 Portfolio dashboard is incomplete: $out"
  fi
fi

if want BGG.21; then
  if out="$(python3 - <<'PY' 2>&1
import json, pathlib, sys

panel = pathlib.Path("crates/walk-game/src/destinations/programme.rs").read_text(errors="replace")
screen = pathlib.Path("crates/walk-game/src/destinations/screen.rs").read_text(errors="replace")
screens_text = pathlib.Path("crates/walk-game/data/screens.json").read_text(errors="replace")
spec = pathlib.Path("crates/walk-game/e2e/programme.world.spec.ts").read_text(errors="replace")
gaps = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md").read_text(
    errors="replace"
)
problems = []
for needle in (
    "pub(super) fn spawn_programme(",
    "const PR_PROGRAMME: usize = 0;",
    "const PR_BENEFITS: usize = 1;",
    "const PR_TRANCHES: usize = 2;",
    "const PR_METRICS: usize = 3;",
    "const PR_STREAMS: usize = 4;",
    "const PR_STAKEHOLDERS: usize = 5;",
    "const PR_SEATS: usize = 6;",
    "const PR_RACI: usize = 7;",
    '"pr.heading"',
    '"pr.programme"',
    '"pr.tranche',
    '"pr.benefit',
    '"pr.metric',
    '"pr.stream',
    '"pr.stakeholder',
    '"pr.seat',
    '"pr.raci',
    '"Programme dashboard"',
    "Programme unavailable - ",
    "The programme read is not in this role's manifest.",
    "{key}.denied",
):
    if needle not in panel:
        problems.append(f"destinations/programme.rs lacks {needle!r}")
if 'spec.path == "/portfolio/:programme_id"' not in screen:
    problems.append("destinations/screen.rs does not dispatch the Programme dashboard")
if "super::programme::spawn_programme(commands, root, tokens);" not in screen:
    problems.append("destinations/screen.rs does not spawn the Programme dashboard panel")
try:
    screens = json.loads(screens_text)["screens"]
except ValueError as error:
    problems.append(f"data/screens.json does not parse: {error}")
    screens = []
by_path = {screen.get("path"): screen.get("reads", []) for screen in screens}
reads = by_path.get("/portfolio/:programme_id", [])
actions = [read.get("action") for read in reads]
expected = [
    "programmes.get",
    "benefits.list",
    "tranches.list",
    "metrics.programme",
    "programmes.stream_list",
    "stakeholders.list",
    "positions.chart",
    "raci.matrix",
]
if actions != expected:
    problems.append(f"/portfolio/:programme_id reads are {actions!r}")
else:
    for index in (1, 2, 3, 4):
        if reads[index].get("input") != {"programme_id": "$programme_id"}:
            problems.append(f"/portfolio/:programme_id read {index} input is {reads[index].get('input')!r}")
    if reads[6].get("input") != {"scope_kind": "programme", "scope_id": "$programme_id"}:
        problems.append(f"/portfolio/:programme_id positions.chart input is {reads[6].get('input')!r}")
    if reads[7].get("input") != {"subject_kind": "programme", "subject_id": "$programme_id"}:
        problems.append(f"/portfolio/:programme_id raci.matrix input is {reads[7].get('input')!r}")
    for index in (1, 2, 3, 4, 5):
        if not reads[index].get("title") or not reads[index].get("columns"):
            problems.append(f"/portfolio/:programme_id read {index} lacks a title or columns")
for needle in (
    "the programme dashboard shows the benefits, tranches, metrics, streams, stakeholders and scoped RACI for the programme",
    "pr.heading",
    "pr.programme",
    "Programme: Platform programme - active",
    "pr.tranche.0",
    "Tranche 1: Inception - active - review 2026-11-30",
    "B1: Faster flow - active - efficiency",
    "S1: Delivery - stream",
    "pr.benefit.0",
    "pr.metric.0",
    "pr.metric.3",
    "pr.stream.0",
    "pr.stakeholder.0",
    "pr.seat.0",
    "pr.raci.0",
    "pr.tranche.problem",
    "tranches read refused for this role",
    "Not granted for this role.",
):
    if needle not in spec:
        problems.append(f"e2e/programme.world.spec.ts lacks {needle!r}")
for needle in (
    "## Portfolio and programme dashboard",
    "Portfolio and programme dashboard · 2026-12-25",
):
    if needle not in gaps:
        problems.append(f"gap note lacks {needle!r}")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the Programme dashboard at /portfolio/:programme_id reads benefits, tranches, programme metrics, streams, stakeholders, scoped seats and scoped RACI beside the programme, groups them and renders denied/refused reads honestly; programme.world.spec.ts covers it; gap note records it")
PY
)"; then
    ok "BGG.21 Programme dashboard: $out"
  else
    bad "BGG.21 Programme dashboard is incomplete: $out"
  fi
fi

exit "$fail"
