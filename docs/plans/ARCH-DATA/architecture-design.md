---
document: ARCH-DATA/architecture-design
version: 1
status: draft
project: ARCH-DATA
category: architecture-design
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Architecture design

## Principles

The design extends the Phase-C data principles (`docs/design/architecture/data-architecture.md`)
with `AP-27`–`AP-33` from `docs/plans/architecture/data-architecture-review.md` §3.1: metadata is
data, generated and annotated; lineage is a derived read model; governance is rows; master data
once; lifecycle is declared and verified; dissemination is evidenced; external stores are in the
inventory.

## The record database (measured design)

The record DB is one Postgres schema born-locked to the conveyor service. At the merged lane tree
(2026-12-26) it holds 419 tables in 13 bounded contexts, 28 core entities, 5264 columns and 326
migration files (`python3 -I scripts/check-data-architecture.py --check`).

Bounded contexts (tables): `work` 87, `delivery` 57, `knowledge` 50, `spine` 46, `architecture` 39,
`inference` 28, `organisation` 21, `eval` 12, `operations` 10, `kata` 7, `benefits` 6, `benchmark` 4,
`licensing` 3. `docs/design/architecture/data-architecture.md` §4.4 names each context's ownership.

## Data architecture decisions

**D-AD1 — The catalogue is generated and annotated (AP-27).** `docs/design/architecture/data-entities.json`
is `data-entities/v2`; `scripts/check-data-architecture.py --check` replays the migrations to
derive tables, columns, RLS and foreign keys, and refuses an undescribed table or column. The
generated catalogue is the ArchiMate `data_entity_catalog` (`docs/design/architecture/data-architecture.md`
§1.1). Live artefact: `01a2ab4b-8eed-7063-910e-c3a939ed7148` (catalog, c/hld, approved).

**D-AD2 — Tenancy is structural (RQ-14).** 406 tables carry `FORCE ROW LEVEL SECURITY`; 13
deliberately global tables are named in `tenancy_allowlist` (`app_user`, `commercial_price`,
`data_classification_class`, `data_retention_class`, `dependency_registry`, `gate_kind`,
`host_registry`, `master_entity`, `platform_admin`, `signup_approvals`, `source_of_truth_matrix`,
`tenant`, `worker_heartbeat`). A new tenant table carries `ENABLE`+`FORCE` RLS and a
`tenant_isolation` policy (proved for `improvement_baseline`, migration
`0250_improvement_baseline.sql`, by `C1BL.1`).

**D-AD3 — Governance is rows (RQ-10, AP-29).** Migration `0210_data_governance.sql` creates
`data_asset_ownership`, `data_classification`, `data_retention_policy`,
`data_classification_class` and `data_retention_class` with `FORCE ROW LEVEL SECURITY` and
`approval_state`. `docs/design/architecture/data-governance.json` carries 4 classifications, 5
retention classes, 16 ownership scopes, 5 classification assignments and 12 retention policies;
the read model counts governed tables and names missing fields (`DATA-GOV.1`).

**D-AD4 — The database is the truth (CON-07, C-U1).** The seven default capability domains
(`strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`,
`market_content`, `measurement_data`, `platform_tools`) and the 9→7 remap are seeded by migration
`0288_capability_domain_vocabulary.sql`; the 21 active capabilities `C-01…C-10`, `C-12…C-22`
(`C-11` deferred) are tenant-scoped `capability` rows, not a seed import. `CU1.2` proves the
corrected map: `content|website|marketing|sales_crm → market_content`, `operations →
organisation_governance`, `fulfilment → delivery_operations`, `conversation → platform_tools`,
`research|money → measurement_data`.

**D-AD5 — One service = one database = one database user (CON-07).** Each service owns its own
database and user; the four external service stores (research, licensing, inference router,
scientific; 24 migration files, 88 tables) stay outside the record catalogue and are reached only
through typed actions or the broker.

**D-AD6 — Tenant provisioning is a single approved act (CON-05).** An approved request provisions
the tenant, the first user and the one-time licence token once; the seams `provision_tenant` and
`seal_licence_token` live in `crates/api/src/provisioning.rs` (`RUP-TENANT.4`).

**D-AD7 — Lifecycle and retention are declared classes (AP-31).** 262 mutable, 146 append-only
and 11 configuration tables, zero soft-delete; the catalogue gate verifies the declaration
against the derived columns.

## Diagrams

Three approved Phase-C diagrams accompany the catalogue: Conceptual Data Diagram
`01a2ab4a-5699-7fa4-8dfc-f8917ac20810`, Logical Data Diagram
`01a2ab4b-27c4-7afa-960a-12ba0952b854`, and Data Dissemination Diagram
`01a2ab4a-be73-7b34-a93d-b22f40e467ea` (all `approved`, `artifact_version: 1`, c/hld, reviewed
2026-12-25). They are `model_binding: unbacked`; no model binding is claimed.

## Boundaries

No second store, no replacement of the record database, no application-service ownership. The
design is read by the Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level
consistent) against the approved delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`; the
project closed on 2026-12-29 (version 6, `measured_status: built`).
