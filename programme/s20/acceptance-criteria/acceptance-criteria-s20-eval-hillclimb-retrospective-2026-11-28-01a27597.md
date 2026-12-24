---
document_id: "01a27597-0d9f-7441-84ea-1e3ac9185b1e"
version: 1
title: "Acceptance criteria — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:41:05.874335+00:00"
---

# Acceptance criteria — S20 Eval hillclimb (retrospective, Phase G)

## Scenarios

Eight scenarios, one per suite the slice plan's gate names: one table is RLS-forced and the climb has no spend column; no climb can redraw the split; no round runs before the plan is signed; a grader fix re-grades into a new run; comparison refuses across versions, graders or splits; the domain's keep and revert rules hold; a fourth content round against the same wall is refused; no cost round runs without registered gates; and the final report names the winner.

## Verify commands

The exact targets are eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk and eval_final, run against a throwaway Postgres the tests migrate themselves, plus the served OpenAPI lock check. The gate's original text wraps these in a local build command the owner retired on 2026-11-20; the executable compile and lint route today is the repository's GitHub-hosted preflight workflow.

## Results

At the 2026-11-28 snapshot the record marks the project measured built and the tree carries migrations/0029_s20_eval_climb_report.sql, crates/domain/src/eval/climb.rs, crates/store/src/eval/climb.rs and crates/actions/src/eval/climbs.rs, with all eight suites present. No exit code is archived for a fresh re-run in this pack, so the result of record is the snapshot's measured status rather than a captured green line.

## Status

Met for the delivered tree, on the record's measured-built status. The re-close is conditioned on the sponsoring group's authorisation of tranche 9, which clears the P0 project_in_unauthorised_tranche:S20; until then the closure review is the evidence and the close is not asserted ahead of that decision. One P1, closed_without_closure_review, is resolved by the closure review this pack supplies.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #14 — S20 — the climb cost/quality narrative and the cost-goal controls
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
- This document's published page: `docs/design/docs/output-01a22b2e-03cd-702d-83e9-d8429664b8b6.html`.
