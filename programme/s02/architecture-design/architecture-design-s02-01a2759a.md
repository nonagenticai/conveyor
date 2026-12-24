---
document_id: "01a2759a-5620-728d-ada9-9499e40fd692"
version: 1
title: "Architecture Design — S02"
project: "S02"
unit: "S02"
category: "architecture-design"
published_at: "2026-12-14T17:45:38.369678+00:00"
---

# Architecture Design — S02

## Context and boundary
S02 builds the skeleton: a ten-member workspace (eight crates plus two apps) and one binary with `serve | migrate | worker | admin` over Postgres 18, carrying eleven platform tables, forced RLS, OIDC/dev auth, a fail-closed licence gate, a fenced job runner and a replaying SSE stream. It starts from a docs-only repository — no `Cargo.toml`, `crates/` or git — so the workspace is hand-built from the template's patterns, with `apps/web` reserved as an empty placeholder after S01's UI ADR. The gate is SPEC §8 S2: two tenants isolated including RLS, and login works. The 2026-11-09 process-model amendment adds `event.bus_stream_id` and `event.published_at` (migration 0033) and a Redis Streams relay in `apps/server` as a nudge, while Postgres `run`/`run_step`/`event` remain the record and re-deliver after a Redis loss.

## Aggregates, tables and actions
The slice creates exactly eleven tables — `tenant`, `app_user`, `membership`, `department`, `event`, `job`, `schedule`, `audit_event`, `action_invocation`, `idempotency_key`, `app_licence` — and no actions. Its endpoints are `GET /health`, `/health/live` (no DB), `/health/ready` (`SELECT 1` through the runtime pool), `/metrics`, `/api/me` and `/api/events?topics=…`, all in one `OpenApiRouter` whose `--print-openapi` document is emitted before config or DB. `migrations/0001_platform.sql` carries the eleven bodies, `ENABLE`+`FORCE` RLS, the `tenant_isolation` policy with `WITH CHECK`, and grants to `conveyor_runtime` with `REVOKE ALL ON _sqlx_migrations` and `REVOKE UPDATE, DELETE ON audit_event`; roles are superuser-created `conveyor_migrate` (owner) and `conveyor_runtime` (`NOSUPERUSER NOBYPASSRLS`). The job kinds are `event.prune`, `job.prune`, `idempotency.sweep` and `licence.sync`, and `pg_notify('conveyor_event', seq::text)` is a doorbell whose listener holds a dedicated direct connection because `LISTEN` is session-scoped and PgBouncer is transaction-pooled.

## Decisions
S2-D1 puts `TenantId` in `crates/domain` and re-exports it, keeping the `store → domain` dependency direction; S2-D2 has roles created by a superuser and `migrate` assert `rolsuper = false AND rolbypassrls = false`; S2-D3 prunes per tenant in scoped transactions because no `BYPASSRLS` role exists; S2-D4 makes `pg_notify` a doorbell with subscribers re-querying their own scope, so no cross-tenant read path exists. S2-D5 keeps migrations at root `migrations/` embedded through `sqlx::migrate!("../../migrations")`, with a unit test asserting the embedded set; S2-D6 resolves dev principals through `membership`, never a client header; and S2-D7 keeps `apps/web` a dependency-free placeholder. The auth decision rejects a client-supplied tenant (`ACTIVE_TENANT_HEADER` is not carried), a JWT-shaped licence token is a hard 401 rather than a retry, and `RequireLicence` reads `app_licence` only so core requests never call the licences service.

## Acceptance
The gate runs `cargo fmt --check`, workspace clippy with `-D warnings`, `cargo test --workspace`, the OpenAPI document check for `/api/events`, `migrate`, and `docker compose up -d --build` followed by `/health/ready`. The isolation proof runs as `conveyor_runtime` scoped to tenant A and requires zero of B's `event` rows, a forged `tenant_id=B` insert failing `WITH CHECK`, a superuser seeing both, and the owner also seeing zero to prove `FORCE`; the login proof is `Bearer dev:alice` returning 200 on `/api/me`, and `APP_ENV=production` exiting non-zero. The job proof sets `JOB_LEASE_SECS=2`, kills the worker mid-handler with `kill -9`, and requires the row to be reclaimed on lease expiry with `attempts` incremented and a stale token writing nothing. The SSE proof sends three events and requires a reconnect with `Last-Event-ID: <e1.seq>` to deliver e2 and e3 once each in sequence with B's events absent; the audit proof requires `UPDATE audit_event` to be denied as runtime; the licence proof requires 403 problem+json for no row and for an unknown status.

## Architecture artefacts
The design record is the migration, the role script and the served OpenAPI document: `migrations/0001_platform.sql`, `scripts/db-roles.sql`, the `--print-openapi` output, `compose.yaml`, and the server tests `rls.rs`, `events.rs` and `prune.rs` with the store tests `jobs`, `schedule` and `audit_idempotency`. The workspace pins the version set in `[workspace.dependencies]` and gives every crate `#![forbid(unsafe_code)]`, edition 2024 and toolchain 1.99.0. The UI surface `shell/login` is declared for S12 in contract terms only — sign in through OIDC, sign out, tenant switch and the `/api/me` read model — and no UI code is built here. No typed `architecture_artifact` row is recorded by this plan; the migration, role script, OpenAPI document and RLS tests are the design evidence.

Sources: docs/plans/slices/S02-skeleton.md
