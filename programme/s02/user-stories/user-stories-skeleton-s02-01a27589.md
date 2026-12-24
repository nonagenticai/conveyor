---
document_id: "01a27589-af33-77dd-a000-b7245459d644"
version: 1
title: "User stories — Skeleton (S02)"
project: "S02"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:10.894816+00:00"
---

# User stories — Skeleton (S02)

## Personas

- **The runtime client** — a person or agent calling the API under exactly one tenant, authenticated through the realm or through the dev principal.
- **The platform engineer** — runs the one binary as `serve`, `migrate`, `worker` or `admin`, and owns the local compose stack.
- **The delivery worker** — the `worker` subcommand that claims jobs, renews its lease and survives a kill.
- **The SSE consumer** — a UI or agent holding `/api/events` open and resuming with `Last-Event-ID`.
- **The later slice builder** — S03–S12 consume the tenancy, auth, job and SSE contracts instead of re-inventing them.
- **The licensing operator** — owns the `app_licence` rows and the `licence.sync` job.
- **The sign-in user, declared for S12** — signs in through OIDC, signs out, switches tenant and reads `/api/me`.

## Stories

- As a runtime client, I want every request scoped to exactly one tenant through my membership, so that no client-supplied header or path can reach another tenant's rows.
- As a platform engineer, I want one binary with `serve | migrate | worker | admin`, so that the skeleton ships as one artifact with one configuration surface.
- As a platform engineer, I want `migrate` to refuse a role that is superuser or `BYPASSRLS`, so that a mis-provisioned database cannot pass a test while production leaks.
- As a delivery worker, I want a fenced lease token, so that a handler outliving `JOB_LEASE_SECS` runs exactly once and a killed worker's work is reclaimed.
- As an SSE consumer, I want replay from `Last-Event-ID` in `seq` order inside my tenant, so that a dropped connection resumes without duplicates or foreign events.
- As the licensing operator, I want a fail-closed `RequireLicence` that reads `app_licence` only, so that an absent, stale or unknown licence refuses without a synchronous call to the licences service.
- As a later slice builder, I want `TenantId` typed into every store function, so that an unscoped query is a compile error rather than a review comment.
- As a sign-in user, I want the declared `shell/login` surface, so that S12 builds sign-in, sign-out, tenant switch and `/api/me` on a fixed contract.

## Scenarios

- Given the two dev tenants `dev-a` and `dev-b`, when a `conveyor_runtime` request scoped to A reads `event`, then it sees none of B's rows; an insert carrying B's `tenant_id` fails the policy `WITH CHECK`; the superuser sees both; the owner role also sees zero, which proves `FORCE ROW LEVEL SECURITY`.
- Given a handler that outlives `JOB_LEASE_SECS`, when the renewal loop runs, then `renew` extends the lease only with the same `lease_token`.
- Given a worker killed with `kill -9` mid-handler, when a worker restarts, then the row is reclaimed on lease expiry, `attempts` increments and the stale token writes nothing.
- Given three events, when a client reconnects with `Last-Event-ID`, then the later two arrive once each in `seq` order and B's events are absent.
- Given two concurrent runs, when the schedule materialiser fires under `pg_advisory_xact_lock`, then exactly one job is created.
- Given the `/api/events` route is licence-gated, when there is no `app_licence` row, then the response is a 403 problem+json.
- Given `CONVEYOR_DEV_AUTH` set and `Bearer dev:alice`, when `/api/me` is called, then the principal is `alice` in `dev-a`, resolved through `membership`.
- Given `CONVEYOR_DEV_AUTH` set with `APP_ENV=production`, when the process starts, then it exits non-zero.

## Verify

- `cargo test -p conveyor-server --test rls -- --nocapture` — the two-tenant gate as the runtime role, with the superuser positive control and the owner control that proves `FORCE`.
- `cargo test -p conveyor-server --test jobs_kill` and `cargo test -p conveyor-server --test jobs_lease_two_workers` — the kill/restart and the two-worker exactly-once proofs.
- `cargo test -p conveyor-server --test events` — the SSE replay and its tenant scope.
- `cargo test -p conveyor-store --test schedule` and `cargo test -p conveyor-server --test prune` — one job per materialised schedule and per-tenant prune inside scoped transactions.
- `cargo test -p conveyor-store --test audit_idempotency` — the append-only grant and the idempotency key.
- `cargo test -p conveyor-auth --test licence` — the fail-closed licence verdict.
- `cargo run -p conveyor-server -- --print-openapi` — `/api/events` and the other paths in the emitted document.
- `docker compose up -d --build` then `curl -sf localhost:8930/health/ready` — the composed app on the same port inside and outside.
- The project gate is the S02 acceptance manifest's 16 checks, discharged by the programme record.

## Links

- Plan: `docs/plans/slices/S02-skeleton.md` §3, §5, §6, §7, §9.
- Issue: #2, the P2 long-job proof.
- Record: the S02 project row; `acceptance/programme/S02.toml`; `docs/evidence/rework/S02.json`.

## Notes

Reconstructed from the slice plan and the live record on 2026-11-28 for standard v4. S02 is the delivery narrative of the skeleton every later slice builds on; the P2 long-job proof is the part the retrospective rework added.
