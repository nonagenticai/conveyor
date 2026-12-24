---
document_id: "01a27597-0b0e-7232-8127-becfa74815da"
version: 1
title: "Definition of done — S20 Eval hillclimb (retrospective, 2026-11-28)"
project: "S20"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:41:03.664289+00:00"
---

# Definition of done — S20 Eval hillclimb (retrospective, Phase G)

## Acceptance criteria

One row per scenario: the eight suites of the slice plan's gate — schema, gate, regrade, compare, domain rules, stall, cost and final — plus the served lock check; the nine authored documents with their required headings; and the two corrected closure strings. The pack is done only when every row is green at the pinned snapshot, with the P0 tranche package named as the one row this pack cannot clear.

## Evidence at completion

The content checker's pass at the pinned 2026-11-28 snapshot, the factory's receipt with one row per manifest check, and the record's measured-built status for the project. The tree facts carried as evidence are migrations/0029_s20_eval_climb_report.sql, the three modules and the eight suite targets. No retired command is claimed as run and no exit code is invented.

## Repo gate

The docs-only change must pass the repository's design and data checks and the GitHub-hosted preflight at the exact pull-request head; a bare local compiling gate is not the route, because the owner retired it on 2026-11-20. The unit is one branch, one pull request and one merge, with the content checker green before the pull request opens rather than used as a probe.

## Merge and closure

One pull request carries the pack and closes the issue once the gate is green. The project is re-closed through its own closure gate after the sponsoring group authorises tranche 9 and the P0 project_in_unauthorised_tranche:S20 clears. The closure review is the declared closure-review output, and the project-brief and evidence outputs the project's meta.expected_outputs declares are published with it.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #14 — S20 — the climb cost/quality narrative and the cost-goal controls
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
- This document's published page: `docs/design/docs/output-01a22b2e-520b-74b4-9443-eda8f2f9f130.html`.
