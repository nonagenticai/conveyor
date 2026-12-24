---
document_id: "01a27589-e8e7-7613-a1de-45c91f912256"
version: 1
title: "Definition of done — Domain and schema (S03)"
project: "S03"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:13.236737+00:00"
---

# Definition of done — Domain and schema (S03)

## Acceptance criteria

| Scenario | Evidence | Verify |
|---|---|---|
| S03.1 matrix move allowed, forbidden move 409 | `may_move` in `crates/domain/src/board.rs`; the delivery `project_type` matrix row in `0002_domain.sql` | `cargo test -p conveyor-domain board` |
| S03.2 archived card always in an archive list | proptest (a) in `crates/domain/src/board.rs`, 256 cases (measured 2026-11-28) | `cargo test -p conveyor-domain board` |
| S03.3 one live claim, fence renews, stale fence writes nothing | `crates/store/tests/claim_race.rs`; `claim_card_tx` in `crates/store/src/card.rs` | `cargo test -p conveyor-store --test claim_race` |
| S03.4 one pending approval per (run, gate) | `crates/store/tests/approval_race.rs`; `uq_appr_pending` in the migration | `cargo test -p conveyor-store --test approval_race` |
| S03.5 terminal run refuses every transition | `crates/store/tests/transitions.rs`; `uq_run_live` in the migration | `cargo test -p conveyor-store --test transitions` |
| S03.6 card carries no state or status column | measured: the `information_schema` query and the `state` grep both return 0; the `Card` insta snapshot pins the field set | `psql -tAc "select column_name from information_schema.columns where table_name='card' and column_name in ('state','status')"`; `cargo test -p conveyor-domain board` |
| S03.7 RLS isolates all 14 tables | `crates/store/tests/rls_domain.rs`; 14 FORCE policies measured in the migration | `cargo test -p conveyor-store --test rls_domain` |
| S03.8 idempotent migration, 14 tables, 14 policies, 0 CREATE TYPE | measured in `migrations/0002_domain.sql` on 2026-11-28 | `cargo run -p conveyor-server -- migrate` twice; `psql -tAc 'select count(*) from _sqlx_migrations'` = 2; `grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` = 14 |

## Evidence at completion

Measured in this worktree on 2026-11-28: `migrations/0002_domain.sql` holds 14 `CREATE TABLE`, 14 `FORCE ROW LEVEL SECURITY`, the `uq_run_live` and `uq_appr_pending` partial uniques, the `card_lease_pair` CHECK and zero `CREATE TYPE` statements. `crates/domain/src/` carries the aggregate modules and `board.rs` runs its proptest at 256 cases. `crates/store/src/` carries the ten store modules; `card.rs` carries `claim_card_tx`. `crates/store/tests/` carries `rls_domain.rs`, `claim_race.rs`, `approval_race.rs` and `transitions.rs`. The plan's step 13 — schema review by a second reader against §2.3/§2.4, line by line — closes with zero deviations or a reviewed list. No gate command was re-run while composing this document, so the Evidence column names the proof's location and the measured counts; the pass verdict is the §7 gate's last recorded run.

## Repo gate

The plan §7 block: `cargo test -p conveyor-domain` (proptests (a) and (d), at least 256 cases); `cargo test -p conveyor-store` ((b) and (c), against Postgres 18); `migrate` twice; `_sqlx_migrations` at least 2; the `information_schema` zero-row check; zero `CREATE TYPE`; 14 FORCE policies. `crates/domain` depends on serde, uuid, time and thiserror only — no sqlx, tokio or axum. The local compile route (`rbuild --gate`) named in the plan is retired: the compile and lint verdict is the repository's GitHub-hosted preflight and the PR's CI, and the only local gate is the non-compiling one.

## Merge and closure

S03 is one unit — one migration, two crates, four store tests — and ships no route, action or seed. The plan is its build record, so this document cites no issue number. Closure is the §7 gate green plus the step-13 schema review by a second reader; an unreviewed deviation stays an open contract change, not a finding to waive. Out of scope and left to their own slices: every route and action (S04–S06), board satellites (S05), channels (S06), outlines, quality and project_request (S07), models, views and portfolio registers (S08), documents, repositories and secrets (S09), conversations (S10), procedures (S11) and workflow (S13); the capability columns arrive with S15, and `run.procedure_id`/`run.workflow_id` with S11/S13's FKs.

## Links

- Plan: `docs/plans/slices/S03-domain-schema.md` §5, §6, §7, §9; `docs/SPEC.md` §5.3, §6, §8 S3, §11 R8/R10; `02-DATA-ARCHITECTURE` §2.3/§2.4, §4.
- Record: `migrations/0002_domain.sql`, `crates/domain/src/`, `crates/store/src/`, `crates/store/tests/`.
