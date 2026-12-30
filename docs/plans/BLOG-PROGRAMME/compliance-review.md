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

## State on the live record (read 2026-12-28)

`architecture.reviews_list` returns 0 compliance reviews for `BLOG-PROGRAMME`. No compliance review has
been performed, and none is claimed here. The A3 plan's compliance gate is:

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
   phase g) is approved by the Architecture Board.
2. The scope baseline for tranche 0 and requirements CON-01, RQ-08, RQ-13 is approved
   and frozen.
3. The model-backed register `docs/architecture/blog-programme/manifest.json` and the 29 live
   typed artefact rows (14 approved) cover the mandatory `compliance_review` artefact.
4. The T0 work packages #3879, #3880, #3881, #3882 are accepted with their scenario receipt.
   Not met today: `docs/plans/architecture/a3-remediation-plan.json` accepts 15 of the 69
   tranche-0 work packages, all 15 in the ARCH projects and none in this project.

## Gates met and not met

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest, scenarios and scope map | **NOT met** | `acceptance/programme/BLOG-PROGRAMME.toml`: the 7 scenarios are declared, but the scope map is empty because no scenario tests the whole subject of a scope item; the manifest lists the open gaps |
| Scenario-run receipt | **met (receipt)** | `docs/evidence/rework/BLOG-PROGRAMME/scenario-runs.json` |
| Closure package (18 declared outputs) | **met (draft)** | `docs/plans/BLOG-PROGRAMME/` 16 documents |
| Capability gate | **met** | `BLOG-PROGRAMME-capability-gate` PASS |
| Compliance review | **NOT met** | 0 compliance reviews on the live record |
| Approved scope baseline | **NOT met** | 0 baselines |
| Approved delivery contract | **NOT met** | the live contract is draft, unapproved |
| WSJF inputs | **NOT met** | 11 WBS nodes with zero value inputs |
| Demo credit | **NOT met** | no accepted deliverable |

## Recommendation

Record the Phase-G compliance review only after the Architecture Board approves the contract and
the scope baseline. Until then the project stays open on the record.
