---
document: BLOG-PROGRAMME/compliance-review
version: 1
status: draft
project: BLOG-PROGRAMME
category: compliance-review
owner: quality-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Compliance review

## State on the live record

Read on 2026-12-30: the project is `active`, version 7. The scope, schedule and cost baselines are
approved (scope `01a2c1c8-29cf-7ae9-bd51-c8b932db8736`). The delivery contract
`01a2c215-667b-75b1-a38b-5fe53f47ab32` is live, approved on 2026-12-29. One Phase-G compliance review,
`01a2c215-88b1-7a48-b914-46be8009d8cc`, records the level `compliant` for that contract. The
`statement_of_intent` contract `01a2b65a-f579-7d31-a18e-c11e47c4026d` is still an unapproved draft.
All 18 WBS nodes are open, the four work packages and the deliverable included.

The review text records the open work packages as a deviation. This document adds no verdict to that
review. The A3 plan's compliance gate is:

| Field | Value |
|---|---|
| Artefact | `compliance_review` |
| Gate | the blog production seam publishes a commissioned article end to end |
| Phase | g |
| Status | `pending-baseline (A4)` |
| Mandatory artefacts | `compliance_review` |

## What a Phase-G review must find

A Phase-G compliance review of the delivered architecture must confirm:

1. The architecture contract (`statement_of_intent` `01a2b65a-f579-7d31-a18e-c11e47c4026d`,
   phase g) is approved by the Architecture Board. Not met on 2026-12-30: it was a draft.
2. The scope baseline for tranche 0 and requirements CON-01, RQ-08, RQ-13 is approved
   and frozen. Met on 2026-12-29.
3. The model-backed register `docs/architecture/blog-programme/manifest.json` and the live
   typed artefact rows (34, of which 19 approved) describe the delivered architecture.
4. The T0 work packages #3879, #3880, #3881, #3882 are accepted with their scenario receipt.
   Not met on 2026-12-30: `docs/plans/architecture/a3-remediation-plan.json` accepted 15 of the 69
   tranche-0 work packages, all 15 in the ARCH projects and none in this project.

## Gates met and not met

Every state in this table is as measured on 2026-12-30: the checks at `7a5d97c6b1` on the snapshot
`0233ef455d` of 2026-12-27, and "live" is the reading of 2026-12-30 above. A later commit or snapshot
needs a new measurement.

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest, scenarios and scope map | **NOT met** | `acceptance/programme/BLOG-PROGRAMME.toml`: the 7 scenarios are declared, but the scope map is empty because no scenario tests the whole subject of a scope item; the manifest lists the open gaps |
| Scenario-run receipt | **NOT met on 2026-12-30** | measured 2026-12-30 at `7a5d97c6b1`: BCPC.2 exit 1. `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json` recorded 7 of 7 passed, but its digests of the manifest and the proof harness did not match |
| CI evidence pin | **met** | the 7 Rust tests of svc-32.1 to .4 passed in run 52526366282 at `bded11bbf2` |
| Closure package (18 declared outputs) | **met (draft)** | `docs/plans/BLOG-PROGRAMME/` 16 documents |
| Capability gate | **met** | `BLOG-PROGRAMME-capability-gate` PASS |
| Approved scope baseline | **met live** | approved 2026-12-29; `BLOG-PROGRAMME-baseline` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Approved delivery contract | **met live** | approved 2026-12-29; `BLOG-PROGRAMME-contract` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Compliance review | **recorded live** | level `compliant`, 2026-12-29; `BLOG-PROGRAMME-review` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| WSJF inputs | **set live** | every live WBS node has the four inputs; `BLOG-PROGRAMME-wsjf` FAIL on 2026-12-30 at `7a5d97c6b1`, on the snapshot of 2026-12-27 |
| Work packages accepted | **NOT met** | all are open |
| Demo credit | **NOT met** | no accepted deliverable |
| Benefit measurement | **NOT met** | no benefit profile is bound to the project |

## Recommendation

Keep the project open. Repeat the Phase-G review when the work packages are accepted, the scope items
have scenarios and the receipt matches the manifest. None of these was so on 2026-12-30, and the
review was recorded on 2026-12-29.
