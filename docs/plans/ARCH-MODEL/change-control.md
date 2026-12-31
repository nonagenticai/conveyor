---
document: ARCH-MODEL/change-control
version: 1
status: draft
project: ARCH-MODEL
category: change-control
phase: A
plateau: PSA
owner: pmo-lead
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Change control

## 1. The rule

Once the scope baseline is approved live, a change to the WBS, the scope, the declared outputs or
the dependency typing is a **change request**, never an edit in place: an approved artefact is
superseded (version +1), never rewritten.

## 2. Current change register

The scope baseline is approved (`01a2bbb5-e770-776e-acc0-33ba7eff8c23`, snapshot frozen). The
closure change request `01a2c08e-31a9-7075-a799-256d3264855f` was requested and approved on
2026-12-29, together with the four registers (risk, issue, assumption, dependency). The project
closed on 2026-12-29 (version 6, `measured_status: built`).

## 3. Decisions already recorded that shaped the scope

| Decision | Date | Decision | Source |
|---|---|---|---|
| OD-27 | 2026-12-27 | Confirm the five ARCH-* projects in tranche 0 | `docs/plans/architecture/owner-decisions-2026-12-27.md`; `a3-remediation-plan.json` `owner_decisions` |
| OD-35 | 2026-12-27 | Fold Strategy contract into M8 / C-18 | same |
| A3 re-baseline | 2026-12-27 | ARCH-MODEL re-baselined: tranche 17 → 0, disposition `re-baselined`, requirements RQ-04, RQ-12 | `docs/plans/architecture/a3-remediation-plan.json` (`measured_at: 2026-12-27`) |

These are owner decisions recorded in the plan; the closure change
`01a2c08e-31a9-7075-a799-256d3264855f` is the approved change of this project.

## 4. The request

One change is one document in the `change-request` category, `CR-ARCHMODEL-00n`:

- the driver (an owner direction or a measured defect) and the from → to statement;
- why the accepted position no longer meets the direction, with sources;
- the options considered, with the chosen option named;
- the impact: scope, schedule, cost, benefit (or "no benefit claimed"), risk-register rows added
  and closed, affected contracts, decisions and typed artefacts;
- the decision: who decided, under what delegation or signature — never the requester;
- the implementation order, the acceptance evidence per scenario, and the rollback.

## 5. The decision and the re-baseline

The decision is recorded live through `changes.request` with the current `baseline_ref`; the
re-baseline is `projects.baseline` with that `change_id`. The decision is taken by a seat other
than the requester. A session prepares the evidence and the recommendation; it never signs for
the owner. If the baseline write refuses, the refusal is recorded against the current baseline
and the decision is made through the change — the gate is a decision point, not a workaround.

## 6. Register and pack updates

A change updates, in the same act: the WBS row(s) it touches, the scope lists (if changed), the
risk register (rows added and closed), the dependency register (rows re-typed) and the artefact
register (the rows' versions). The closure change
`01a2c08e-31a9-7075-a799-256d3264855f` and its inputs and outputs are recorded under
`docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-MODEL/`.

## 7. Residual open audit packages

The project closed on 2026-12-29. The re-probed receipt remains red on the programme-wide
standards-audit packages (product, artefact-standard 8, rework 10, gate, closed-on-red), which
remain open audit packages in `docs/evidence/rework/ARCH-MODEL.json`.

## Links

- Baseline and registers: `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-MODEL/artifact-register.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Owner decisions: `docs/plans/architecture/owner-decisions-2026-12-27.md`
- Anchors: #3868, #3869, #3870
