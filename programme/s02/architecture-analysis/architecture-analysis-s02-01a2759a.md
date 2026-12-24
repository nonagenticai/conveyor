---
document_id: "01a2759a-2671-753d-bfa6-0e7b0c6cbc51"
version: 1
title: "Architecture Analysis — S02"
project: "S02"
unit: "S02"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:25.194528+00:00"
---

# Architecture Analysis — S02

## Current state

`conveyor` was docs-only at the slice's start — no `Cargo.toml`, `crates/` or git repo — and CONTRACT §13 records that `scripts/rename.sh` cannot run because there is no `git ls-files`, so the ten-member workspace is hand-built from the template's patterns. S00 had written `parity.yaml`; S01 had recorded the UI ADR and left `apps/web` reserved but empty. S02 delivers one binary (`serve | migrate | worker | admin`) over Postgres 18: eleven platform tables, forced RLS, OIDC and dev auth, a fail-closed licence gate, a fenced job runner and a replaying SSE stream, with exact workspace pins such as tokio 1.53.3, axum 0.8.9 and sqlx 0.9.0. The gate is two tenants isolated including RLS and login working.

## Options considered

The slice records its choices as rejected alternatives: tenant scope comes from a transaction-local `set_config` in `begin_scoped`, never a session `SET` or a client-supplied `ACTIVE_TENANT_HEADER` (CONTRACT §9 forbids the header), and the migrator uses a direct connection because sqlx takes a session advisory lock that a transaction pooler cannot honour. `pg_notify` is a seq-only doorbell, with each subscriber re-querying its own RLS scope, rather than a Redis pub/sub bridge, and this keeps R6's no-Redis rule intact. Roles are superuser-created and the migrator asserts `rolsuper = false AND rolbypassrls = false`, rather than a `DO` block that could swallow `insufficient_privilege`. Dev principals resolve through `membership` to exactly one `(app_user, tenant)`, not through a header, and `migrate --dev-seed` creates `dev-a`/`alice` and `dev-b`/`bob` so every later `dev-a` gate has a principal.

## Risks

RLS owner bypass is the first risk: `ENABLE` alone lets the owner read everything and a superuser bypasses even `FORCE`, so the isolation test runs as `conveyor_runtime` and prints `current_user`, with the owner proving 0 rows and the superuser proving both tenants. `sqlx::migrate!` resolves against the defining crate's manifest directory, so a bare `./migrations` silently means `crates/store/migrations`; the fix is `../../migrations` plus an embedded-set assertion. `LISTEN` is session-scoped and PgBouncer is transaction-pooled, so the listener holds a dedicated direct `DATABASE_LISTEN_URL`, and `pg_notify` carries `seq::text` only because its payload limit is 8,000 bytes. A `set_config` left session-level survives COMMIT and poisons the next client of that backend, the pooler and migrator must never share a connection path, and `Router::merge` versus `OpenApiRouter::merge` can drop paths from the document while the routes still serve.

## Dependency map

`depends_on: [S00]`, and S00's `parity.yaml` is ignored; S01's ADR fixes the UI stack while S02 only ships an empty `apps/web` and leaves the Keycloak realm to S14 (`CONVEYOR_OIDC_ISSUER` is consumed, not created). S03 builds its fourteen aggregates on S02's `0001_platform.sql`, `begin_scoped`, `conveyor_runtime` and `domain::{TenantId, Id, Version}`; S04 registers actions on the invocation and idempotency stores; S06's control plane consumes the `job`, `schedule`, `event`, `audit_event` and SSE replay. The licences service (D12), cluster deploy and pgbouncer configuration (S14), pgvector/search (S07) and the UI (S12) are downstream or out of scope, so the edge direction is S02 → domain/store slices, never back into the platform migration.

Sources: docs/plans/slices/S02-skeleton.md
