---
document: ARCH-DATA/change-control
version: 1
status: draft
project: ARCH-DATA
category: change-control
owner: pmo-lead
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Change control

## Rule

Every change to the ARCH-DATA baseline is a recorded decision against the baseline; a change
that is not a decision is not a change. The scope baseline is approved (`01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`;
schedule `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), so
a change is recorded against it. A session never writes an approval or owner decision; it prepares
the evidence and the recommendation.

## Current state (closed 2026-12-29)

- **Baseline:** approved — scope `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, snapshot frozen.
- **Contract:** delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` approved by board
  decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f`; Phase-G compliance review
  `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent). The `statement_of_architecture_work`
  `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` remains a draft row.
- **Change rows:** the closure change `01a2c08e-1233-7900-8dc6-98b7ef2357e7` was requested and
  approved on 2026-12-29.
- **Owner decision `OD-27` (2026-12-27):** "Confirm the five ARCH-* projects in tranche 0" —
  recorded in `docs/plans/architecture/owner-decisions-2026-12-27.md` and the A3 plan
  (`owner_decisions`, `OD-27`).
- **Project state:** closed on 2026-12-29, version 6, `measured_status: built`; closure gate
  `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved and `projects.close` approval
  `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00` executed.

## Closed re-baseline — CR-A4-01

The 2026-12-26 programme re-baseline (CR-A4-01, `docs/plans/architecture/a4-acceptance-dossier.md`)
is recorded for ARCH-DATA through the 2026-12-29 closure chain: tranche 0 was authorised
(approval `01a2be9d-0570-7037-8742-6b108f65d81e`, 2026-12-29T06:45:07Z), the scope baseline was
approved, the contract and compliance review were recorded, the WBS work packages were accepted
and the project closed.

## Change record

| Change | Status | Evidence |
|---|---|---|
| CR-A4-01 — programme re-baseline (includes ARCH-DATA) | recorded through the 2026-12-29 closure chain | `docs/plans/architecture/a4-acceptance-dossier.md`; `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-DATA/` |
| OD-27 — five ARCH-* projects in tranche 0 | decided 2026-12-27 | `docs/plans/architecture/owner-decisions-2026-12-27.md` |
| ARCH-DATA delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` | approved | `architecture.contracts_list` |
| ARCH-DATA scope baseline `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` | approved | `pm.get` |
| Closure change `01a2c08e-1233-7900-8dc6-98b7ef2357e7` | approved 2026-12-29 | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-DATA/30-changes_request.out.txt` |

## Open change-control items

None. The programme-wide standards-audit packages (product, artefact-standard, rework, gate,
closed-on-red) remain open audit packages in `docs/evidence/rework/ARCH-DATA.json`.
