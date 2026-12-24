---
document_id: "01a27588-abf3-71a0-969e-a5428965f3ce"
version: 1
title: "Definition of Done — T3 PM job"
project: "T3"
unit: "T3"
category: "definition-of-done"
published_at: "2026-12-14T17:31:44.586721+00:00"
---

# Definition of Done — T3 PM job

## Acceptance criteria

The `acceptance/programme/T3.toml` gate executes green: the project is closed; the scope,
schedule and cost baselines are approved by a distinct approver; the charter asset exists and
its gate is approved; the declared closure outputs are published; the delivery contract is live
and board-approved; the Phase-G review cites the standing delegation; the closure gate was
decided by an approver other than its requester; no waiver is expired; the PI cadence, plan,
objectives, WSJF inputs and demo credits exist; the retro produced a lesson; no open P0 remains;
the mandatory artefacts are evidenced; no P0/P1 rework package remains.

## Evidence at completion

The acceptance receipt (`verify-project.py --project T3`) at the deployed sha; the published
closure review; the change `01a2052e-5648…` authorising the deliverables' acceptance; the
delivery contract `01a2052f-29da-76c4-9bda-e45e0f408fe8` and its Phase-G review
`01a2052f-cc4e…`; the five accepted deliverables and five demo credits; the retrospective ADM
artefacts (Phase A–D) built from this record.

## Repo gate

`cargo fmt --all -- --check`, `cargo metadata --locked`, the repository's preflight, and the
PR's CI; the served-spec lock check.

## Merge and closure

Issue #74, one branch, one PR; the closure gate (`projects.close_request`) requested by the PM
and decided by a distinct approver; `projects.close` runs the full record; the tranche-3 review
reads the receipt at the snapshot's head sha.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #74 — T3 — PM job
  - #797 — T3/T13: the three tranche-3 P0 residuals — baseline guard, spend budget, write-verify
- This document's published page: `docs/design/docs/output-01a2221e-3cb5-71c7-98bf-5fb3005fc4c1.html`.
