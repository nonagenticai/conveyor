---
document: ARCH-DATA/project-brief
version: 1
status: draft
project: ARCH-DATA
category: project-brief
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: project-brief
phase: C
plateau: HLD
---

# ARCH-DATA — Capability catalogue, data truth & portfolio: project brief

## Outcome

ARCH-DATA delivers the **C-22 Data architecture and ownership** capability at ADM phase c / plateau
hld. Its live project row states the desired outcome verbatim: "The capability catalogue is the
authoritative tenant-scoped planning and reporting surface; strategy/campaign anchors are enforced,
the retired duplicate table is dropped and the architecture lives in the database."

The project carries four requirements — **CON-05** (Tenant provisioning outside conveyor),
**CON-07** (One service = one database = one database user), **RQ-10** (Tenant policy rows over
code) and **RQ-14** (Tenant isolation structural) — and one mandatory Phase-C artefact type,
`data_entity_catalog`.

## Business problem

The live project row records the problem: "Capability definitions and their data architecture are
split between legacy tables, seed import and static drafts, and campaigns are not anchored to
strategy sets." The measured landscape behind it is the full-scope data architecture review
(`docs/plans/architecture/data-architecture-review.md`, baseline `main@cb09be41de`, re-measured at
the merged lane tree 2026-12-26): 419 tables in 13 bounded contexts, 326 migration files, 28 core
entities, 4 external service databases (24 migration files, 88 `CREATE TABLE` statements), the
`strata` knowledge store, MinIO object storage, the served record snapshot and the execution
surfaces. Findings `DA-R01`–`DA-R10` record the gaps.

## Boundary

**In:** the data architecture review and roadmap; the capability catalogue and the 9→7 domain
vocabulary (migration `0288_capability_domain_vocabulary.sql`); the database-is-the-truth refactor;
strategy/campaign join anchors and strict `campaign.create`; the retirement of
`business_capability`; tenant provisioning (tenant, first user, one-time licence token); data
governance rows and the governance coverage read model; structural tenant isolation.

**Out, deliberately:** application-service, component, interface and data-subject ownership — the
re-baselined boundary is "capability-level delivery of C-22 (Data architecture and ownership); owns
no application-service, component, interface or data subject" (`a3-remediation-plan.json`). The
project does not replace the record database or invent a second store.

## Governance

The live `development_projects` row is `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — key `ARCH-DATA`,
status `closed`, version 6, tranche 0, `meta.adm_phase = c`, `meta.measured_status = built`,
`meta.track = architecture`, plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.
`programme_id` `01a1d039-0d24-7d16-ae52-4841e96ccfac`, `portfolio_id`
`01a2377d-6a8b-7035-a6e1-2ffd1524c337`, `owner_user_id` `01a1cf1e-09dd-7580-99cc-de395f3e86cc`.

Its 18 declared outputs are the A3 plan's `declared_outputs` list: project-brief, inception-analysis,
architecture-analysis, architecture-design, architecture-artifact, statement-of-architecture-work,
delivery-contract, compliance-review, project-wbs, project-baseline, project-registers,
change-control, user-stories, acceptance-criteria, definition-of-ready, definition-of-done,
evidence, closure-review. Owner decision `OD-27` (2026-12-27) confirms the five ARCH-* projects in
tranche 0.

Separation of duties holds: the role that builds a gate's subject never certifies it. The project
closed on 2026-12-29 (closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved; `projects.close`
approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`).

## Stakeholders

SRO / programme sponsor (the C-22 capability delivered on live evidence); programme architect and
Architecture Board (the data architecture contract, mandatory `data_entity_catalog`, Phase-G
compliance); data owners and stewards (catalogue, ownership, classification, retention); delivery
teams (tenant provisioning, structural isolation, database-is-the-truth); T11 / C2 / S03 / T9 (the
other projects tracing C-22 and the four requirements).

## Constraints and assumptions

- Migrations are forward-only on Postgres 19; every tenant table is `ENABLE`/`FORCE ROW LEVEL
  SECURITY` with a `tenant_isolation` policy on the tenant predicate.
- One service = one database = one database user (CON-07).
- Tenant policy and governance are rows, not code constants (RQ-10); tenancy is structural (RQ-14).
- API routes are unversioned (`/api/<resource>`).
- The database is the truth: the 21 active catalogue capabilities (`C-01…C-10`, `C-12…C-22`) are
  tenant-scoped `capability` rows, not a seed import.
- The live record shows: the approved delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`,
  the Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent), the
  approved scope baseline `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, four approved architecture
  artefacts, 5 accepted work packages and the deliverable `01a2c09b-7ef4-761c-8ab0-9acbc552bcac`
  accepted. The project is closed (version 6, `measured_status: built`).
