---
document: ARCH-PRINCIPLES/compliance-review
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: compliance-review
artifact_kind: compliance-review
phase: G
plateau: capability
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Phase-G compliance review (prepared, not recorded)

> **No Phase-G compliance review is recorded.** `architecture.reviews_list` for project
> `01a29282-42d1-725f-b781-b520b50b6b6b` returns `items: []`. The draft contract request
> `01a2b65a-cf52-71c9-8c50-31e84489f43a` carries `compliance_gate: {artefact: compliance_review,
> gate: null, phase: g, status: "pending-baseline (A4)"}`. This document prepares the evidence
> set; it records no level and claims no verdict.

## 1. Subject — not yet eligible

The subject of a Phase-G review is a **live, approved delivery contract**. None exists:
`architecture.contracts_list` returns only the draft `statement_of_architecture_work`
`01a2b65a-cf52-71c9-8c50-31e84489f43a` (`approval_id: null`, `approved_by: null`,
`approved_at: null`). There is also no approved scope baseline (`pm.get` baselines `[]`,
`baselines.list` `[]`) and no accepted WBS (`wbs.list` — all nodes `open`). The precondition for
the review is therefore unmet; tracked by #3873.

- **Live project:** `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b`, `active`,
  version 4, tranche 0, ADM phase `preliminary`, `measured_status` `proposed`.
- **Mandatory artefacts (preliminary / psa):** `principles_catalog`, `principle_derivation`,
  `principle_realization` (contract request `body.mandatory_artefacts`).
- **Declared outputs:** 18 (contract request `body.declared_outputs`); closure output
  `closure-review`.

## 2. Evidence to assemble

The 18 register rows of `docs/plans/ARCH-PRINCIPLES/artifact-register.md` with their live
references, the four acceptance scenarios and the receipt, the two approved architecture artefacts,
the approved principles catalogue, and the per-clause measurements in
`docs/plans/ARCH-PRINCIPLES/evidence.md`.

## 3. Evidence available today (measured)

| Item | Live / committed reference | Status |
|---|---|---|
| Principles catalogue PF-1 v5 | `architecture_artifact` `01a29265-dc42-7a32-9421-fda93f18518e` (document `01a2757c-9199-7578-9358-31365340f499`) | approved 2026-12-20 (catalogue.v5.json) |
| Snapshot and projection | `docs/architecture/principles/catalogue.v5.json`; `docs/SPEC_V2.md` §3 | agree; `check-principles.py` passes (ARCHPRINCIPLES.1) |
| Principle derivation diagram | `architecture_artifact` `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` | approved 2026-12-25 |
| Principle realization diagram | `architecture_artifact` `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` | approved 2026-12-25 |
| Acceptance proof | `acceptance/programme/ARCH-PRINCIPLES.toml`; `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` | 4/4 scenarios passed at source sha `843619a91a910b3b93a50eab876e2c3a9826dd12` |
| Delivery contract | none | not recorded |
| Scope baseline | none | not recorded |
| Phase-G review | none (`architecture.reviews_list` `[]`) | not recorded |

## 4. Level determination

**No level is recorded.** The closed set is `irrelevant`, `consistent`, `compliant`, `conformant`,
`fully_conformant`, `non_conformant`; a level may be recorded only through
`architecture.reviews_record` against a live delivery contract, by a distinct approver. This
prepared review records none.

What the evidence already supports, and what it does not:

- The principles catalogue and the two mandatory diagrams exist and are approved; the snapshot,
  SPEC §3 and the artefact agree; every AP-01…AP-33 entry has a derivation edge and an existing
  realization path; dual control on the artefact gate and the trace-link behaviour are proved.
- The delivery-record closure is absent: no approved delivery contract, no approved scope
  baseline, no Phase-G review, WBS not accepted, no closure gate.

## 5. What this document does not decide

- No waiver (none requested, none accepted).
- No owner, Board, SRO signature or verdict is manufactured.
- No closure: the closure review (`closure-review.md`) holds the project open.

## 6. Sign-off

| Role | Act | Decision | Live reference |
|---|---|---|---|
| programme-architect (preparer) | prepared the evidence set; does not approve | prepared | this document; `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| Architecture Board (reviewer) | review not recorded | — | `architecture.reviews_list` `[]` |
| distinct approver | not recorded | — | draft contract request `01a2b65a-cf52-71c9-8c50-31e84489f43a` (`approval_id: null`) |

## 7. Links

- Register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- Contract: `docs/plans/ARCH-PRINCIPLES/delivery-contract.md`; draft request `01a2b65a-cf52-71c9-8c50-31e84489f43a`
- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Closure review: `docs/plans/ARCH-PRINCIPLES/closure-review.md`
- Open anchors: #3873, #3874, #3875
