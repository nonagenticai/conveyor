---
document_id: "01a27aff-de62-7333-82c8-0f86236d37ca"
version: 1
title: "Technology Standards Catalog — S03 Domain and schema (Phase D) - artifact document (2026-11-22)"
project: "S03"
unit: "S03"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:42:36.160694+00:00"
---

## Metadata

- Artefact: Technology Standards Catalog — S03 Domain and schema (Phase D)
- Phase: d
- Kind: catalog
- Purpose: The standards S03's schema and store primitives fix for every later slice.
- Scope: Postgres 18 and RLS, the migration set, the partial-index guarantee, time and position types, the `_tx` convention and the error vocabulary.

## Entries

- **PostgreSQL / 18 with ENABLE and FORCE row-level security** - {"usage": "every domain table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY, and the tenant_isolation policy on app_current_tenant(); 14/14 in migrations/0002_domain.sql"}
- **Enumeration storage / text + CHECK, never CREATE TYPE** - {"usage": "ALTER TYPE \u2026 ADD VALUE cannot share a transaction with an index on the new label, and each migration file is one transaction (data-arch \u00a71.8); the file has zero CREATE TYPE"}
- **Concurrency guarantee / a partial unique index, never check-then-insert** - {"usage": "uq_appr_pending and uq_run_live are the guarantee; 23505 maps to a stable conflict; a refused decision writes no row"}
- **Time / timestamptz in UTC; lease tests in SQL** - {"usage": "every lease test is `lease_expires_at < now()` in SQL, never a Rust clock (plan trap 6); claim TTL is a store parameter, DEFAULT_CLAIM_TTL 900 s (S3-D5)"}
- **Position / numeric midpoint, never double precision** - {"usage": "(a+b)/2 between neighbours and max+1024 on append; Planka's double precision loses precision after ~50 halvings; a move writes list_id, prev_list_id, list_changed_at and position in one statement (plan trap 2)"}
- **Store convention / `_tx` functions taking TenantId and a connection** - {"usage": "every store function takes TenantId and a PgConnection, never a pool; the caller owns the transaction; the stratum of tenant scope is begin_scoped"}
- **Migration set / forward-only, numbered, embedded, no IF NOT EXISTS** - {"usage": "store/src/migrate.rs asserts [(1,\"platform\"),(2,\"domain\")]; a file outside the embedded set is a silent no-op (plan trap 9); no IF NOT EXISTS masks failure as a no-op"}
- **Error vocabulary / stable refusals at the action boundary** - {"usage": "409 card-move-not-allowed for a refused matrix move; a stale version is refused; ApprovalConflict from 23505; the domain errors are typed in crates/domain and mapped once in the store"}
- **Rust domain crate / total functions, no I/O** - {"usage": "crates/domain depends on serde, uuid, time and thiserror only \u2014 no sqlx, tokio or axum; the machines are pure and the store carries the SQL"}
- **Verification / real Postgres, then the hosted preflight** - {"usage": "crates/store/tests run against real Postgres 18 on the plan's port 5439 (never 5432, never 8000); the compile/test verdict is preflight.yml; the local gate is cargo fmt --all -- --check and cargo metadata --locked --format-version 1"}

## Links

The Technology Standards Catalog fixes the standards S03's schema and store primitives impose on every later slice. It depends on the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and `docs/plans/02-DATA-ARCHITECTURE.md` §1. It realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` requirements R5, R6 and R8 on the technology side, sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`; the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` shows the components these standards govern.

## Document

This document is the artefact document of the approved Technology Standards Catalog row `01a20247-100c-7dae-ae0b-449bd57b13da` (artifact_kind catalog, version 3, phase d, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20247-2027-71af-a747-b86ecca63e79`. It records the PostgreSQL, enumeration, partial-index, time, position, store, migration, error, domain-crate and verification standards the S03 schema and tests fix, while the live estate note that PostgreSQL 18 was later removed in favour of PostgreSQL 19 remains an owner-level change outside this authored phase D record. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index.
