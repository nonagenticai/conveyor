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

## State on the live record (read 2026-12-28)

`architecture.reviews_list` returns 0 compliance reviews for CONTENT. No compliance review has been
performed, and none is claimed here. The A3 plan's compliance gate is:

| Field | Value |
|---|---|
| Artefact | `compliance_review` |
| Gate | a tenant brief becomes a reviewed, evidence-backed, channel-neutral content package that passes deterministic checks and browser QA and is delivered through one governed path to its channel adapter |
| Phase | g |
| Status | `pending-baseline (A4)` |
| Mandatory artefacts | `driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map` |

## What a Phase-G review must find

1. The architecture contract (statement of architecture work) is approved by the Architecture
   Board; the live record holds 0 contracts today.
2. The scope baseline for tranche 0 and requirements CON-01, RQ-08 is approved
   and frozen.
3. The four mandatory artefacts are evidenced and bound to the model-backed register
   `docs/architecture/content/manifest.json` (8 models, 11 artefacts, 4 processes).
4. The T0 work packages #3896, #3897, #3898 are accepted with their scenario receipt.
   Not met today: `docs/plans/architecture/a3-remediation-plan.json` accepts 15 of the 69
   tranche-0 work packages, all 15 in the ARCH projects and none in this project.

## Gates met and not met

| Gate | State | Evidence |
|---|---|---|
| Acceptance manifest, scenarios and scope map | **NOT met** | `acceptance/programme/CONTENT.toml`: the 13 scenarios are declared, but the scope map is empty because no scenario tests the whole subject of a scope item; the manifest lists the open gaps |
| Scenario-run receipt | **met (receipt)** | `docs/evidence/rework/CONTENT/scenario-runs.json` |
| Closure package (18 declared outputs) | **met (draft)** | `docs/plans/CONTENT/` 16 documents |
| Compliance review | **NOT met** | 0 compliance reviews on the live record |
| Approved scope baseline | **NOT met** | 0 baselines |
| Approved delivery contract | **NOT met** | 0 live contracts |
| Mandatory artefacts | **NOT met** | 4 mandatory artefact packages open (`CONTENT-artefact-standard` FAIL) |
| CI evidence pins CONTENT.1–3 | **NOT met** | no CI evidence pin recorded at the design-pack snapshot SHA |

## Recommendation

Record the Phase-G compliance review only after the Architecture Board approves the contract and
the scope baseline and the mandatory artefacts are evidenced. Until then the project stays open
on the record.
