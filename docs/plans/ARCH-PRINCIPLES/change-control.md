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

The project is closed (2026-12-29, version 6, `measured_status: built`) and the scope baseline is
approved (`01a2bbb7-fc26-7930-a601-bf5c3e547851`, snapshot frozen). The closure change
`01a2c08e-6d9c-7a3e-9573-46358f567a4f` was requested and approved on 2026-12-29. This document
records the rule the project applies and the change register's state.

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

## 5. Live change-control facts (closed 2026-12-29)

| Fact | Value | Source |
|---|---|---|
| Approved baselines | scope `01a2bbb7-fc26-7930-a601-bf5c3e547851` (schedule `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost `01a2bbb8-2512-7cf4-a91c-627c2bb6b697`), snapshot frozen | `pm.get`, `baselines.list` |
| Charter asset | `01a2bbb7-c28a-7424-8506-02f34b1adbff` | `pm.get` |
| Gates | closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved | `pm.get` |
| Change register rows | closure change `01a2c08e-6d9c-7a3e-9573-46358f567a4f` approved | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/` |
| Scope baseline | approved in `project-wbs-baseline-registers.md` §4 | this pack |
| Owner decisions on the A3 re-baseline | recorded in the A3 plan (`owner_decisions`) | `docs/plans/architecture/a3-remediation-plan.json` |

## 6. What a change touches

A change updates, in the same act: the WBS row(s) it touches, the scope in/out lists (if changed),
the risk register, the dependency register and the artefact register (row versions). The closure
change `01a2c08e-6d9c-7a3e-9573-46358f567a4f` and its inputs and outputs are recorded under
`docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/`. The re-probed
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard 6,
rework 6, gate, closed-on-red).

## 7. Links

- WBS, baseline and registers: `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md`
- Artefact register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Live project: `01a29282-42d1-725f-b781-b520b50b6b6b`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
