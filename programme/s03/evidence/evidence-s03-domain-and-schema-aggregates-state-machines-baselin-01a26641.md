---
document_id: "01a26641-122f-77e8-9108-11c686db928b"
version: 1
title: "Evidence — S03 Domain and schema — aggregates, state machines, baseline domain migration"
project: "S03"
unit: "S03"
category: "evidence"
published_at: "2026-12-11T18:12:32.851069+00:00"
---

# Evidence — S03 Domain and schema (retrospective, 2026-11-21)

## Claim

S03 delivered the conveyor's baseline domain: fourteen tenant-isolated tables in one migration, four Rust state machines and the store primitives that carry the claim, approval, revision and archive invariants, with the SPEC §8 S3 gate proved by named real-Postgres tests and proptests — and with two admitted packages recording where the claims run ahead of the tests.

## Evidence

- **Delivery:** commit `96a3d47b0e43ef871ae42c0bfafac6a677f7a418`, 2026-11-12T22:38:46+01:00, 'conveyor: public source snapshot (2026-11-12)'. No dedicated S03 feature commit and no linked issue exist; the repository enters history with this snapshot, which adds `migrations/0002_domain.sql` (459 lines), `crates/domain/src/board.rs` (629 lines) and `crates/store/tests/claim_race.rs` (134 lines).
- **Schema:** `migrations/0002_domain.sql` creates exactly 14 tables — programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state; `grep -c 'CREATE TABLE'` = 14; `grep -c 'FORCE ROW LEVEL SECURITY'` = 14; zero `CREATE TYPE`. Card indexes at lines 155–161: `card_board_list_position_idx` and `card_board_position_idx` carry `WHERE archived_at IS NULL`; `card_assignee_lease_idx` is partial on `assignee_id IS NOT NULL`; `card_tsv_idx` is `gin(tsv)`.
- **Machines:** `crates/domain/src/board.rs` — `may_move` at line 260, `Card::archive`/`restore`; proptests `archived_implies_the_card_sits_in_an_archive_list` and `restore_off_a_non_archive_list_is_an_error`.
- **Tests:** `crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic`; `approval_race.rs::sixteen_racers_create_exactly_one_pending_approval`, `::dual_control_needs_two_distinct_approvers_and_one_decision_each`, `::a_refused_decision_writes_no_decision_row_even_when_committed`; `transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense`, `::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version`, `::the_store_create_paths_round_trip_every_module`, `::a_project_execution_is_create_or_return_and_the_index_refuses_a_second_live_run`; `rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser`.
- **Claim primitive:** `crates/store/src/card.rs::claim_card_tx` — one `UPDATE … WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; the same assignee may renew an unexpired lease.
- **Published evidence:** document `01a1e686-d031-739d-ac30-9c0d4d8edffb`, 2026-11-16T22:42:37Z, measured at main@cc88052: 0/0 actions, 2/2 modules, 14/14 tables; it records the inventory and does not re-run the acceptance suite.
- **Governance:** project row `01a1d039-0d28-743b-86c7-0d0698ed69c1` closed at 2026-11-21T01:05:32Z; tranche 2 `01a1e9e0-e2ac-786b-ac48-3b8bcdf12188` is `planned` (created 2026-11-17T14:19:51Z, `authorised_at` null, `authorisation_review_id` null); the accepted P0 issue `U3-EXC-S03` (`01a1fbac-8ec9-717c-be79-6d1b97980743`) records the out-of-sequence closure.
- **Admitted findings:** v1-s03-1 (P1) — property (b) is overstated, the 32 racers share one user and one version, and the test would pass with the lease arm deleted; v1-s03-2 (P2) — the 'every hot index filters archived cards' claim is true only of the two board-scan indexes. Both are packages owned by S03.

## Verification

An independent reader can run `cargo test -p conveyor-domain` and `cargo test -p conveyor-store` against a real Postgres 18 database (the plan uses port 5439, never 5432 and never 8000), then run `cargo run -p conveyor-server -- migrate` twice and the four SQL assertions of plan §7: at least two rows in `_sqlx_migrations`; zero `card` state/status columns; zero `CREATE TYPE`; exactly 14 `FORCE ROW LEVEL SECURITY`. The compile/test verdict is the repository's GitHub-hosted `preflight.yml`; the local gate is `cargo fmt --all -- --check` and `cargo metadata --locked --format-version 1`. The rework's acceptance instrument is `acceptance/programme/S03.toml`.

## Links

- Plan: `docs/plans/slices/S03-domain-schema.md`
- Commit: `96a3d47b0e43ef871ae42c0bfafac6a677f7a418`
- Schema: `migrations/0002_domain.sql`
- Published evidence document: `01a1e686-d031-739d-ac30-9c0d4d8edffb`
- Programme: `01a1d039-0d24-7d16-ae52-4841e96ccfac`; project: `01a1d039-0d28-743b-86c7-0d0698ed69c1`; tranche 2: `01a1e9e0-e2ac-786b-ac48-3b8bcdf12188`
- Acceptance instrument: `acceptance/programme/S03.toml`

## Gap

- No contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review existed; this set is retrospective and does not attest contemporaneous intent.
- No dedicated S03 feature commit and no linked issue: the slice enters history in the 2026-11-12 public source snapshot.
- Property (b) is overstated (v1-s03-1): the 32 racers share `seed.user` and `Version::INITIAL`, so the version predicate decides the winner and no test shows a live lease blocking a different claimant.
- The archive-exclusion claim is true only of the two board-scan indexes (v1-s03-2); `card_assignee_lease_idx`, `card_tsv_idx`, `card_name_trgm_idx` and `card_wbs_node_idx` include stamped cards.
- No project-brief document existed at the snapshot; this rework publishes one. The published evidence document records inventory only.
- Tranche 2 is `planned` and unauthorised at the 2026-11-21T19:24:46Z snapshot; the closure rests on the standing delegation and the accepted P0 exception U3-EXC-S03, not on a tranche-2 review.
- The run-tree amendment the plan places in migration 0033 lands in `0037_run_tree_workflow_step.sql` (with `workflow_step_id` rather than the plan's `step_id`); the plan text is stale.
