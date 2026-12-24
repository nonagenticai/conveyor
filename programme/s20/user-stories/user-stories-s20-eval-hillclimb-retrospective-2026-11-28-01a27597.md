---
document_id: "01a27597-0e02-71d5-b436-2b47a3e10e87"
version: 1
title: "User stories — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:41:06.840116+00:00"
---

# User stories — S20 Eval hillclimb (retrospective, Phase G)

## Personas

An eval owner sets the goal, the stopping condition and the plan sign-off; an analyzer principal, an agent over /mcp or a person, proposes one change per round; and a reviewer reads a winner with its held-out evidence attached. All three act through the same actions, and none of them — not the analyzer and not the reviewer — may set the climb's budget or move its split.

## Stories

As an eval owner, I want a signed plan carrying the goal, the will/won't-change table and the stopping condition, so that no round begins before the method's terms are fixed. As an analyzer, I want one round action that takes change_md, an optional patch and a falsifiable prediction, so that each change is one attributable hypothesis. As a reviewer, I want the climb to end with a per-round train/test table and a paired significance test, so that the winner is named by evidence rather than by memory.

## Scenarios

Given a climb whose plan is signed, when the first round is submitted, then it is queued as an eval_run row and no second job kind is created. Given two consecutive flat test deltas, when another content round is proposed, then it is refused until a five-bucket categorisation is supplied. Given a grader fix, when the regrade action runs, then a new run is written under the eval's current version and the comparison is re-run, never compared against the old scale.

## Verify

The gate suite proves the plan sign-off and the immovable split; the stall suite proves a fourth content round is refused; the regrade suite proves the new run is written and never in place; the compare suite proves a refusal across versions, graders or splits; the domain rules suite proves the keep or revert table; the cost suite proves no round runs without registered gates; and the final suite proves the report names the winner.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #14 — S20 — the climb cost/quality narrative and the cost-goal controls
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
- This document's published page: `docs/design/docs/output-01a22b2d-dbfa-740c-8a96-0118af42ad6f.html`.

## Notes

- Scope: the stories of S20 — Eval hillclimb; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
