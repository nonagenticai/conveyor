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

## Current state (closed 2026-12-29)

- The scope baseline is approved (`01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`; schedule
  `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, cost `01a2bbb3-4567-7de8-aecd-10f9d61191f4`), so the
  re-baseline rule has a live subject.
- The closure change request `01a2c08d-f27c-7871-ac5f-66c5811291cf` was requested and approved
  on 2026-12-29 (tranche 0 authorised 2026-12-29T06:45:07Z, approval
  `01a2be9d-0570-7037-8742-6b108f65d81e`).
- The A3 re-baseline is recorded in the plan: `docs/plans/architecture/a3-remediation-plan.json`,
  disposition `re-baselined`, tranche 17 → 0, ADM phase b / plateau hld, requirement RQ-02,
  owner decision OD-27 confirming the five ARCH-* projects in tranche 0
  (`docs/plans/architecture/owner-decisions-2026-12-27.md`).
- The project closed on 2026-12-29 (version 6, `measured_status: built`).

## Register and pack updates

A change updates, in the same act: the WBS rows it touches, the scope in/out lists, the risk and
dependency registers, the artefact register versions, and this change register. The closure
change `01a2c08d-f27c-7871-ac5f-66c5811291cf` is the approved change of this project; its inputs
and outputs are recorded under
`docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-BIZ/`.

## Links

- Plan: `docs/plans/architecture/a3-remediation-plan.json`; `docs/plans/architecture/a3-rebaseline-2026-12-26.md`
- Registers: `docs/plans/ARCH-BIZ/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-BIZ/artifact-register.md`
- Owner decisions: `docs/plans/architecture/owner-decisions-2026-12-27.md`
