# #1645 — a remedy the interruption cannot carry routes to ask

## What changed (409356cd9)

- `crates/actions/src/coach.rs` — `coach.remedy` applies the remedy's effect on a savepoint.
  The applicability refusals — `coach.no_run` (a flow interruption has no failed run to retry),
  `coach.no_process` (the failed run has no published process), `coach.no_active_lane`,
  `coach.no_waiting_lane`, and `card-move-not-allowed` (the card's board refuses the move) —
  are detected before the remedy row is written. For the class-implied remedy the run falls back
  to the human `ask`, which every interruption can carry; the remedy row records the refused
  class and its reason under `fallback_from`. A remedy the caller named explicitly keeps its
  refusal (the same reason, with no partial effect). Any other failure propagates unchanged.
- `crates/actions/tests/coach.rs` — REMEDY.1 (a transient triage on a flow interruption) and
  REMEDY.2 (a conveyor_defect triage on an intake card).

## Engine proof (at 409356cd9)

Run against real Postgres in a fresh container matching the repository's CI image
(`ci-public.yml`: `PG_IMAGE: postgres:19`, `postgres:19 -c fsync=off -c max_connections=300
--shm-size=1g`), via `cargo test -p conveyor-actions --test coach`; the coach actions, the
transaction, the board rules and the gates are the production code.

| Scenario | Command | Result |
|---|---|---|
| `@verify=REMEDY.1` | `cargo test -p conveyor-actions --test coach a_flow_interruption_routes_to_a_remedy_it_can_apply` | passed (in the binary's 35/35) |
| `@verify=REMEDY.2` | `cargo test -p conveyor-actions --test coach a_defect_triage_on_an_intake_card_routes_to_ask` | passed (in the binary's 35/35) |
| the whole coach suite | `cargo test -p conveyor-actions --test coach` | ok. 35 passed; 0 failed |

Observed on the failing path before the fix: `coach.remedy` returned `409 coach.no_run` (flow
interruption, transient) and `409 card-move-not-allowed: the matrix has no entry for intake`
(intake card, conveyor_defect), and the coach run died at its computed remedy step. After the
fix the same triages apply `ask` and record `fallback_from` with the refused class and reason.

## Live clause

The DoD's live clause — the coach v2 remedy step re-proven in a live run after the image rolls —
is recorded on the issue after the merge. The fallback is observable, not loud: the refused class
and its reason are recorded in the remedy's `fallback_from` detail, and a caller-named remedy
still returns the refusal. The issue itself notes the reject is expected to be rare.
