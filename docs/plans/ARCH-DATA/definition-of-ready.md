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
evidence. The project is closed (2026-12-29); the contract and scope baseline are approved and
the five work packages are accepted. The rows record the readiness evidence each work package
carried.

| Anchor | WP | Independent | Negotiable | Valuable | Estimable | Small | Testable |
|---|---|---|---|---|---|---|---|
| #3863 | WP0 architecture contract and scope baseline | yes — the contract and baseline are the project's first gate | scope fixed to C-22 boundary; no application-service ownership | gates every later WP and the Phase-G review | the A3 skeleton gives the nodes | 1 work package, 2 skeleton phases | contract `01a2b65a-…`; baseline `baselines: []`; checks `ARCH-DATA-contract`, `ARCH-DATA-baseline` |
| #3864 | WP1 Tenant provisioning outside conveyor (CON-05) | yes — provisioning is its own path | one-time token; tenant, first user | creates a tenant once under one approved request | seams named in `crates/api/src/provisioning.rs` | 1 work package | `ARCHDATA.4` — `tenant_rollup.sh RUP-TENANT.4` |
| #3865 | WP2 One service = one database = one database user (CON-07) | yes — ownership boundary per service | store inventory fixed by the 4 external stores | each service owns its database and user | 4 services, 24 migration files, 88 tables measured | 1 work package | `ARCHDATA.3` — `arch_capability_catalogue.sh CU1.2`; `ARCHDATA.4` |
| #3866 | WP3 Tenant policy rows over code (RQ-10) | yes — governance is its own model | classification/retention vocabulary | governance is rows with a coverage read model | migration `0210`, 419 catalogued entities | 1 work package | `ARCHDATA.2` — `data_governance.sh DATA-GOV.1` |
| #3867 | WP4 Tenant isolation structural (RQ-14) | yes — RLS boundary is testable alone | policy per table | tenant isolation is structural | 406 force-RLS, 13 allowlist, 0250 proven | 1 work package | `ARCHDATA.1` — `data_architecture_review.sh DATA-REV.1`; `ARCHDATA.5` — `c1_baseline_model_decision.sh C1BL.1` |

## Readiness evidence (closed 2026-12-29)

- **Approved contract:** delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by
  board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f`.
- **Approved baseline:** `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` (schedule
  `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), snapshot
  frozen.
- **Phase-G review:** `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent).
- **Acceptance criteria:** the five canonical scenarios exist in
  `acceptance/programme/ARCH-DATA.toml` and are proved by the committed harnesses.
- **Acceptance:** 5 work packages accepted and the deliverable
  `01a2c09b-7ef4-761c-8ab0-9acbc552bcac` accepted; closure gate
  `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved.
- **Dependencies:** the live WBS records P3.M2.1 (#3159) blocked-by #3148, #3147, #3151; typed
  `needs` edges are recorded in the A3 plan.
