---
document_id: "01a27589-e8e9-77f6-83f9-37935ba7a8fe"
version: 1
title: "Acceptance criteria — Domain and schema (S03)"
project: "S03"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:26.507924+00:00"
---

# Acceptance criteria — Domain and schema (S03)

## Scenarios

- `@verify=S03.1` — a matrix-permitted move (feature card, Active to Waiting) succeeds; Intake to Done is `MoveNotAllowed` and 409 `card-move-not-allowed`; an absent card type, row or matrix entry denies.
- `@verify=S03.2` — over random card, list and kind sequences, `archived_at.is_some()` implies `list.kind = 'archive'`, and restore off a non-archive list is refused.
- `@verify=S03.3` — 32 distinct workers race one card: exactly one `ClaimGranted{claim_fence, version}`, 31 `None`; a stranger at the current version is refused; renewals strictly increase `claim_fence`; a stale-fence completion writes nothing.
- `@verify=S03.4` — 16 concurrent inserts for one (run, gate): one `Ok`, fifteen `ApprovalConflict`, pending count 1.
- `@verify=S03.5` — a terminal run (`succeeded`, `failed`, `cancelled`) refuses every transition, and `uq_run_live` admits one live root run per card.
- `@verify=S03.6` — `information_schema` finds no `state` or `status` column on `card`; the `Card` insta snapshot pins the field set; the word `state` does not appear in `0002_domain.sql`.
- `@verify=S03.7` — as `conveyor_runtime` scoped to A, B's rows are absent from all 14 tables and a forged `tenant_id=B` insert fails `WITH CHECK`; the owner sees 0, a superuser both.
- `@verify=S03.8` — a fresh database applies 2 migrations; a second run exits 0 and leaves `_sqlx_migrations` unchanged; 14 tables, 14 FORCE policies, zero `CREATE TYPE`.

## Verify commands

- `@verify=S03.1` — `cargo test -p conveyor-domain board`
- `@verify=S03.2` — `cargo test -p conveyor-domain board` (proptest (a), 256 cases)
- `@verify=S03.3` — `cargo test -p conveyor-store --test claim_race`
- `@verify=S03.4` — `cargo test -p conveyor-store --test approval_race`
- `@verify=S03.5` — `cargo test -p conveyor-store --test transitions`
- `@verify=S03.6` — `psql -tAc "select column_name from information_schema.columns where table_name='card' and column_name in ('state','status')"` (0 rows, connection from DATABASE_MIGRATE_URL); plus `grep -niE '\bstate\b' migrations/0002_domain.sql` (0)
- `@verify=S03.7` — `cargo test -p conveyor-store --test rls_domain`
- `@verify=S03.8` — `cargo run -p conveyor-server -- migrate` twice, then `psql -tAc 'select count(*) from _sqlx_migrations'` (2); `grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` (14); `grep -ci 'create type' migrations/0002_domain.sql` (0)

## Results

Measured in this worktree on 2026-11-28: `migrations/0002_domain.sql` holds 14 `CREATE TABLE`, 14 `FORCE ROW LEVEL SECURITY`, the `uq_run_live` and `uq_appr_pending` partial uniques, the `card_lease_pair` CHECK and zero `CREATE TYPE` statements. `crates/domain/src/` carries `ids.rs`, `catalogue.rs`, `board.rs` (with `may_move`), `run.rs`, `approval.rs` (`decide`) and `governance.rs` (`transition`); `board.rs` runs its proptest at 256 cases. `crates/store/src/` carries the ten store modules and `card.rs` carries `claim_card_tx`; `crates/store/tests/` carries `rls_domain.rs`, `claim_race.rs`, `approval_race.rs` and `transitions.rs`. No gate command was re-run while composing this document, so this section records the proof's location and the measured counts, not a fresh pass claim.

## Status

built — every artefact and test the plan §5 names is in the tree; the plan §7 gate is the acceptance and stands on its last recorded run, not on a re-run made here. The plan's frontmatter still reads `status: planned` and `issues: none yet`; the tree and the register's `built` row are the closing record, and this document does not rewrite the plan.

## Links

- Plan: `docs/plans/slices/S03-domain-schema.md` §5, §6, §7, §9; `docs/SPEC.md` §5.3, §6, §8 S3, §11 R8/R10.
