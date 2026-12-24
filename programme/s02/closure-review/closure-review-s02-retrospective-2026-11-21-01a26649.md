---
document_id: "01a26649-ce88-7023-b755-77dfc1ae430d"
version: 1
title: "Closure review — S02 (retrospective, 2026-11-21)"
project: "S02"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:16:52.335973+00:00"
---

# Closure review — S02 Skeleton (retrospective, 2026-11-21)

## Outcome vs acceptance

- **Two tenants isolated including RLS.** Pass. `apps/server/tests/rls.rs` proves the runtime role sees only its tenant, the owner sees 0, and the superuser sees both; `migrations/0001_platform.sql` carries ENABLE + FORCE RLS with USING and WITH CHECK on the nine tenant-owned tables.
- **Login works.** Pass. The dev principal resolves `dev:<login>` through `membership` (`crates/auth/src/dev.rs`) and the OIDC validator enforces `aud`/`azp` (`crates/auth/src/jwks.rs`); `apps/server/tests/rls.rs` carries the dev path.
- **A job survives a kill.** Pass. `apps/server/tests/jobs_kill.rs` kills a worker mid-handler, reclaims on lease expiry and proves the stale token writes nothing.
- **A long handler is not reclaimed under two workers (issue #2 P2).** Pass at the branch head. `apps/server/tests/jobs_lease_two_workers.rs` runs two real workers with `JOB_LEASE_SECS=2` against a handler held for four leases: attempts stays 1, the stub is called once, the finish is `succeeded`, and the lease is cleared and not resurrected. Local PASS (11.878 s) at d367a4a9; preflight 44938697512 (success).
- **SSE replay.** Pass. `apps/server/tests/events.rs` resumes from `Last-Event-ID` in `seq` order without tenant B's rows.
- **Audit append-only; licence fails closed.** Pass. `crates/store/tests/audit_idempotency.rs` and `crates/auth/tests/licence.rs`.

## Evidence

- `acceptance/programme/S02.toml` run by `scripts/verify-project.py` against the published snapshot at d367a4a9.
- `apps/server/tests/jobs_lease_two_workers.rs` (P2.1–P2.3), local PASS 11.878 s; preflight run 44938697512 (success) on the same SHA.
- The published project brief and evidence outputs (S02), corrected by this batch so they no longer claim issue #2 is an open acceptance item; the closure review you are reading.
- Phase-G review under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Open items

- The PR's CI shards have not yet run `jobs_lease_two_workers`, and the deployed image is not this branch; the merge and deploy gates are the delivery path. Issue #2 closes with the PR. No other item.

## Decision

Close. S02's acceptance is met at the named SHA; the only outstanding item is the delivery gate (PR, CI, deploy), which is outside the project's acceptance record.
