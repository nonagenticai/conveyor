---
document_id: "01a26640-e57f-7219-ad05-fb0614814c97"
version: 1
title: "Evidence — S02 Skeleton — workspace, tenancy, auth, jobs, SSE"
project: "S02"
unit: "S02"
category: "evidence"
published_at: "2026-12-11T18:12:25.942060+00:00"
---

# Evidence — S02 Skeleton (retrospective, 2026-11-21)

Recorded retrospectively on 2026-11-21 under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The project's original evidence output was published 2026-11-16T22:42:34Z with id `01a1e686-be0d-74cc-b003-4d26b09fd40b`.

## Claim

S02 delivered the conveyor skeleton: a ten-member Rust workspace and one `conveyor` binary over Postgres 18 with eleven platform tables under forced RLS, OIDC and dev authentication, a fail-closed `app_licence` gate, a fenced job runner and a replaying SSE stream; the S2 gate is two tenants isolated including RLS, and login works.

## Evidence

- `migrations/0001_platform.sql`: exactly the eleven tables `tenant`, `app_user`, `department`, `membership`, `event`, `job`, `schedule`, `audit_event`, `action_invocation`, `idempotency_key` and `app_licence`. The nine tenant-owned tables are ENABLE + FORCE ROW LEVEL SECURITY with one `tenant_isolation` FOR ALL policy carrying USING and WITH CHECK; `membership_self_read` is SELECT-only TO `conveyor_runtime`; `audit_event` loses UPDATE and DELETE after the schema-wide grant.
- `crates/store/src/scope.rs`: `begin_scoped` sets `app.current_tenant` with `set_config($1, $2, true)`; a session-level SET is never used.
- `crates/store/src/jobs.rs`: claim is `FOR UPDATE SKIP LOCKED` with `lease_token`/`lease_until`; `DEFAULT_LEASE_SECS = 60`; expired leases are reclaimed and `attempts` increments; every finish/retry is guarded by `status = 'running' AND lease_token = $token`; exhausted rows go `dead`.
- `crates/store/src/schedule.rs`: materialisation takes `pg_advisory_xact_lock(hashtext('conveyor:schedule'))` first.
- `crates/auth/src/jwks.rs`: `JWKS_TTL = 600 s`, `JWKS_MIN_REFRESH = 30 s`, required `aud` and `azp`; `crates/auth/src/dev.rs` resolves `dev:<login>` through `membership`.
- `crates/auth/src/licence.rs`: `LICENCE_MAX_AGE_SECS = 3600`; absent, stale, expired, revoked and unknown statuses all refuse; `app_licence` is the only source.
- `crates/api/src/routes/events.rs`: `Last-Event-ID` is `event.seq`; replay is `seq > $last AND topic = ANY($topics) ORDER BY seq LIMIT 500` in tenant scope; keepalive 15 s; a 64-slot channel closes a slow client with `resync`.
- Tests present in the tree: `apps/server/tests/rls.rs` (runtime role, owner negative control, superuser positive control), `apps/server/tests/jobs_kill.rs` (`JOB_LEASE_SECS=2`, SIGKILL, reclaim, stale token writes nothing) and `apps/server/tests/events.rs` (replay ordering, tenant filtering, doorbell, resync, licence gate).
- Published output: "Evidence — S02 Skeleton — workspace, tenancy, auth, jobs, SSE", 2026-11-16T22:42:34.693627+00:00, id `01a1e686-be0d-74cc-b003-4d26b09fd40b`.

## Verification

From the repository root at the S02 acceptance snapshot:

```bash
set -euo pipefail
source [redacted-path]
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p conveyor-server -- --print-openapi | jq -e '.paths["/api/events"]'
cargo run -p conveyor-server -- migrate
docker compose up -d --build && curl -sf localhost:8930/health/ready
```

The two-tenant proof is `cargo test -p conveyor-server --test rls -- --nocapture`; it prints `current_user` and the counts so the isolation is visible, not merely green. The manifest `acceptance/programme/S02.toml` is run by `scripts/verify-project.py` against a published snapshot.

## Links

- Plan: `docs/plans/slices/S02-skeleton.md`
- Acceptance manifest: `acceptance/programme/S02.toml`
- Issue #2 (P2 proved at d367a4a9; closes with the lane PR): https://github.com/nonagenticai/conveyor/issues/2
- Published evidence output: `01a1e686-be0d-74cc-b003-4d26b09fd40b`
- Delegation: `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`
- Project: `01a1d039-0d27-7b45-abb5-bf851a4c3d4a`

## Gap

Closed in this batch. The long-job lease/recovery proof under two concurrent workers now exists: `apps/server/tests/jobs_lease_two_workers.rs` (P2.1–P2.3) runs two real `conveyor worker` children with `JOB_LEASE_SECS=2` against a handler held for four leases; the row keeps `attempts = 1`, the stub is called once, the finish is `succeeded`, and the lease is cleared and never resurrected. Local run: `nextest run -p conveyor-server --test jobs_lease_two_workers` -> PASS (11.878 s) at d367a4a9; preflight 44938697512 (success). Pending: the PR's CI shards and the deploy are the delivery gates — the test has not yet run in CI and the deployed image is not this branch; issue #2 remains open only as that gate and closes with the lane PR.
