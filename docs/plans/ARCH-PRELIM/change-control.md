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

The baseline this document controls is the ARCH-PRELIM scope baseline, approved on 2026-12-29
(`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd`, snapshot frozen; schedule
`01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, cost `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88`). The project
closed on 2026-12-29 (version 6, `measured_status: built`).

## Change requests

A change request carries the identifier `CR-<KEY>-nnn`, the affected baseline item, the cause, the
proposal, the impact and the requested decider. A change after the delivery contract is approved
is a new contract version and re-opens the design gate and the Phase-G review. An approved
baseline is immutable: a scope, schedule or cost change is a change request, never an edit in
place.

| ID | Request | Cause | Status |
|---|---|---|---|
| CR-A4-01 | Programme re-baseline accepted: record the A3 re-derived plan, sequence, architecture contracts, WBS skeleton and scope baselines; authorise tranche 0 only on the accepted baseline | 2026-12-25 evidence audit; A1–A3 re-derived plan | Recorded through the 2026-12-29 closure chain (`docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRELIM/`) |
| ARCH-PRELIM closure change | `01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` | Closure after the T0 delivery (PR #4338) | Approved 2026-12-29 |

The A3 plan entry for ARCH-PRELIM carries `disposition: re-baselined` and `tranche_before: 17`
with `meta.tranche: 0`; owner decision OD-27 (2026-12-27) confirms the five ARCH-* projects in
tranche 0 (`docs/plans/architecture/owner-decisions-2026-12-27.md`). Tranche 0 was authorised
2026-12-29T06:45:07Z (approval `01a2be9d-0570-7037-8742-6b108f65d81e`).

## Impact of CR-A4-01 on ARCH-PRELIM

| Dimension | Impact |
|---|---|
| Scope | ARCH-PRELIM is re-baselined to tranche 0, capability C-02, requirement RQ-02, 18 declared outputs, mandatory artefacts `principles_catalog`, `principle_derivation`, `principle_realization` (A3 plan entry) |
| Schedule | Tranche 0 placement; 6 live WBS work packages accepted 2026-12-29 |
| Cost | cost baseline `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88` approved, snapshot frozen |
| Contract | No contract version changes: the four live contracts stay as read back; the draft preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872` remains `draft` |
| Record | `measured_status: built`; charter asset `01a2bbb6-8bf9-78ee-9164-062582658c78`; closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved; project closed 2026-12-29 |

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
