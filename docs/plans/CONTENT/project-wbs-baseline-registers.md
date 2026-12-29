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
the A3 plan. It records the live WBS read back from the record on 2026-12-28 and asserts no
approved baseline.

## 1. Status and authority

- Live project: `development_projects` `01a289d0-b16c-77b5-adc0-faad7e8b5ead`, status `active`, version 2,
  tranche 0, ADM phase a, `measured_status` proposed.
- Plan: `docs/plans/content-production.md` (`plan_status` planned); re-baseline:
  `docs/plans/architecture/a3-remediation-plan.json`.
- `pm.get` returns `baselines: []` and `gates: []`.

## 2. WBS

### 2.1 Live WBS (9 nodes: 9 phase, all open)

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

Every node's `status` is `open`.

### 2.2 A3 re-baseline WBS skeleton

- Phases 412be2b6-15fc-5a9e-b0ab-660a15abe9ea and f1239628-b1cc-5057-afe0-ce8d373d3abd.
- Work packages: `95abe964-c573-5ab7-82dc-0ce7861ac834` (output `CONTENT:architecture-design`, anchor #3896),
  `ca41a0f6-a36f-5175-b795-5b0462f8a493` (output `CONTENT:project-brief`, anchor #3897),
  `0fffd312-8f43-57a7-803b-d28da9d4a8e7` (output `CONTENT:inception-analysis`, anchor #3898).
- Deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f` carrying the 18 declared outputs.

## 3. Baseline

No baseline is approved on the live record: `baselines.list` returns 0 rows. The scope baseline
draft: capability C-12 Content production, requirements CON-01, RQ-08, 18 declared outputs,
tranche 0. WBS, scope, schedule and cost baselines are all **not recorded**.

## 4. Registers

| ID | Risk | Owner | Mitigation |
|---|---|---|---|
| R-CONTENT-1 | 4 mandatory artefact packages open (`CONTENT-artefact-standard` FAIL) | solution-architect | evidence the mandatory set through #3896 |
| R-CONTENT-2 | No approved scope baseline, contract or Phase-G review | solution-architect | approve the contract and baseline via #3896 |
| R-CONTENT-3 | WSJF value inputs are zero on the WBS (`CONTENT-wsjf` FAIL) | programme-manager | type the four WSJF inputs through the governed action |
| R-CONTENT-4 | Scenario receipt recorded at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` | programme-manager | refresh `scripts/ci/scenario_runs.py --project CONTENT` at the merge SHA |
| R-CONTENT-5 | CONTENT.1–3 CI evidence pins unrecorded | programme-manager | record pins when a CI run exists at the snapshot SHA |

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
