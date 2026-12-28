---
document: ARCH-PRELIM/change-control
version: 1
status: draft
project: ARCH-PRELIM
category: change-control
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRELIM — change control

The baseline this document controls is the ARCH-PRELIM scope baseline, which is **not yet
approved**: `baselines.list` returns `items: []`, `pm.get.baselines` is `[]`, and
`projects.get.meta.measured_status` is `proposed` (read 2026-12-28). Until a baseline is approved,
a change is recorded against the plan and the live project row; no change request is invented
here.

## Change requests

A change request carries the identifier `CR-<KEY>-nnn`, the affected baseline item, the cause, the
proposal, the impact and the requested decider. A change after the delivery contract is approved
is a new contract version and re-opens the design gate and the Phase-G review. An approved
baseline is immutable: a scope, schedule or cost change is a change request, never an edit in
place.

| ID | Request | Cause | Status |
|---|---|---|---|
| CR-A4-01 | Programme re-baseline accepted: record the A3 re-derived plan, sequence, architecture contracts, WBS skeleton and scope baselines; authorise tranche 0 only on the accepted baseline | 2026-12-25 evidence audit; A1–A3 re-derived plan | Prepared in `docs/plans/architecture/a4-acceptance-dossier.md` §3; owner acceptance unsigned (`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md` front-matter: "acceptance unsigned") |

No ARCH-PRELIM-specific change request row was read back from the live record in this session.
The A3 plan entry for ARCH-PRELIM carries `disposition: re-baselined` and `tranche_before: 17`
with `meta.tranche: 0`; owner decision OD-27 (2026-12-27) confirms the five ARCH-* projects in
tranche 0 (`docs/plans/architecture/owner-decisions-2026-12-27.md`).

## Impact of CR-A4-01 on ARCH-PRELIM

| Dimension | Impact |
|---|---|
| Scope | ARCH-PRELIM is re-baselined to tranche 0, capability C-02, requirement RQ-02, 18 declared outputs, mandatory artefacts `principles_catalog`, `principle_derivation`, `principle_realization` (A3 plan entry) |
| Schedule | Tranche 0 placement; the live WBS remains 17 `open` nodes pending acceptance |
| Cost | No cost baseline exists to change; `baselines.list` is empty |
| Contract | No contract version changes: the four live contracts stay as read back; the draft preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872` remains `draft` |
| Record | `measured_status: proposed` until the acceptance is recorded; `charter_asset_id: null`, `gates: []` |

## Change rule

1. A scope change is a change request plus a new contract version; the approved body is immutable
   and the change re-opens the Phase-A gate.
2. A deviation accepted under a compliance review is a waiver under the governance baseline, not
   a scope change (`docs/plans/architecture/preliminary/governance-baseline.md` §4).
3. No session approves its own change; the owner or the Board decides and the decision is
   recorded in the live record.
4. A record without a named decider and date is `pending`, never approved.

## Links

- WBS, baseline and registers: `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- A4 dossier: `docs/plans/architecture/a4-acceptance-dossier.md`
- Owner decisions: `docs/plans/architecture/owner-decisions-2026-12-27.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
