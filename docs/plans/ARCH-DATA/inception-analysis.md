---
document: ARCH-DATA/inception-analysis
version: 1
status: draft
project: ARCH-DATA
category: inception-analysis
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Inception analysis

## Business outcome

ARCH-DATA makes the conveyor's data architecture a governed, catalogued and queryable asset: the
capability catalogue is the authoritative tenant-scoped planning and reporting surface, the
database is the truth, tenant policy and governance are rows, and tenant isolation is structural.
It delivers **C-22 Data architecture and ownership** and the four requirements **CON-05, CON-07,
RQ-10, RQ-14** (live project row `01a29282-637c-76e6-8ce2-c2f8c39a71f4`; A3 plan
`docs/plans/architecture/a3-remediation-plan.json`).

## Current state (measured)

The full-scope data architecture review (`docs/plans/architecture/data-architecture-review.md`,
baseline `main@cb09be41de` measured 2026-12-15; re-measured at the merged lane tree 2026-12-26)
records the measured landscape:

| Part | State | Evidence |
|---|---|---|
| Record catalogue | 419 tables in 13 bounded contexts, 5264 columns, 28 core entities, 326 migration files | `python3 -I scripts/check-data-architecture.py --check`; `docs/design/architecture/data-entities.json` |
| Tenancy boundary | 406 force-RLS tables, 13 deliberately global tables in `tenancy_allowlist` | catalogue keys `tenancy`, `tenancy_allowlist` |
| Lifecycle | 262 mutable, 146 append-only, 11 configuration, zero soft-delete | catalogue key `lifecycle_class` |
| Governance metadata | owner, classification and retention class on all 419 entities; 2000 glossary terms; notes on 59 | `docs/design/architecture/data-governance.json`; catalogue |
| External stores | 4 services, 24 migration files, 88 `CREATE TABLE` statements; `strata`; MinIO; served record | review §2.2–§2.5 |
| Gaps | `DA-R01`–`DA-R10` (metadata, lineage, governance, master data, external inventory, doc drift, lifecycle/retention, provenance, quality/incidents) | review §4 |

The review's gap register is the measured starting point; every count above is from the committed
review and catalogue, not from memory.

## Reuse sources

| Source | Path | Question the analysis answers |
|---|---|---|
| Data architecture (Phase C reference) | `docs/design/architecture/data-architecture.md` | the record DB's catalogue, principles and drift gate |
| Data entity catalogue | `docs/design/architecture/data-entities.json` (`data-entities/v2`) | the ArchiMate `data_entity_catalog` and the data family's one owner |
| Governance rows | `docs/design/architecture/data-governance.json`; migration `0210_data_governance.sql` | ownership, classification, retention vocabulary and rows |
| Master data | `docs/design/architecture/master-data.json` (19 entities, 11 source-of-truth rows, 3 crosswalk rows) | master entity register and identity crosswalk |
| Lineage gaps | `docs/design/architecture/data-lineage-gaps.json` (4 gaps) | the remaining lineage gaps |
| Review + roadmap | `docs/plans/architecture/data-architecture-review.md`, `data-maturity-roadmap.md` | the measured landscape and the H0–H3 maturity order |

## Gaps and risks (closed 2026-12-29)

- **Scope baseline approved**: `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` (schedule
  `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), snapshot
  frozen; charter asset `01a2bbb4-cb86-7d8a-b0c0-78854340dc06`; closure gate
  `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved.
- **Contract approved**: delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by
  board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f`.
- **Phase-G review recorded**: `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent).
- **WBS accepted**: 16 live WBS nodes (9 phase, 2 milestone, 5 work_package); 5 work packages
  accepted and the deliverable `01a2c09b-7ef4-761c-8ab0-9acbc552bcac` accepted with demo credit
  `01a2c09e-84d2-7bc4-ace4-4249ca77cc32`; anchors #3863–#3867 discharged.
- **Programme-wide standards-audit packages** remain open audit packages: `ARCH-DATA-product`
  (1 open P0), `ARCH-DATA-artefact-standard` (13), `ARCH-DATA-rework` (8), `gate`,
  `closed-on-red`.
- The 31 prior `ARCH-CU*` scenario ids are prior input only and are dropped from the canonical
  manifest (`acceptance/programme/ARCH-DATA.toml` header); the five canonical scenarios
  `ARCHDATA.1`–`ARCHDATA.5` carry the behavioural proof.

## Exclusions

Application-service, component, interface and data-subject ownership; a second store; any
replacement of the record database; any private infrastructure change. The project boundary is
capability-level C-22 only.

## Constraints and licences

All work is in this repository: the Rust workspace, Postgres 19 migrations, the existing action
registry and the committed catalogue/governance JSON. No third-party licence is introduced. The
governance baseline (`docs/plans/architecture/preliminary/governance-baseline.md`) governs Board,
waivers and contracts; the artefact taxonomy
(`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`) makes
`data_entity_catalog` the mandatory c/hld artefact.
