---
document: CONTENT/project-wbs-baseline-registers
version: 1
status: draft
project: CONTENT
category: project-wbs
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: project-wbs
phase: a
plateau: psa
---

# CONTENT — Content production — WBS, scope baseline, registers and change control

This document satisfies the `project-wbs`, `project-baseline` and `project-registers` outputs of
the A3 plan. It records the live WBS and baselines as read on 2026-12-30.

## 1. Status and authority

- Live project: `development_projects` `01a289d0-b16c-77b5-adc0-faad7e8b5ead`, status `active`, version 3,
  tranche 0, ADM phase a, `measured_status` proposed.
- Plan: `docs/plans/content-production.md` (`plan_status` planned); re-baseline:
  `docs/plans/architecture/a3-remediation-plan.json`.
- `pm.get` returns 3 baselines and 19 gates.

## 2. WBS

### 2.1 Live WBS (15 nodes: 11 phase, 3 work package, 1 deliverable, all open)

| Node | Kind | Title |
|---|---|---|
| `01a2b632-100f-732b-be7a-288ee3be42d3` | phase | Phase preliminary |
| `01a2b632-1028-7adb-8071-decc9f312ff0` | phase | Phase a |
| `01a2b632-1042-7110-a134-abf4a555c914` | phase | Phase b |
| `01a2b632-105b-7947-a399-aa136b6c6c59` | phase | Phase c |
| `01a2b632-1074-7daa-adad-78c60653d104` | phase | Phase d |
| `01a2b632-108f-7426-bfcf-1f3b5ecfff7e` | phase | Phase e |
| `01a2b632-10a7-7790-b4d1-28d89594b6ed` | phase | Phase f |
| `01a2b632-10c0-77a2-bd56-36f0d6ca2d67` | phase | Phase g |
| `01a2b632-10d9-7ab7-9a64-4fc6dda8ef94` | phase | Phase h |
| `01a2c1aa-9f01-719d-be3d-dfb492a357ab` | phase | CONTENT — Architecture and contract (ADM a, psa) |
| `01a2c1aa-a874-71ae-84ec-aba5798f56e9` | phase | CONTENT — Delivery and closure |
| `01a2c1aa-dc87-74e7-8b2e-4390a6279365` | work package | CONTENT — architecture contract and scope baseline |
| `01a2c1aa-c6a5-7058-acdd-09ce46c0fc08` | work package | CONTENT — Video/render deferred (CON-01) |
| `01a2c1aa-f792-7039-b0e0-2c2b77882533` | work package | CONTENT — Every model call ledgered and budgeted (RQ-08) |
| `01a2c1aa-b191-71b6-b68b-54a6a8a0d6f1` | deliverable | CONTENT — Content production: declared outputs and accepted evidence |

Every node's `status` is `open`.

### 2.2 A3 re-baseline WBS skeleton (ids of the plan nodes)

- Phases 412be2b6-15fc-5a9e-b0ab-660a15abe9ea and f1239628-b1cc-5057-afe0-ce8d373d3abd.
- Work packages: `95abe964-c573-5ab7-82dc-0ce7861ac834` (output `CONTENT:architecture-design`, anchor #3896),
  `ca41a0f6-a36f-5175-b795-5b0462f8a493` (output `CONTENT:project-brief`, anchor #3897),
  `0fffd312-8f43-57a7-803b-d28da9d4a8e7` (output `CONTENT:inception-analysis`, anchor #3898).
- Deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f` carrying the 18 declared outputs.

## 3. Baseline

Three baselines are approved and frozen on the live record, all taken on 2026-12-29:

- scope `01a2c1c9-3930-746d-9149-c6aa50ff0577`
- schedule `01a2c1c9-5864-797c-9329-a1e591cd3ccb`
- cost `01a2c1c9-7797-7a81-b673-2cf0c87b3478`

The A3 plan's scope for the project: capability C-12 Content production, requirements CON-01, RQ-08, 18
declared outputs, tranche 0.

## 4. Registers

| ID | Risk | Owner | Mitigation |
|---|---|---|---|
| R-CONTENT-1 | All 13 scenarios pass in tests when no content package is delivered to its channel | solution-architect | add a scenario that fails until one is |
| R-CONTENT-2 | RQ-08 has no scenario and CON-01 only a partial one (`CONTENT-scope-coverage` FAIL on 2026-12-30 at `7a5d97c6b1`) | solution-architect | add scenarios for the open gaps in the manifest |
| R-CONTENT-3 | The snapshot `0233ef455d` of 2026-12-27 is older than the baselines, contract, review and WSJF inputs of 2026-12-29, so their checks gave FAIL on 2026-12-30 at `7a5d97c6b1` | programme-manager | refresh the snapshot |
| R-CONTENT-4 | On 2026-12-30 at `7a5d97c6b1` the scenario receipt was older than the manifest and the harness (BCPC.2 exit 1) | programme-manager | re-record with `scripts/ci/scenario_runs.py --project CONTENT` after the last change of the manifest, the harness and the snapshot |
| R-CONTENT-5 | The CI evidence pin binds only the files that it lists | programme-manager | record a new pin from a CI run when a listed file changes |

| ID | Assumption | If false |
|---|---|---|
| A-CONTENT-1 | The A3 re-baseline (tranche 0, ADM a / psa) governs scope | re-baseline by change request |
| A-CONTENT-2 | Channel specifics stay on W1, BLOG-PROGRAMME, M5A, M5T, M5V, M4 and M8 | channel ownership change request |
| A-CONTENT-3 | The `websites` repository renders the emitted adapter contract | adapter contract change request |

| ID | Dependency | Consumes |
|---|---|---|
| D-CONTENT-1 | W1 page spec `/1` and `site.publish_page` seam | extended to `/2`, kept unchanged |
| D-CONTENT-2 | BLOG-PROGRAMME blog actions and tables | reused unchanged |
| D-CONTENT-3 | M4 `email.send` and suppression | newsletter channel send |
| D-CONTENT-4 | M5V video studio | video-input hand-off (no render in CONTENT) |
