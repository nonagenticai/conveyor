---
document_id: "01a2759c-b7e6-701e-a8a0-c9a96bb95f7f"
version: 1
title: "Project registers — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "project-registers"
published_at: "2026-12-14T17:48:14.207588+00:00"
---

# Project registers — T20 Org charts, the chain of command and RACI

## Risks

From `docs/plans/T20/project-wbs-baseline-registers.md` §4.1, all open:

- **R-T20-1** a second role store grows beside `membership`/`tenant_role_scope` — owner programme-architect; the resolver reads position → meta-role → compiled scope, no action takes a position id where it takes a role, U2's refusal proves the withholding.
- **R-T20-2** the four charts drift via a stored structure — owner solution-architect; `positions.chart` is the only chart read, views are not tables.
- **R-T20-3** messaging becomes a chat — owner solution-architect; a note carries no assignment, a thread resolves into a card or an approval, a vacant seat is refused.
- **R-T20-4** the seed row and SPEC_V2 §12 disagree — owner programme-manager; both written in U6 in one PR, seed test validates, seed frozen.
- **R-T20-5** a delegation is forgotten into permanence — owner pmo-lead; `ends_at` mandatory, lapsed rows ignored.

## Issues

No live `register_item` row references T20 project `01a249bc-6380-7de8-bf09-8367397aa880` in `/tmp/u3-live/data/msp.json` (0 matches by key or id). The issues the evidence register names are evidence gaps, not register items: the live-Postgres apply of `0119`/`0121`/`0122`; U2's HTTP-transport proof; U5's Playwright execution and walk-route parity; U6's tranche-review copy; and the absent `docs/evidence/t20/` tree. Determination: no issue register row is recorded; each gap is tracked in `docs/plans/T20/evidence.md` "What evidence is still missing for closure".

## Assumptions

From §4.2: **A-T20-1** T0's `job`, `job_binding`, `job_authority` stay the principal/authority defaults; **A-T20-2** `meeting_attendance.delegated_from` remains the delegation vocabulary; **A-T20-3** the seed is frozen and T20's registration is a repository PR, never a publish; **A-T20-4** the live T20 row stays active at phase G through delivery; **A-T20-5** `0119`/`0121`/`0122` stay recorded in the ledger and are never edited; **A-T20-6** the one-active-human-member case U7 tests is representable through existing tenant actions with no tenancy change. If an assumption fails, the affected unit is re-estimated and the change request amends the baseline.

## Dependencies

From §4.3: **D-T20-1** T0 (job/authority, `0074` scoped-row pattern → U1, U2); **D-T20-2** T1 (scope chain, `board.project_id`, `card.assignee_id`/`job_binding_id` → U1, U4, U5); **D-T20-3** T2 (approval rows and the `approve` class → U7); **D-T20-4** T9 (artefact repository, standard categories, typed links → registration, closure); **D-T20-5** T10 (tranche review recording U6's T12 re-run); **D-T20-6** T19 (approval primitive, `delegated_from` → U2, U4, U7); **D-T20-7** P0 (engine untouched); **D-T20-8** T12 (accountable-seat acceptance re-run → U6, closure); **D-T20-9** #302 (close-gate evidence → 2.1, 2.2). A dependency that moves is a change under §5 and the touched WBS row is re-baselined.

## Benefits

The plan's `docs/plans/T20/msp-profile.md` §2 defines benefit profile **B7** (a commanded organisation with an accountable seat per benefit). The live `/tmp/u3-live/data/msp.json` carries 9 benefit profiles (B1–B6, B8 and others), and **none** has `project_id` `01a249bc-6380-7de8-bf09-8367397aa880` or reference `B7`. Determination: T20 has no live benefit profile row; B7 is a plan-level definition only, and its baseline, target and realisation measurement are **to record**. T12's re-run names the accountable seat per benefit (`docs/plans/T12/evidence.md` :41), but the realisation increment is not claimed.

## Changes

No live change item: `register_items` has 0 T20 rows, and no `change_item_id` or `CR-T20-00n` is recorded. The rule and the template are `docs/plans/T20/project-wbs-baseline-registers.md` §5 and `docs/plans/T20/change-control.md`; a change is one `change-request` document with driver, from → to, options, impact, decision (never the requester), implementation order, per-scenario acceptance and rollback. Determination: no change has been requested; corrections are versioned edits while the baseline is draft, and a post-approval change would be a new contract version.
