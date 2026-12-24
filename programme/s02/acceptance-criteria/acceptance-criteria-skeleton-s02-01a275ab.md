---
document_id: "01a275ab-70e4-72c6-adff-d096eed353f6"
version: 1
title: "Acceptance criteria — Skeleton (S02)"
project: "S02"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:51:56.972575+00:00"
---

# Acceptance criteria — Skeleton (S02)

## Scenarios

- Two tenants isolated, including RLS: as `conveyor_runtime` scoped to A, `count(*) FROM event` returns zero of B's rows; an insert with B's `tenant_id` fails the policy `WITH CHECK`; the superuser sees both; the owner also sees zero.
- Login works: `Bearer dev:alice` returns 200 on `/api/me`; with `APP_ENV=production` and dev auth set the process exits non-zero.
- The job survives a kill: with `JOB_LEASE_SECS=2` and `kill -9` mid-handler, the restarted worker reclaims the row on lease expiry, `attempts` increments and the stale token writes nothing.
- A legitimate long handler runs exactly once: a handler beyond the lease completes once while a second worker polls the same tenant, and renewal at lease/3 is fenced by the claim token.
- SSE replay: three events; a reconnect with `Last-Event-ID` delivers the later two once each in `seq` order and B's events are absent.
- Scheduling and pruning: two concurrent materialisations create one job; prune loops over `event`, `job` and `idempotency_key` run per tenant inside scoped transactions.
- Audit append-only: `UPDATE audit_event` as the runtime role is permission denied.
- Licence fail-closed: no `app_licence` row gives a 403 problem+json; an unknown status gives 403.
- Migrator safety: `migrate` asserts `rolsuper = false AND rolbypassrls = false` and aborts otherwise; the embedded migration set is exactly `[(1, "platform")]`.
- Compose portability: `db` on 5439, `pgbouncer` on 6439 and `app` on 8930 keep the same port inside and outside; integration tests start their own ephemeral container and a container that cannot start fails, never skips.
- The project gate: the A–D artefacts and the delivery contract exist, the brief and evidence are published, the P2 long-job proof is landed and the project closes through the one gate.

## Verify commands

- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo test -p conveyor-server --test rls -- --nocapture`
- `cargo test -p conveyor-server --test jobs_kill`
- `cargo test -p conveyor-server --test jobs_lease_two_workers`
- `cargo test -p conveyor-server --test events`
- `cargo test -p conveyor-store --test schedule`
- `cargo test -p conveyor-server --test prune`
- `cargo test -p conveyor-store --test audit_idempotency`
- `cargo test -p conveyor-auth --test licence`
- `cargo run -p conveyor-server -- --print-openapi`, with `jq -e` over the emitted document checking the `/api/events` path.
- `cargo run -p conveyor-server -- migrate`
- `psql -v ON_ERROR_STOP=1 -f scripts/db-roles.sql` against the direct owner URL named in `DATABASE_MIGRATE_URL`.
- `docker compose up -d --build` then `curl -sf localhost:8930/health/ready`.
- The S02 acceptance manifest's 16 gate checks, discharged by the programme record at `acceptance/programme/S02.toml`.

## Results

Met. S02 is `status: closed` and `measured_status: built` in the programme seed. The plan's six gate rows are the skeleton's measured target, and the remaining delivery unit, issue #2, landed the P2 two-worker long-handler proof as `apps/server/tests/jobs_lease_two_workers.rs`; P1 (renewal and fencing) and P3 (kill and restart) were already on the merged train. The S02 rework ledger `docs/evidence/rework/S02.json` records 17 checks and 0 failures at `2026-11-26`, including the project close, the approved baseline, the charter gate, the published closure output, the board-approved contract, the compliant Phase-G review, zero active waivers, the PI cadence, plan and objectives, the WSJF inputs, the demo credit and the tranche-1 lesson. Issue #2 is closed.

## Status

met — the plan gate is green and the project closed on the P2 proof at the named SHA.

The status is met: S02 is `status: closed` and `measured_status: built` in the programme seed, the plan's six gate rows are green, and the project closed on the P2 two-worker long-handler proof landed by issue #2 as `apps/server/tests/jobs_lease_two_workers.rs`. The S02 rework ledger records 17 checks and 0 failures at 2026-11-26.

## Links

- Plan §7 gate table; #2; `acceptance/programme/S02.toml`; `docs/evidence/rework/S02.json`; the S02 project row.
