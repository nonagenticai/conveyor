---
document_id: "01a27589-c211-7069-947f-8d6749478b5e"
version: 1
title: "Definition of done — Skeleton (S02)"
project: "S02"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:12.095177+00:00"
---

# Definition of done — Skeleton (S02)

## Acceptance criteria

| Criterion | Verify |
|---|---|
| Two tenants isolated, including RLS | `cargo test -p conveyor-server --test rls -- --nocapture` with the runtime, superuser and owner controls |
| Login works | `Bearer dev:alice` gives 200 on `/api/me`; dev auth with `APP_ENV=production` exits non-zero |
| The job survives a kill | `cargo test -p conveyor-server --test jobs_kill` |
| A handler beyond the lease runs exactly once under two workers | `cargo test -p conveyor-server --test jobs_lease_two_workers` |
| SSE replay in `seq` order with no foreign events | `cargo test -p conveyor-server --test events` |
| One job per schedule; prune stays per tenant | `cargo test -p conveyor-store --test schedule`; `cargo test -p conveyor-server --test prune` |
| Audit is append-only and idempotency keys hold | `cargo test -p conveyor-store --test audit_idempotency` |
| The licence fails closed | `cargo test -p conveyor-auth --test licence` |
| The workspace gate | `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; the `--print-openapi` document carried `/api/events`; `cargo run -p conveyor-server -- migrate`; `docker compose up -d --build` with `/health/ready` green |
| The project gate | the 16 checks in `acceptance/programme/S02.toml`, discharged by the record |

## Evidence at completion

S02 is `status: closed` and `measured_status: built`. The programme ledger `docs/evidence/rework/S02.json` records 17 checks and 0 failures at `2026-11-26`, covering the close on the P2 proof, the approved baseline, the charter gate, the published closure output, the board-approved contract, the compliant Phase-G review, zero active waivers, the PI cadence, plan and objectives, the WSJF inputs, the demo credit and the tranche-1 lesson. Issue #2 is closed, and the P2 proof, `apps/server/tests/jobs_lease_two_workers.rs`, is on main.

## Repo gate

The slice gate: `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; the `--print-openapi` document carrying `/api/events`; `cargo run -p conveyor-server -- migrate`; `docker compose up -d --build` with `/health/ready` green. The compile and lint verdict at review is the repository's GitHub-hosted preflight and the pull request's CI; a local compiling `cargo` command is not the gate.

## Merge and closure

Issue #2 closed by its one pull request, and S02 closed through the one gate on the P2 proof at the named SHA. The lane branches are deleted after merge. The closure output is published, and the Phase-G review cites the standing delegation. The tranche-1 review remains the sponsoring group's separate act.

## Links

- Plan §7 gate table; #2; `acceptance/programme/S02.toml`; `docs/evidence/rework/S02.json`; the S02 project row.
