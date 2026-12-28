---
document: ARCH-DATA/definition-of-ready
version: 1
status: draft
project: ARCH-DATA
category: definition-of-ready
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Definition of Ready

INVEST rows for the five tracked work-package anchors (#3863–#3867), with this project's own
evidence. **Readiness is not met**: the contract is `draft`, no scope baseline is approved, and
the live WBS nodes carry `card_id: null`. The rows state what each work package has and what is
still missing.

| Anchor | WP | Independent | Negotiable | Valuable | Estimable | Small | Testable |
|---|---|---|---|---|---|---|---|
| #3863 | WP0 architecture contract and scope baseline | yes — the contract and baseline are the project's first gate | scope fixed to C-22 boundary; no application-service ownership | gates every later WP and the Phase-G review | the A3 skeleton gives the nodes | 1 work package, 2 skeleton phases | contract `01a2b65a-…`; baseline `baselines: []`; checks `ARCH-DATA-contract`, `ARCH-DATA-baseline` |
| #3864 | WP1 Tenant provisioning outside conveyor (CON-05) | yes — provisioning is its own path | one-time token; tenant, first user | creates a tenant once under one approved request | seams named in `crates/api/src/provisioning.rs` | 1 work package | `ARCHDATA.4` — `tenant_rollup.sh RUP-TENANT.4` |
| #3865 | WP2 One service = one database = one database user (CON-07) | yes — ownership boundary per service | store inventory fixed by the 4 external stores | each service owns its database and user | 4 services, 24 migration files, 88 tables measured | 1 work package | `ARCHDATA.3` — `arch_capability_catalogue.sh CU1.2`; `ARCHDATA.4` |
| #3866 | WP3 Tenant policy rows over code (RQ-10) | yes — governance is its own model | classification/retention vocabulary | governance is rows with a coverage read model | migration `0210`, 419 catalogued entities | 1 work package | `ARCHDATA.2` — `data_governance.sh DATA-GOV.1` |
| #3867 | WP4 Tenant isolation structural (RQ-14) | yes — RLS boundary is testable alone | policy per table | tenant isolation is structural | 406 force-RLS, 13 allowlist, 0250 proven | 1 work package | `ARCHDATA.1` — `data_architecture_review.sh DATA-REV.1`; `ARCHDATA.5` — `c1_baseline_model_decision.sh C1BL.1` |

## Missing readiness evidence

- **Approved contract:** contract `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` is `draft` with
  `approval_id: null`; no delivery contract exists.
- **Approved baseline:** `pm.get` returns `baselines: []`, `charter_asset_id: null`, `gates: []`.
- **Card per work package:** the live WBS work packages carry `card_id: null`; the A4 recording
  plan names `prerequisite-work-package-card`.
- **Charter gate:** the A4 recording plan names `prerequisite-charter-gate`.
- **Acceptance criteria:** the five canonical scenarios exist in
  `acceptance/programme/ARCH-DATA.toml` and are proved by the committed harnesses.
- **Dependencies:** the live WBS records P3.M2.1 (#3159) blocked-by #3148, #3147, #3151; typed
  `needs` edges are recorded in the A3 plan, not as live WBS dependency rows.

An anchor enters delivery only when its contract is approved, its baseline is approved, and its
card exists; until then the work-package is prepared, not ready.
