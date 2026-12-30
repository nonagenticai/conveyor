---
document: CONTENT/compliance-review
version: 1
status: draft
project: CONTENT
category: compliance-review
owner: quality-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: a
plateau: psa
---

# CONTENT — Content production — Compliance review

## State on the live record

Read on 2026-12-30: the project is `active`, version 3. The scope, schedule and cost baselines are
approved (scope `01a2c1c9-3930-746d-9149-c6aa50ff0577`). The delivery contract
`01a2c217-0120-7c92-8c8e-53ac0431f225` is live, approved on 2026-12-29. One Phase-G compliance review,
`01a2c217-24f1-7f8f-a751-6b633042ebb8`, records the level `compliant` for that contract. The
`statement_of_architecture_work` contract `01a2b65b-43b6-71bf-8f16-218c7c3abf33` is still an unapproved
draft. The four mandatory artefacts are approved. All 15 WBS nodes are open, the three work packages
and the deliverable included.

The review text records as deviations that the work packages were open and that the acceptance receipt
of 2026-12-28 was red. This document adds no verdict to that review. The A3 plan's compliance gate is:

| Field | Value |
|---|---|
| Artefact | `compliance_review` |
| Gate | a tenant brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to its channel adapter |
| Phase | g |
| Status | `pending-baseline (A4)` |
| Mandatory artefacts | `driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map` |

## What a Phase-G review must find

1. The architecture contract (statement of architecture work) is approved by the Architecture
   Board. Not met on 2026-12-30: it was a draft.
2. The scope baseline for tranche 0 and requirements CON-01, RQ-08 is approved
   and frozen. Met on 2026-12-29.
3. The four mandatory artefacts are evidenced and bound to the model-backed register
   `docs/architecture/content/manifest.json` (8 models, 11 artefacts, 4 processes). The four artefacts are approved on the live record; their
   binding to the register is not checked here.
4. The T0 work packages #3896, #3897, #3898 are accepted with their scenario receipt.
   Not met on 2026-12-30: `docs/plans/architecture/a3-remediation-plan.json` accepted 15 of the 69
   tranche-0 work packages, all 15 in the ARCH projects and none in this project.

## Gates met and not met

Every state in this table is as measured on 2026-12-30: the checks at `7a5d97c6b1` on the snapshot
`0233ef455d` of 2026-12-27, and "live" is the reading of 2026-12-30 above. A later commit or snapshot
needs a new measurement.

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest, scenarios and scope map | **NOT met** | `acceptance/programme/CONTENT.toml`: the 13 scenarios are declared, but the scope map is empty because no scenario tests the whole subject of a scope item; the manifest lists the open gaps |
| Scenario-run receipt | **NOT met on 2026-12-30** | measured 2026-12-30 at `7a5d97c6b1`: BCPC.2 exit 1. `docs/evidence/rework/CONTENT/scenario-runs.json` recorded 13 of 13 passed, but its digests of the manifest and the proof harness did not match |
| CI evidence pin | **met** | the 26 Rust tests of CONTENT.1–11 and .13 passed in merge_group run 52672690626 at `ccadabac0b` |
| Closure package (18 declared outputs) | **met (draft)** | `docs/plans/CONTENT/` 16 documents |
| Mandatory artefacts | **met live** | the 4 mandatory artefacts are approved; `CONTENT-artefact-standard` PASS |
| Approved scope baseline | **met live** | approved 2026-12-29; `CONTENT-baseline` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Approved delivery contract | **met live** | approved 2026-12-29; `CONTENT-contract` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Compliance review | **recorded live** | level `compliant`, 2026-12-29; `CONTENT-review` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| WSJF inputs | **set live** | every live WBS node has the four inputs; `CONTENT-wsjf` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Work packages accepted | **NOT met** | all are open |
| Demo credit | **NOT met** | no accepted deliverable |
| Benefit measurement | **NOT met** | no benefit profile is bound to the project |

## Recommendation

Keep the project open. Repeat the Phase-G review when the work packages are accepted, the scope items
have scenarios and the receipt matches the manifest. None of these was so on 2026-12-30, and the
review was recorded on 2026-12-29.
