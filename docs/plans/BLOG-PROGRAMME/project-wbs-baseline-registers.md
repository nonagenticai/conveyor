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
the A3 plan. It records the live WBS and baselines as read on 2026-12-30.

## 1. Status and authority

- Live project: `development_projects` `01a24d28-ff17-713e-9270-5e00b83ee86a`, status `active`, version 7,
  tranche 0, ADM phase g, `measured_status` proposed.
- Plan: `docs/plans/blog/00-INDEX.md` (`plan_status` active); re-baseline:
  `docs/plans/architecture/a3-remediation-plan.json`.
- `pm.get` returns 3 baselines and 15 gates.

## 2. WBS

### 2.1 Live WBS (18 nodes: 11 phase, 2 milestone, 4 work package, 1 deliverable, all open)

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
| `01a2c1aa-11fc-7728-8823-9345f5cb9ff4` | phase | BLOG-PROGRAMME — Architecture and contract (ADM g, hld) |
| `01a2c1aa-1b5e-785f-9307-d649cce19961` | phase | BLOG-PROGRAMME — Delivery and closure |
| `01a2c1aa-5038-7adf-ab9a-1258d6376542` | work package | BLOG-PROGRAMME — architecture contract and scope baseline |
| `01a2c1aa-3a3e-7f2e-8016-1328f67b2448` | work package | BLOG-PROGRAMME — Video/render deferred (CON-01) |
| `01a2c1aa-66ea-7af2-9ce5-99f09b4ff966` | work package | BLOG-PROGRAMME — Every model call ledgered and budgeted (RQ-08) |
| `01a2c1aa-7c39-7a8c-b136-03421e345ca4` | work package | BLOG-PROGRAMME — Campaign is a regular MSP programme with SAFe projects (RQ-13) |
| `01a2c1aa-24a6-7f44-bd3a-6405fa566899` | deliverable | BLOG-PROGRAMME — Blog programme: declared outputs and accepted evidence |

Every node's `status` is `open`.

### 2.2 A3 re-baseline WBS skeleton (ids of the plan nodes)

- Phases 8556dd3c-7b5c-5bf1-9112-320eb2d5b799 (Architecture and contract) and 24afc130-b5d9-5473-adec-eb147cfe3cb1 (Delivery and closure).
- Work packages: `14dd8deb-0164-57fe-9386-81ba4cd792a3` (output `BLOG-PROGRAMME:architecture-design`, anchor #3879),
  `e2bf70f1-0b45-55ea-8d0b-d5a8a4d5dd3f` (output `BLOG-PROGRAMME:project-brief`, anchor #3880),
  `f1c8094c-a9c8-5220-86ba-12cfd4d057eb` (output `BLOG-PROGRAMME:evidence`, anchor #3881),
  `15a7ec2d-ac73-5925-bc0b-34ef82b96281` (output `BLOG-PROGRAMME:inception-analysis`, anchor #3882).
- Deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26` carrying the 18 declared outputs.

## 3. Baseline

Three baselines are approved and frozen on the live record, all taken on 2026-12-29:

- scope `01a2c1c8-29cf-7ae9-bd51-c8b932db8736`
- schedule `01a2c1c8-613f-757c-9269-d9665dfe1af7`
- cost `01a2c1c8-98a7-7b89-9dd6-a58018062463`

The A3 plan's scope for the project: capability C-10 Marketing, requirements CON-01, RQ-08, RQ-13, 18
declared outputs, tranche 0.

## 4. Registers

| ID | Risk | Owner | Mitigation |
|---|---|---|---|
| R-BLOG-PROGRAMME-1 | P2 output commit provenance OPEN (53 outputs, 0 commit recorded) | programme-manager | GitHub issue #2918 is closed, so the gap needs an open owner |
| R-BLOG-PROGRAMME-2 | The snapshot `0233ef455d` of 2026-12-27 is older than the baselines, contract, review and WSJF inputs of 2026-12-29, so their checks gave FAIL on 2026-12-30 at `7a5d97c6b1` | programme-manager | refresh the snapshot |
| R-BLOG-PROGRAMME-3 | CON-01, RQ-08, RQ-13 and the deliverable have no scenario (`BLOG-PROGRAMME-scope-coverage` FAIL on 2026-12-30 at `7a5d97c6b1`) | programme-architect | add scenarios for the open gaps in the manifest |
| R-BLOG-PROGRAMME-4 | On 2026-12-30 at `7a5d97c6b1` the scenario receipt was older than the manifest and the harness (BCPC.2 exit 1) | programme-manager | re-record with `scripts/ci/scenario_runs.py --project BLOG-PROGRAMME` after the last change of the manifest, the harness and the snapshot |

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
