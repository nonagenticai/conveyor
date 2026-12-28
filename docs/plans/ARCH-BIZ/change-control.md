---
document: ARCH-BIZ/change-control
version: 1
status: draft
project: ARCH-BIZ
category: change-control
owner: pmo-lead
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: definition
---

# ARCH-BIZ — Change control

## The rule

While the pack is draft version 1 and no baseline is approved, corrections are versioned edits.
Once a baseline is approved live, a change to the WBS, the scope in/out lists, the dependency
typing or an approved artefact is a **change request**, never an edit in place: an approved
artefact is superseded (version +1), never rewritten.

## The request

One change is one `change-request` document carrying: the driver and the from → to statement;
why the accepted position no longer meets the direction; the options considered; the impact on
scope, schedule, cost, benefit, risk and dependency; the decision (a seat other than the
requester); the implementation order, the acceptance evidence per scenario and the rollback.

## The decision and the re-baseline

The decision is recorded through the governed change action against the current `baseline_ref`;
the re-baseline is `projects.baseline` with that `change_id`. A refusal (`human_only_gate`, 409)
is recorded against the current baseline and never worked around. No session signs for the owner.

## Current state (read 2026-12-28)

- No approved baseline exists (`baselines.list` returns 0 rows; `pm.get` `baselines` []), so the
  re-baseline rule has no live subject yet.
- The A3 re-baseline is recorded in the plan: `docs/plans/architecture/a3-remediation-plan.json`,
  disposition `re-baselined`, tranche 17 → 0, ADM phase b / plateau hld, requirement RQ-02,
  owner decision OD-27 confirming the five ARCH-* projects in tranche 0
  (`docs/plans/architecture/owner-decisions-2026-12-27.md`).
- No change-request row is asserted in this pack.

## Register and pack updates

A change updates, in the same act: the WBS rows it touches, the scope in/out lists, the risk and
dependency registers, the artefact register versions, and this change register. The change
register has no open row at this draft; the first `CR-ARCH-BIZ-001` is opened by whichever act
needs it, and its live id, decision and evidence are recorded then.

## Links

- Plan: `docs/plans/architecture/a3-remediation-plan.json`; `docs/plans/architecture/a3-rebaseline-2026-12-26.md`
- Registers: `docs/plans/ARCH-BIZ/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-BIZ/artifact-register.md`
- Owner decisions: `docs/plans/architecture/owner-decisions-2026-12-27.md`
