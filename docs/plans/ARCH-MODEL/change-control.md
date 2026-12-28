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

While this set is draft version 1, corrections are versioned edits. Once the scope baseline is
approved live, a change to the WBS, the scope, the declared outputs or the dependency typing is a
**change request**, never an edit in place: an approved artefact is superseded (version +1),
never rewritten.

## 2. Current change register

**No change request is recorded, and none can be raised yet** — no approved scope baseline
exists to cite (`baselines.list` → `items: []`; `pm.get.baselines []`). The live record holds no
`project_register_item(kind='change')` for `01a29282-86e1-788b-8aaf-0b0dae1aa37d` from this
pack.

## 3. Decisions already recorded that shaped the scope

| Decision | Date | Decision | Source |
|---|---|---|---|
| OD-27 | 2026-12-27 | Confirm the five ARCH-* projects in tranche 0 | `docs/plans/architecture/owner-decisions-2026-12-27.md`; `a3-remediation-plan.json` `owner_decisions` |
| OD-35 | 2026-12-27 | Fold Strategy contract into M8 / C-18 | same |
| A3 re-baseline | 2026-12-27 | ARCH-MODEL re-baselined: tranche 17 → 0, disposition `re-baselined`, requirements RQ-04, RQ-12 | `docs/plans/architecture/a3-remediation-plan.json` (`measured_at: 2026-12-27`) |

These are owner decisions recorded in the plan; they are not change requests against a baseline
that does not exist.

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
register (the rows' versions). The change register has no open row at this draft; the first
`CR-ARCHMODEL-00n` is opened by whichever act needs it.

## 7. What is not claimed

- No approved baseline, change row, decision id or approval is asserted here.
- The recorded owner decisions in §3 are cited from the plan files, not from a change register.

## Links

- Baseline and registers: `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-MODEL/artifact-register.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Owner decisions: `docs/plans/architecture/owner-decisions-2026-12-27.md`
- Anchors: #3868, #3869, #3870
