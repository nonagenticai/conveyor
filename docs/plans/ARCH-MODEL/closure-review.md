---
document: ARCH-MODEL/closure-review
version: 1
status: prepared
project: ARCH-MODEL
category: closure-review
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Closure review (prepared; closure gate NOT met)

> **Live state and evidence (read 2026-12-28, after this review was prepared).** The live record carries the approved charter (asset `01a2bbb5-b11d-7c4f-b062-f7bb9ec28667`, gate `01a2bbb5-b233-71f4-9c2a-7edf9caa4ac6`), the approved scope, schedule and cost baselines (`01a2bbb5-e770-776e-acc0-33ba7eff8c23`, `01a2bbb5-fc48-796c-8353-45a651b88e70`, `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`), the Architecture Board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb` on the live delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (v2, declaring `architecture.*` enacting actions) and its Phase-G compliance review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent). The scenario-run receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json` records every declared scenario passed (exit 0); its `source_sha`, `recorded_at` and `snapshot.git_sha` are the receipt's own fields. Re-probed against a fresh live snapshot at `01b1dd7993fc49a4d125b12f2fc19f737469fded` (manifest generated 2026-12-28T11:13:06Z): `docs/evidence/rework/ARCH-MODEL.json` now records `ARCH-MODEL-baseline`, `ARCH-MODEL-contract` and `ARCH-MODEL-review` as PASS and 6 failures remain (wsjf, demo-credits, artefact-standard, rework, scope-coverage, gate); scope-coverage also reports the scenario-run receipt recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` as stale for this snapshot. The receipt is regenerated once at the final head. The WBS work packages stay open until PR #4338 merges: work-package acceptance needs the merged PR number and merge SHA. The closure gate stays closed: tranche 0 is planned and the tranche exit gate requires every tranche-0 member receipt green at the head sha. Recommendation unchanged: do not close. Evidence: `docs/evidence/architecture-buildout/arch-closure-2026-12-28/`.


Prepared 2026-12-28 from the live record read back with `conveyor-ctl` and from the committed
acceptance manifest, proof harness and scenario receipt. Every id below is read back from the
live record or from a committed file; nothing is inferred. This review records the honest state:
the project is **not closed**, and the gates below are **not met**.

## Project state (as read before the live acts; superseded by the live state note above)

| Fact | Value |
|---|---|
| Live project record | `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — key ARCH-MODEL, status `active`, version 4 |
| Tranche / ADM phase / plateau | tranche 0, ADM phase `a`, plateau `psa`, `measured_status: proposed` |
| Capability / requirements | C-18 Strategy and motivation modelling; RQ-04, RQ-12 |
| `pm.get` | `baselines: []`, `charter_asset_id: null`, `gates: []` |
| Contract | one draft `statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61`, approval null |
| Architecture artefacts | 0 — `architecture.artifacts_list` → `items: []` |
| Reviews | 0 — `architecture.reviews_list` → `items: []` |
| Baselines | 0 — `baselines.list` → `items: []` |
| Waivers | 0 — `architecture.waivers_list` → `items: []` |
| WBS | 19 nodes (9 phase, 3 milestone, 7 work_package), all `open` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 plan `docs/plans/architecture/a3-remediation-plan.json` |

## Gate state — honest (as read before the live acts; superseded by the live state note above)

| Gate | State | Evidence |
|---|---|---|
| Acceptance scenarios (ARCHMODEL.1–6) | **met** (offline, at HEAD) | receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`, 6/6 passed, exit 0 (the receipt's own `source_sha` field); `arch_projects_closure_package.sh ARCP.2` exits 0 |
| Project row recorded | **met** | `projects.get` → active, version 4 |
| Approved scope baseline | **NOT met** | `baselines.list` → `items: []`; `pm.get.baselines []` |
| Approved delivery contract | **NOT met** | no `delivery_contract` row; only the draft SoAW `01a2b65a-…`, `approval_id: null` |
| Approved artefacts for the 4 mandatory types (driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map) | **NOT met** | `architecture.artifacts_list` → `items: []` |
| Phase-G compliance review | **NOT met** | `architecture.reviews_list` → `items: []` |
| WBS acceptance | **NOT met** | all 19 live WBS nodes `open`; milestone acceptance `met: false` |
| Closure gate | **NOT met** | none of the owner/live-record gates above is met; no closure gate recorded |

The manifest's 12 gate checks (`acceptance/programme/ARCH-MODEL.toml`) were not all measured in
this session; the measured ones and their states are in `definition-of-done.md` § Gate-check DoD.

## Open items

The open items are the tracked work-package anchors on GitHub (state OPEN, read 2026-12-28):

| Anchor | Work package | wp uuid | Requirement |
|---|---|---|---|
| #3868 | architecture contract and scope baseline | `d0cac381-d29d-5c8a-b1d8-5ec11fb91223` | RQ-04 |
| #3869 | Requirements Catalog types and trace links (RQ-04) | `37224e68-b927-58c9-aa46-c726de7e23c8` | RQ-04 |
| #3870 | Strategy claim evidence and person approval (M8) (RQ-12) | `14c49271-ff54-580b-bff4-5e7418191ee1` | RQ-12 |

Also open on the live record: the 7 live WBS work packages P4.M1.1 … P4.M3.3 (`wbs.list`), the
three milestones M1–M3 with acceptance criteria `met: false`, and the A3 phases `d900aeca-…` and
`e5304885-…`.

## What closing ARCH-MODEL would assert (not asserted here)

Closing would assert, on live evidence: an approved scope baseline; a live Board-approved
delivery contract; the four mandatory artefact types recorded as approved `architecture_artifact`
rows; a Phase-G compliance review recorded against the live delivery contract with one level; the
WBS accepted with a passing receipt for every `@verify` scenario at the merge SHA; and the closure
gate recorded. None of these is true at 2026-12-28.

## Benefit status

**Unmeasured.** No benefit is recorded for the project (`benefits: []` in the contract body and
the A3 plan); no baseline, target or realisation claim is invented here.

## Residual risks

| Risk | Status |
|---|---|
| Two WBS inventories: live 19 nodes vs A3 6 nodes (ids not in `wbs.list`) | open — recorded in `project-wbs-baseline-registers.md` |
| Offline harnesses only; `models.validate` / `models.publish` live results live-pending | open — harness headers state the limit |
| No owner/Board act recorded (baseline, contract approval, review) | open — anchors #3868–#3870 |

## Outputs

The 18 declared outputs are the documents under `docs/plans/ARCH-MODEL/` (mapping in
`artifact-register.md`). All are draft or prepared version 1 in this pack; **no live document id
exists** for any of them — `documents.list` with the project id returned `items: []`.

## Links

- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Delivery contract: `docs/plans/ARCH-MODEL/delivery-contract.md`
- Compliance review: `docs/plans/ARCH-MODEL/compliance-review.md`
- Anchors: #3868, #3869, #3870
