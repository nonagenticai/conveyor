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
that is not a decision is not a change. No baseline exists yet (`pm.get` returns `baselines: []`,
`gates: []`, `charter_asset_id: null`), so no change row can be recorded against ARCH-DATA until
the baseline is approved. A session never writes an approval or owner decision; it prepares the
evidence and the recommendation.

## Current state

- **Baseline:** absent (`baselines: []`). The draft scope baseline is
  `docs/plans/ARCH-DATA/project-wbs-baseline-registers.md` §3.
- **Contract:** one `statement_of_architecture_work` contract
  `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb`, `draft`, `approval_id: null`. No delivery contract.
- **Change rows:** none recorded for ARCH-DATA.
- **Owner decision `OD-27` (2026-12-27):** "Confirm the five ARCH-* projects in tranche 0" —
  recorded in `docs/plans/architecture/owner-decisions-2026-12-27.md` and the A3 plan
  (`owner_decisions`, `OD-27`). This is a programme-level decision, not a project baseline change.

## Pending change — the 2026-12-26 re-baseline (CR-A4-01)

`docs/plans/architecture/a4-acceptance-dossier.md` §3 records change request **CR-A4-01**
("Programme re-baseline accepted: record the A3 re-derived plan, sequence, architecture contracts,
WBS skeleton and scope baselines"). Its owner acceptance form (§4) is **UNSIGNED**; the dossier
states the owner has not accepted the re-baseline. For ARCH-DATA, CR-A4-01 would record:

- the re-baselined project metadata (`tranche: 0`, `adm_phase: c`, output class, typed `needs`
  edges) — `projects.programme_meta`;
- the architecture contract request (`01a2b65a-92f6-77ab-ab49-c9a7f39eaacb`, currently draft);
- the A3 WBS skeleton (2 phases, 5 work packages, 1 deliverable) and the scope baseline —
  `projects.baseline` kind=`scope`, which requires its approved charter gate and a `card_id` per
  work_package (A4 gaps `prerequisite-charter-gate`, `prerequisite-work-package-card`);
- tranche 0 authorisation — blocked today by `registry-tranches-reopen` and
  `surface-authorise-planned-genesis`.

The dossier records the precondition gaps that block the recording: the owner acceptance is
unsigned; baseline gates and contracts need a distinct approver
(`prerequisite-approval-distinct`); tranche `baseline_ref` needs an approved change register item
(`prerequisite-tranche-change-ref`).

## Change record

| Change | Status | Evidence |
|---|---|---|
| CR-A4-01 — programme re-baseline (includes ARCH-DATA) | prepared, **unsigned**; not recorded for ARCH-DATA | `docs/plans/architecture/a4-acceptance-dossier.md` §3–§4 |
| OD-27 — five ARCH-* projects in tranche 0 | decided 2026-12-27 | `docs/plans/architecture/owner-decisions-2026-12-27.md` |
| ARCH-DATA contract `01a2b65a-…` approval | pending | `architecture.contracts_list`: status draft, approval_id null |
| ARCH-DATA scope baseline | pending | `pm.get`: baselines [] |

## Open change-control items

1. Owner acceptance of CR-A4-01 (published decision document).
2. Charter gate per project (A4 gap `prerequisite-charter-gate`).
3. Card per work_package (A4 gap `prerequisite-work-package-card`).
4. Distinct-approver approval of the architecture contract.
5. Scope baseline approval and tranche 0 authorisation.

Until these are recorded, ARCH-DATA has no approved baseline and no change can be accepted
against it.
