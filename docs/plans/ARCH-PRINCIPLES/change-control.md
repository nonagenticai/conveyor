---
document: ARCH-PRINCIPLES/change-control
version: 1
status: draft
project: ARCH-PRINCIPLES
category: change-control
phase: Preliminary
plateau: definition
owner: pmo-lead
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Change control

## 1. Status

The project has **no approved baseline** (`pm.get` `baselines: []`, `baselines.list` `items: []`),
so no change against an approved baseline exists yet. The live record carries no change register
item for this project. This document records the rule the project applies once the baseline is
approved and the change register's current (empty) state.

## 2. The rule

Once the scope baseline is approved, a change to the WBS, the scope in/out lists, an approved
artefact or the dependency typing is a **change request**, never an edit in place. An approved
artefact is superseded (version +1), never rewritten. A correction while the set is draft is a
versioned edit made through review.

## 3. The request

One change is one document in the `change-request` category, `CR-ARCH-PRINCIPLES-00n`, carrying:

- the driver (an owner direction or a measured defect) and the from → to statement;
- why the accepted position no longer meets the direction, with sources;
- the options considered, each assessed, with the chosen option named;
- the impact: scope, schedule, cost, benefit (or "no benefit claimed"), risk-register rows added
  and closed, affected contracts, decisions and typed artefacts;
- the decision: who decided, under what delegation or signature — never the requester;
- the implementation order, the acceptance evidence per scenario, and the rollback.

A rollback is itself a change request with its own evidence.

## 4. The decision and the re-baseline

The decision is recorded live through `changes.request` with the current `baseline_ref`; the
re-baseline is `projects.baseline` with that `change_id`, as the engine's `baseline_change_guard`
requires. The decision is taken by a seat other than the requester — the Board or the SRO, as the
affected artefact's review assigns. A session prepares the evidence and the recommendation; it
never signs for the owner. If the baseline write refuses (`human_only_gate`, 409), the refusal is
recorded against the current baseline and the decision is made through the change.

## 5. Live change-control facts

| Fact | Value | Source |
|---|---|---|
| Approved baselines | none | `pm.get`, `baselines.list` |
| Charter asset | null | `pm.get` |
| Gates | none | `pm.get` |
| Change register rows | none | `pm.get` |
| Scope baseline | draft in `project-wbs-baseline-registers.md` §4 | this pack |
| Owner decisions on the A3 re-baseline | recorded in the A3 plan (`owner_decisions`) | `docs/plans/architecture/a3-remediation-plan.json` |

## 6. What a change touches

A change updates, in the same act: the WBS row(s) it touches, the scope in/out lists (if changed),
the risk register, the dependency register and the artefact register (row versions). The change
register has no open row today; the first `CR-ARCH-PRINCIPLES-00n` is opened by whichever act
needs it, and its live id, decision and evidence are recorded then.

## 7. Links

- WBS, baseline and registers: `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Live project: `01a29282-42d1-725f-b781-b520b50b6b6b`
- Open anchors: #3873, #3874, #3875
