---
document_id: "01a27589-b928-71d4-a5ed-384c8e7f2d6e"
version: 1
title: "Definition of ready — Skeleton (S02)"
project: "S02"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:11.132124+00:00"
---

# Definition of ready — Skeleton (S02)

## Independent

S02 starts from a docs-only repository — no `Cargo.toml`, no `crates/`, no `.git` (CONTRACT §13). Its tree is file-disjoint from S00's `parity.yaml`, which S02 reads and ignores, and from S01's UI ADR, which reserves `apps/web` as empty. The workspace, migration, roles and crates are new files; the only shared inputs are the plan and the contract. The project's delivery unit is the single issue #2.

## Negotiable

The outcome is fixed: a ten-member workspace over Postgres 18 with eleven platform tables under forced RLS, typed tenancy, OIDC and dev auth, a fail-closed licence gate, a fenced job runner and a replaying SSE stream, gated by the requirement that two tenants are isolated including RLS and that login works (SPEC §8 S2). How it is realised was settled in the slice's seven decisions, S2-D1 to S2-D7: `TenantId` in `crates/domain`, superuser-created roles with a migrating assertion, per-tenant prune loops, `pg_notify` as a doorbell, root `migrations/` embedded via `../../migrations`, dev principals resolved through `membership`, and a dependency-free `apps/web` placeholder.

## Valuable

Before S02 the repository is docs-only: no compiling workspace, no database, no authentication boundary. S02 gives every later slice a running substrate — S03's aggregates, S04's action registry, S07's catalogue and `vector`/`pg_trgm` extensions, S12's UI and S14's cluster deploy all sit on these tables, this pool and this binary. It closes the highest-bug-surface risk the contract names (R8, auth and tenancy) and keeps the Redis ban (R6): rate limits and caches are in-process or advisory locks.

## Estimable

Baseline `main` at the S02 claim, docs-only. The plan names every file, the eleven table bodies, the endpoints, the environment variables and the pinned workspace versions, and its build order is eighteen numbered steps with the command for each. §7's six gate rows are the measured target, so effort is sized against proofs rather than prose.

## Small

One workspace, eight crates and two apps, of which `actions`, `actions-derive`, `render` and `workflow` are empty stubs and `apps/web` is a zero-dependency placeholder. Out of scope by the plan: domain aggregates and tables, the action registry, the board, run and approval endpoints, the Keycloak realm beyond `CONVEYOR_OIDC_ISSUER`, the licences service, cluster deploy and pgbouncer config, pgvector and search, the UI, and `.github/`.

## Testable

Every gate row carries an executable proof: the RLS test runs as `conveyor_runtime` with a superuser positive control and an owner control that proves `FORCE`; login is a 200 on `/api/me` plus a non-zero production refusal; the job proof is `JOB_LEASE_SECS=2` with `kill -9` and the two-worker long-handler test; SSE is a `Last-Event-ID` reconnect; the audit is a failing `UPDATE`; the licence is a 403. The workspace gate is `fmt`, `clippy -D warnings`, `cargo test --workspace`, the OpenAPI print, `migrate` and a composed `/health/ready`.

## Dependencies

- blocked-by: S00, the usage inventory and `parity.yaml`, which S02 reads but does not use; and S01, the UI ADR, which reserves `apps/web` as empty.
- blocks: S03 (domain aggregates and tables), S04 (the action registry), S05 and S06 (board, run and approval endpoints), S07 (the catalogue seed and the `vector` and `pg_trgm` extensions), S12 (the UI, including the declared `shell/login` surface), S14 (the Keycloak realm, cluster deploy, pgbouncer config and DBA-created roles).
- related: D12, the licences service, reached only through `LICENCES_BASE_URL` by `licence.sync` and never synchronously on a core request; CONTRACT §9, tenant comes from membership and never a client header; CONTRACT §13, no `.git`, `.github` or `new-rust-target.sh` in this slice.
- environment: a superuser for `scripts/db-roles.sql`, and the pinned `pgvector/pgvector:0.8.7-pg18` image for compose and tests.

## Notes

Reconstructed for standard v4 on 2026-11-28 from the slice plan, the S02 acceptance manifest and the project row.
