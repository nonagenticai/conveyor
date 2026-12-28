---
document: ARCH-DATA/project-wbs-baseline-registers
version: 1
status: draft
project: ARCH-DATA
category: project-wbs
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — WBS, baseline, registers and change control

This one document satisfies three artefact-register rows: `project-wbs`, `project-baseline` and
`project-registers`. It records the live WBS and the A3 re-baselined skeleton; it asserts no
approved baseline id or acceptance.

## 1. Live WBS (read back)

`wbs.list` for project `01a29282-637c-76e6-8ce2-c2f8c39a71f4` returns 16 nodes, all `status: open`,
WSJF inputs unscored (`business_value` 0, `job_size` 1, `risk_reduction` 0,
`time_criticality` 0, `wsjf` 0.0).

**Phases (9):** `01a2b630-e0a6-7dd1-b079-6556f482f641` preliminary; `01a2b630-e0c0-7909-9f9c-b355fecf3bd4` a;
`01a2b630-e0dc-784a-8166-236a0564a34c` b; `01a2b630-e0f7-74d9-87ce-864561d8a900` c; `01a2b630-e111-7398-a9be-92763d604aac` d;
`01a2b630-e12b-706e-8747-89e153319b97` e; `01a2b630-e144-793c-8c47-9477d6947b5d` f; `01a2b630-e15d-7e42-b18b-22ba7d879014` g;
`01a2b630-e177-7294-bbb7-df0520b1fb17` h.

**Milestones (2):** `01a29284-5131-7813-a75e-aaac584b8498` — M1 — Capability catalogue and data
truth live (#3147, #3117, #3150); `01a29284-78d2-73d6-b727-2a622a92045f` — M2 — Strategy anchors
and legacy contract convergence (#3159, #3165).

**Work packages (5):**

| Node id | WP | Unit | Wave | Issue | Title |
|---|---|---|---|---|---|
| `01a29285-c3d5-7bb4-bd5c-80ade6d877a4` | P3.M1.1 | C-U1 | 1 | #3147 | domain vocabulary 9→7 and DB-truth 21-capability catalogue (0232) |
| `01a29285-cd84-7454-a61c-e1862ba04dd7` | P3.M1.2 | DB-TRUTH | 1 | #3117 | database-is-the-truth refactor, trace meta column, drop business_capability |
| `01a29285-d715-7adf-8335-b14811d6fd6d` | P3.M1.3 | C-U0 | 2 | #3150 | capability definition reconciliation docs, SPEC §8.2/D79, framework map re-point |
| `01a29285-e0cc-769d-b293-afe50696f170` | P3.M2.1 | C-U4 | 2 | #3159 | 0226 join anchors, strict campaign.create and campaign.get\|list |
| `01a29285-ea4c-785b-9895-03addbc3d138` | P3.M2.2 | DU4 | 4 | #3165 | contract migration 0228 drop business_capability |

## 2. A3 re-baselined WBS skeleton and tracked work-package anchors

`docs/plans/architecture/a3-remediation-plan.json` (measured 2026-12-27) carries the re-baselined
ARCH-DATA skeleton: 2 phases, 5 work packages and 1 deliverable
`13af8357-c5cb-5701-b0c5-b7235a466da5` (18 outputs). The five GitHub work-package anchor issues
are all OPEN and labelled `work-package`, `ARCH-DATA` and `wp:<uuid>`:

| Anchor | WP | Skeleton node id | Requirement |
|---|---|---|---|
| #3863 | WP0 — architecture contract and scope baseline | `1836d29b-7d81-5ad6-8ba6-e1a16bbdaded` | CON-05 |
| #3864 | WP1 — Tenant provisioning outside conveyor (CON-05) | `02dad2e7-fabe-58f9-91e9-58fa3b59842b` | CON-05 |
| #3865 | WP2 — One service = one database = one database user (CON-07) | `e82596a8-89aa-5e6e-badd-ffc4e30465b7` | CON-07 |
| #3866 | WP3 — Tenant policy rows over code (RQ-10) | `195a158a-bec8-5a58-bb4b-8bb57b78bbd6` | RQ-10 |
| #3867 | WP4 — Tenant isolation structural (RQ-14) | `004a6bf0-9401-5193-81e5-c2bd4757830c` | RQ-14 |

Skeleton phases: `93be593b-cb6c-51d4-adf9-88abd4933e99` (architecture and contract) and
`432d7fd3-7a8b-5c4d-9f17-98f173ce64e7` (delivery and closure). The skeleton's scenarios field
still names the 31 prior `ARCH-CU*` ids; the canonical manifest uses `ARCHDATA.1`–`ARCHDATA.5`.

## 3. Baseline

**No approved scope baseline exists.** `pm.get` returns `baselines: []`, `charter_asset_id: null`,
`gates: []`. The A3 re-baseline (CR-A4-01) is prepared and unsigned
(`docs/plans/architecture/a4-acceptance-dossier.md` §4). Owner decision `OD-27` (2026-12-27)
confirms the five ARCH-* projects in tranche 0.

**In scope (draft):** C-22 capability-level delivery — data architecture review and roadmap,
capability catalogue and domain vocabulary, database-is-the-truth refactor, strategy/campaign
anchors, `business_capability` drop, tenant provisioning, governance rows, structural tenant
isolation, and the mandatory `data_entity_catalog`.

**Out of scope:** application-service, component, interface and data-subject ownership; any second
store; replacement of the record database.

## 4. Registers

**Dependencies (from live WBS `meta.dependencies`):** P3.M2.1 (#3159) is blocked-by #3148, #3147
and #3151, related #3100 and #3117. The A3 plan records typed `needs` edges; no WBS dependency row
is created live (A4 recording-plan gap `surface-wbs-dependency`).

**Risks (from the review's findings):** `DA-R01` metadata gaps, `DA-R02` lineage prose-only,
`DA-R03` governance absent, `DA-R04` no master-data register, `DA-R05` external stores
uncatalogued, `DA-R06` doc drift, `DA-R07` no data-management target, `DA-R08` lifecycle/retention
heuristic, `DA-R09` indirect served-record provenance, `DA-R10` no data-quality/incident route.

**Issues:** the five work-package anchors #3863–#3867 are open; the A4 recording plan records
engine-surface gaps (`registry-tranches-reopen`, `surface-authorise-planned-genesis`,
`surface-wbs-dependency`, `prerequisite-charter-gate`, `prerequisite-work-package-card`,
`prerequisite-approval-distinct`, `prerequisite-tranche-change-ref`).

**Assumptions:** Postgres 19 forward-only migrations; one service = one database = one database
user; unversioned API routes; the database is the truth.
