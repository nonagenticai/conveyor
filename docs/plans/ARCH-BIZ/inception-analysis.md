---
document: ARCH-BIZ/inception-analysis
version: 1
status: draft
project: ARCH-BIZ
category: inception-analysis
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: definition
---

# ARCH-BIZ — Inception analysis

## Business outcome

ARCH-BIZ makes the conveyor programme's own architecture practice real at Phase B: the Phase B
business layer (business actors, roles, capabilities, value streams and stages, business services,
functions, processes, objects, contracts and measures) and the adopted strategy artefacts are
authored, the ADM phase gate and Preliminary approval are enforced on the live programme record,
and the four T9 board-and-contracts P1 findings are owned and delivered. It serves capability C-02
and requirement RQ-02 (`docs/plans/architecture/capability-model.md:81`;
`docs/design/data/architecture.json`).

## Current state (live record, closed 2026-12-29)

| Part | Measured state | Source |
|---|---|---|
| Project row | `closed`, version 6, ADM phase `b`, tranche 0, `measured_status` built | `projects.get`, `pm.get` |
| Architecture contract | delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`, approved by board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` | `architecture.contracts_list` |
| Typed architecture artefacts | 5 approved rows, all `model_binding` unbacked, `contract_id` null, v2; 4 profile artefacts approved in the closure chain | `architecture.artifacts_list` |
| Compliance reviews | 1 (`01a2bdd3-3057-701f-9b0c-ff44dcc4bc72`, consistent) | `architecture.reviews_list` |
| Baselines | 3 approved (scope `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, schedule, cost); closure gate `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` | `baselines.list`, `pm.get` |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone); 7 work packages accepted | `wbs.list` |
| Project gate | re-probed at snapshot `5271e6eaa0…`: 14 checks, 9 pass, 5 standards-audit residuals red | `docs/evidence/rework/ARCH-BIZ.json` |
| Acceptance receipt | ARCHBIZ.1–4 passed at snapshot `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` | `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` |

## Design decisions the plan settles

- The Phase B business layer content is the owner-decided baseline of 2026-12-19 (P-BA-01…P-BA-08;
  `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md`): 21 active canonical
  capabilities C-01…C-10 and C-12…C-22 over 7 domains (C-11 Sales deferred), value streams
  VS-01…VS-03 and stages ST-01…ST-14 (ST-14 deferred), business services BS-01…BS-22.
- Typed ADM artefacts are catalog/matrix/diagram rows with phase, plateau, entries and links, and
  the mandatory set refuses a phase advance (RQ-02, D63).
- The live ADM gate is enforced by the same rule `advance_phase_tx` and `adopt_profile_tx`
  enforce (WBS P5.M2.1, #3137, scenarios ADMP1.1–ADMP3.2).
- The A3 re-baseline places ARCH-BIZ in tranche 0 with disposition `re-baselined` (17 → 0
  baselines), ADM phase b / plateau hld, 1 mandatory artefact, requirement RQ-02
  (`docs/plans/architecture/a3-rebaseline-2026-12-26.md:55`).

## Gap risks

- The five approved artefacts carry `model_binding: unbacked`; the typed model manifest
  `docs/architecture/arch-biz/manifest.json` is package content only.
- `ARCH-BIZ-wsjf` passes: every WBS node carries the four WSJF inputs.
- `ARCH-BIZ-artefact-standard` names 13 open mandatory artefact packages; `ARCH-BIZ-rework` names
  10 unresolved P0/P1 packages. These programme-wide standards-audit residuals remain open audit
  packages.

## Exclusions

No application-service, component, interface or data subject; no change to the ADM profile outside
the programme's governed actions; no baseline, contract approval or review invented in this pack.

## Constraints

ADM phase b / plateau hld; mandatory artefact `business_capability_map`; requirement RQ-02;
tranche 0; the programme's governed actions are the only live write path.

## Recommendation

**Closed (2026-12-29).** The two tracked work-package anchors #3861 and #3862 are discharged; the
scope baseline and architecture contract are approved, the Phase-G compliance review is recorded,
and the project closed at version 6 with `measured_status: built`. The programme-wide
standards-audit packages remain open as audit packages.
