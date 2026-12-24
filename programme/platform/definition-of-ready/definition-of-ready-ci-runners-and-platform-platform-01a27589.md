---
document_id: "01a27589-77b2-7509-aea8-7b1105c35e20"
version: 1
title: "Definition of ready — CI, runners and platform (PLATFORM)"
project: "PLATFORM"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:32:39.447364+00:00"
---

# Definition of ready — CI, runners and platform (PLATFORM)

## Independent

The units are file-disjoint. #17 changes only `.github/workflows/ci-public.yml` and records its evidence on the issue; #16 reconciles issue state, branches and the sweep evidence with no product code; #526's batches are parts of one issue landing serially on `issue/526-u5a`. PLATFORM is a programme-level unit with no incoming blocker, and it sits outside the delivery dependency chain of the delivery projects.

## Negotiable

The outcome is fixed — a trustworthy CI verdict and a reworked, evidenced platform record. The mechanism was settled at delivery: #17's amendment of 2026-11-24 replaced the impossible private-workflow caller with the self-contained public mirror, a recorded scope move with its reason in the file header, not a silent one.

## Valuable

PLATFORM removes the gap the 2026-11-10 audit measured: a 40-run snapshot with 25 cancellations, 13 failures and zero successes, and a 102.2-minute run whose 75.1 minutes were queue. It maps to B1 — auditable decisions — because the unit protocol, the two-run CI budget and the acceptance manifest turn each delivery into dated, re-runnable evidence.

## Estimable

Every unit names its baseline SHA, its files and its verify command before work: #17 at `origin/main@a8c22f8e`, measured 2026-11-24; #526 at `main@7314a2d0`; the PLATFORM manifest at snapshot `81e9ec6d`. The plan's "Acceptance targets" give the measured budgets.

## Small

One issue is one branch and one PR; slices are commits on that branch. #17 is bounded by its own Definition of Done — no conveyor product code — and the repository's CI budget is two runs per issue. The 27 PLATFORM issues are separate units, not one batch.

## Testable

Every part carries a Given/When/Then scenario with a `Verify:`, and completion evidence is a command, result and SHA table, as #17's. The project-level test is executable: `acceptance/programme/PLATFORM.toml` discharged by `scripts/verify-project.py`, green at nine checks and zero failures on snapshot `81e9ec6d`.

## Dependencies

| Relation | Unit | Why | State at source |
|---|---|---|---|
| blocked-by | none | PLATFORM is a programme-level unit; `depends_on` is empty | measured 2026-11-24 |
| blocks | #22 | #17 P3 gates the merge-run tree-equality workflow change | open at #17's table, 2026-11-24 |
| related | #16 | the train run is the historical green baseline | open |
| related | #1 | the delivery protocol whose runs are the evidence | open |
| related | #8 | the deploy gate consumes the same archetype | open at #17's table |
| external | gitops-production | the private archetype is the gate source; its changes belong to its own queue | private repository, consumed by mirror |

## Notes

Reconstructed for the standard v4 Delivery set on 2026-11-28; the project's active state and its open residuals are the record's, not this document's.
