---
document_id: "01a280f6-2936-74f9-ab9c-86e625cb4c07"
version: 1
title: "Epic — P0 Programme definition — vision, blueprint, plan and project briefs"
project: "P0"
unit: "P0"
category: "epic"
published_at: "2026-12-16T22:26:00.523519+00:00"
---

# Epic — P0 Programme definition — vision, blueprint, plan and project briefs

## Epic

The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded.

The project row `01a1dcb8-d24b-76de-b901-56fd56e001bc` is `active` at version 20 (tranche 0, phase Preliminary). Programme-level unit (plan: docs/plans/P0-programme-definition.md)

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| `P0-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |
| `P0-benefit-baseline` | the programme's six benefit baselines are measured | `benefit_baseline` |

## Enablers

- Execution: `acceptance/programme/P0.toml` binds the manifest's clauses to the named checks; the receipt `docs/evidence/rework/P0.json` records the live read-back.

- Acceptance manifest: `acceptance/programme/P0.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23f9c-35cd-7740-97bd-85da39b0fb49` (version 2, status `live`).

- Phase-G compliance review `01a2800d-f954-7b26-bc84-89bf4f56b96b` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 202 outputs for `P0` across 67 categories (acceptance-criteria, adm-profile, adr-register, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, architecture-principles, artifact-standard, benefit-profile, benefits-diagram, benefits-map, ...).

- Evidence: `docs/evidence/rework/P0.json` and `docs/evidence/rework/P0/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 5 |
| Job size | 15 |
| **WSJF** | **(8 + 8 + 5) / 15 = 1.4** |

The inputs are 1 accepted WBS deliverable(s): `01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7` — Programme definition and architecture capability.


## Links

- Plan: `docs/plans/P0-programme-definition.md`.

- Acceptance: `acceptance/programme/P0.toml`, evidence `docs/evidence/rework/P0.json`.

- Issues: #120, #121, #122.

- Review and contract: review `01a2800d-f954-7b26-bc84-89bf4f56b96b`, contract `01a23f9c-35cd-7740-97bd-85da39b0fb49`.
