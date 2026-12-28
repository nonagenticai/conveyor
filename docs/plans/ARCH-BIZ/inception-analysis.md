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

## Current state (live record, read 2026-12-28)

| Part | Measured state | Source |
|---|---|---|
| Project row | `active`, version 4, ADM phase `b`, tranche 0, `measured_status` proposed | `projects.get`, `pm.get` |
| Architecture contract | 1 draft `statement_of_architecture_work` `01a2b65a-76f8-77e2-9f3b-baf83ce988de` (phase b, v1); no approved contract | `architecture.contracts_list` |
| Typed architecture artefacts | 5 approved rows, all `model_binding` unbacked, `contract_id` null, v2 | `architecture.artifacts_list` |
| Compliance reviews | 0 | `architecture.reviews_list` |
| Baselines | 0; `charter_asset_id` null; `gates` [] | `baselines.list`, `pm.get` |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone), all open | `wbs.list` |
| Project gate | `verify-project.py --project ARCH-BIZ`: 13 checks, 9 failures | `python3 scripts/verify-project.py --project ARCH-BIZ` |
| Acceptance receipt | ARCHBIZ.1–4 passed; recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`, stale against snapshot `3d38a377cf71c0afb8c06846e83e67f083e7143f` | `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` |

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

- The five approved artefacts carry `model_binding: unbacked` and no contract; the typed model
  manifest `docs/architecture/arch-biz/manifest.json` is package content only.
- `ARCH-BIZ-wsjf` fails: 9 WBS nodes have every WSJF value input at zero.
- `ARCH-BIZ-artefact-standard` names 8 open mandatory artefact packages; `ARCH-BIZ-rework` names
  8 unresolved P0/P1 packages (7 `std-delivery-work-package-spec` + `mandatory_artefacts`).

## Exclusions

No application-service, component, interface or data subject; no change to the ADM profile outside
the programme's governed actions; no baseline, contract approval or review invented in this pack.

## Constraints

ADM phase b / plateau hld; mandatory artefact `business_capability_map`; requirement RQ-02;
tranche 0; the programme's governed actions are the only live write path.

## Recommendation

Proceed on the two tracked work-package anchors #3861 and #3862: approve the scope baseline and
the architecture contract first, then the Phase-G compliance review. Keep the live row `active`.
