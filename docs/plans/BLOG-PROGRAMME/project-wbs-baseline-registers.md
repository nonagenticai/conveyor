---
document: BLOG-PROGRAMME/project-wbs-baseline-registers
version: 1
status: draft
project: BLOG-PROGRAMME
category: project-wbs
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: project-wbs
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — WBS, scope baseline, registers and change control

This document satisfies the `project-wbs`, `project-baseline` and `project-registers` outputs of
the A3 plan. It records the live WBS read back from the record on 2026-12-28 and asserts no
approved baseline.

## 1. Status and authority

- Live project: `development_projects` `01a24d28-ff17-713e-9270-5e00b83ee86a`, status `draft`, version 6,
  tranche 0, ADM phase g, `measured_status` proposed.
- Plan: `docs/plans/blog/00-INDEX.md` (`plan_status` active); re-baseline:
  `docs/plans/architecture/a3-remediation-plan.json`.
- `pm.get` returns `baselines: []` and `gates: []`.

## 2. WBS

### 2.1 Live WBS (11 nodes: 9 phase, 2 milestone, all open)

| Node | Kind | Title |
|---|---|---|
| `01a24d28-ff82-7395-84dc-77a7c3ecb91b` | phase | Phase preliminary |
| `01a24d28-ffb5-7f41-b558-931cb3615267` | phase | Phase a |
| `01a24d28-ffe9-7284-9e8f-a36dd2a11782` | phase | Phase b |
| `01a24d29-001f-798b-a559-237b13ff5a88` | phase | Phase c |
| `01a24d29-0059-73a5-88a8-4018f5fdedb5` | phase | Phase d |
| `01a24d29-008d-7050-a138-95a7bc744e7b` | phase | Phase e |
| `01a24d29-00c1-7c8b-a7bb-e585e587ff13` | phase | Phase f |
| `01a24d29-00f5-789f-b662-9457d40948c2` | phase | Phase g |
| `01a24d29-0128-77fc-b07f-8c2b170a1e64` | phase | Phase h |
| `01a27f48-3792-70b7-8c98-6ec35955ff0b` | milestone | Wave B — Content & web publishing |
| `01a27f48-7cf9-7cf5-8532-f964b35ee831` | milestone | Wave D — Pull demand generation |

Every node's `status` is `open`.

### 2.2 A3 re-baseline WBS skeleton

- Phases 8556dd3c-7b5c-5bf1-9112-320eb2d5b799 (Architecture and contract) and 24afc130-b5d9-5473-adec-eb147cfe3cb1 (Delivery and closure).
- Work packages: `14dd8deb-0164-57fe-9386-81ba4cd792a3` (output `BLOG-PROGRAMME:architecture-design`, anchor #3879),
  `e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f` (output `BLOG-PROGRAMME:project-brief`, anchor #3880),
  `f1c8094c-a9c8-5220-86ba-12cfd4d057eb` (output `BLOG-PROGRAMME:evidence`, anchor #3881),
  `15a7ec2d-ac73-5925-bc0b-34ef82b96281` (output `BLOG-PROGRAMME:inception-analysis`, anchor #3882).
- Deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26` carrying the 18 declared outputs.

## 3. Baseline

No baseline is approved on the live record: `baselines.list` returns 0 rows. The scope baseline
draft: capability C-10 Marketing, requirements CON-01, RQ-08, RQ-13, 18 declared outputs,
tranche 0. WBS, scope, schedule and cost baselines are all **not recorded**.

## 4. Registers

| ID | Risk | Owner | Mitigation |
|---|---|---|---|
| R-BLOG-PROGRAMME-1 | P2 output commit provenance OPEN (53 outputs, 0 commit recorded) | programme-manager | tracked by #2918; never claimed discharged |
| R-BLOG-PROGRAMME-2 | WSJF value inputs are zero on 11 WBS nodes (`BLOG-PROGRAMME-wsjf` FAIL) | programme-manager | type the four WSJF inputs through the governed action |
| R-BLOG-PROGRAMME-3 | No approved scope baseline, contract or Phase-G review | programme-architect | approve the contract and baseline via #3879 |
| R-BLOG-PROGRAMME-4 | Scenario receipt recorded at design-pack snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` | programme-manager | refresh `scripts/ci/scenario_runs.py --project BLOG-PROGRAMME` at the merge SHA |

| ID | Assumption | If false |
|---|---|---|
| A-BLOG-PROGRAMME-1 | The A3 re-baseline (tranche 0, ADM g / hld) governs scope | re-baseline by change request |
| A-BLOG-PROGRAMME-2 | The existing `blog.*` family and workflows are reused unchanged | a content-contract change request |
| A-BLOG-PROGRAMME-3 | The website repository renders and owns the site build | adapter contract change request |

| ID | Dependency | Consumes |
|---|---|---|
| D-BLOG-PROGRAMME-1 | C-10 Marketing (AS-32 Blog) | the blog action family, tables and workflows |
| D-BLOG-PROGRAMME-2 | T6 verification ladder | review and separation-of-duties rules |
| D-BLOG-PROGRAMME-3 | T13 tool and credential governance | publish credentials and secrets |
| D-BLOG-PROGRAMME-4 | W1 publish → dist → deploy → retrieval acceptance | the retrieval proof shape |
