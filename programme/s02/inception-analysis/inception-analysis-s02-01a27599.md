---
document_id: "01a27599-f6d4-731c-8e31-30206541830d"
version: 1
title: "Inception Analysis — S02"
project: "S02"
unit: "S02"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.178361+00:00"
---

# Inception Analysis — S02

## Current state

`conveyor` is docs-only — no `Cargo.toml`, `crates/` or git repository — so `scripts/rename.sh` cannot run (`git ls-files`) and the workspace must be hand-built from the template's patterns; there is no `.git`, `.github` or `new-rust-target.sh` this slice. S00 wrote `parity.yaml`, which S02 ignores, and S01 recorded ADR 0001; `apps/web` is reserved but empty. The source repositories are read locally: `template-rust-service@0c7396a`, `agent@83b8de7` and `strata_rag@b9426c3`. Ports 8930, 5439 and 6439 were free on 2026-11-07, and `cargo`/`rustc` are not on `PATH` without `source [redacted-path]

## Reuse sources

From `agent`: `crates/agent-api/src/tenancy.rs` (`begin_scoped`, `set_tenant`, `lock_tenant_row`, `TenantCtx`, `JobCtx`; tenant row locked first), `migrations/0001_tenancy.sql` (`app_current_tenant()`, `tenant_isolation`, `NOBYPASSRLS`, revoking `_sqlx_migrations`), `auth.rs`/`licensing/gate.rs` (`JwksCache` 600 s with a 30 s floor, `Verifier`, `VerdictGate`, `aud` + `azp`, exhaustive refusal), `sse_hub.rs`/`conversations/hub.rs` (15 s keepalive, `MAX_REPLAY` 200, `Drop` unsubscribe), `provision/outbox.rs` (claim SQL, `lease_until`/`lease_token`, send outside the tx) and the audit grant (`SELECT, INSERT` only) with its scrub. From `template-rust-service`: the version set, `OpenApiRouter`, `AppState`, `from_lookup`, `--print-openapi`, the two-struct OpenAPI pattern, the non-root 65532 image and the fail-never-skip test ladder. From `strata_rag`: the `Tenant(Uuid)` newtype, `OnceLock` metrics and atexit container cleanup. From `fr@6f7c509`: `looksLikeJwt`, the positive-only licence cache and the 14 `setInterval` names as job kinds.

## Build vs reuse

Build the ten-member workspace and one binary (`serve | migrate | worker | admin`) over Postgres 18: `migrations/0001_platform.sql` with eleven tables, forced RLS, roles and policies; `crates/store` with pool, scope, migrator, outbox, jobs, audit and idempotency; `crates/auth` with JWKS, the dev principal and the licence extractor; `crates/api` with health, request id, problem+json, `/api/events` and `/metrics`; and `apps/server`. Reuse the symbols and patterns above, not the code: no client-supplied tenant header (the tenant comes from membership), no Redis (rate limits and caches are in-process or Postgres advisory locks), a runtime role that is `NOSUPERUSER NOBYPASSRLS`, and roles created by a superuser with `migrate` asserting that fact. Out of scope: domain aggregates and tables, the action registry, board/run/approval endpoints, the Keycloak realm, the licences service, cluster deploy, pgvector/search, the UI and git/CI.

## Risks

- **RLS owner bypass**: without `FORCE ROW LEVEL SECURITY` the owner reads everything and an owner-role test passes while production leaks. First check: run the two-tenant test as `conveyor_runtime`, print `current_user`, prove owner 0 and superuser n, and include `WITH CHECK` so a forged `tenant_id` fails.
- **`sqlx::migrate!` path**: the macro resolves against the defining crate's manifest dir, so a bare `"./migrations"` silently means `crates/store/migrations`. First check: point it at `../../migrations` and assert the embedded set is exactly `[(1, "platform")]`.
- **LISTEN versus PgBouncer**: `LISTEN` is session-scoped and the pooler is transaction-pooled. First check: prove `pg_notify` and `curl -N` through a dedicated direct `DATABASE_LISTEN_URL`.
- **`pg_notify` payload limit**: 8,000 bytes; send `seq::text` only. First check: a large-event test must not fail.
- **`set_config` must be transaction-local**: a session `SET` survives COMMIT and poisons the next client. First check: inspect that no session-level `SET` appears.
- **Docker context and secrets**: without `target/`, `.git/` and `.env*` in `.dockerignore` the context is multi-GB and secrets enter the image. First check: measure the context and scan the image.
- **Migrator through the pooler**: sqlx takes a session advisory lock, which a transaction pooler cannot honour. First check: `DATABASE_MIGRATE_URL` is direct and `migrate` is never implicit in `serve`.
- **OpenAPI merge**: a plain `Router::merge` drops the second crate's paths from the document while the routes still serve. First check: `--print-openapi` contains `/api/events`.

Sources: docs/plans/slices/S02-skeleton.md
