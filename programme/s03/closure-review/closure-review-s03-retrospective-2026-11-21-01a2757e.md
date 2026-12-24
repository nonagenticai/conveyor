---
document_id: "01a2757e-4dbb-722d-ac42-37de2abe0f09"
version: 1
title: "Closure review — S03 (retrospective, 2026-11-21)"
project: "S03"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:04:41.032717+00:00"
---

# Closure review — S03 Domain and schema (retrospective, 2026-11-21)

## Outcome vs acceptance

The SPEC §8 S3 gate, clause by clause:

- **Proptest on transitions (property a).** Pass. `board.rs::archived_implies_the_card_sits_in_an_archive_list` and `::restore_off_a_non_archive_list_is_an_error`: `archived_at.is_some()` implies the card sits in an archive list; restore off a non-archive list is `Err`.
- **Claim (property b).** Pass as tested, with the P1 package recorded. `claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic` produces exactly one grant, fence 1 then strictly increasing renewals, and a stale-fence completion writes nothing. The lease-exclusivity half is not exercised: all 32 racers use `seed.user` and `Version::INITIAL`, and `claim_card_tx` lets the same assignee re-claim an unexpired lease, so the test would pass with the lease arm deleted (v1-s03-1, P1).
- **One pending approval per (run, gate) (property c).** Pass. `approval_race.rs::sixteen_racers_create_exactly_one_pending_approval` — one `Ok`, fifteen `ApprovalConflict`, pending count 1; the partial unique `uq_appr_pending` is the guarantee, and `dual_control_needs_two_distinct_approvers_and_one_decision_each` adds the two-approver rule.
- **Terminal-run and revision invariants (property d).** Pass. `transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense`; `is_prunable('model')` is true past 50 and false for `requirement` at any depth.
- **Schema review.** Pass with two admitted findings. The 14 tables are §2.3/§2.4 column-for-column, with 14 FORCE RLS policies and no `CREATE TYPE`. The archive-exclusion statement over-reaches: only `card_board_list_position_idx` and `card_board_position_idx` carry `archived_at IS NULL`; `card_assignee_lease_idx` and `card_tsv_idx` include stamped cards, and later `card_name_trgm_idx` and `card_wbs_node_idx` add no predicate (v1-s03-2, P2).
- **Tenant isolation.** Pass. `rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser`: runtime scoped to A sees no B rows; a forged `tenant_id=B` insert fails `WITH CHECK`; owner 0; superuser both.
- **Migrations.** Pass. A fresh database applies 2; the second run exits 0 with `_sqlx_migrations` unchanged; no `IF NOT EXISTS`; `migrate.rs` asserts `[(1,"platform"),(2,"domain")]`.
- **Card-state proof.** Pass. `information_schema.columns` for `card` and `(state,status)` returns zero rows; the `insta` snapshot pins `Card`'s field set; the word-boundary grep returns 0.

## Evidence

- Commit `96a3d47b0e43ef871ae42c0bfafac6a677f7a418` (2026-11-12T22:38:46+01:00), 'conveyor: public source snapshot (2026-11-12)' — `migrations/0002_domain.sql` (459 lines, 14 tables, 14 FORCE RLS), `crates/domain/src/board.rs` (629 lines), `crates/store/src/card.rs`, and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs`.
- Published evidence document `01a1e686-d031-739d-ac30-9c0d4d8edffb` (2026-11-16T22:42:37Z, main@cc88052): 0/0 actions, 2/2 modules, 14/14 tables; inventory only, not an acceptance run.
- Project `01a1d039-0d28-743b-86c7-0d0698ed69c1`; programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`; tranche 2 `01a1e9e0-e2ac-786b-ac48-3b8bcdf12188`.
- Accepted P0 issue `U3-EXC-S03` (`01a1fbac-8ec9-717c-be79-6d1b97980743`): 'Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.'
- The snapshot's only tranche review is `01a1ed84-e111-7082-9fa8-7fe77ccc9024` (2026-11-18T07:17:50Z, decision `continue`) for tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`; no tranche-2 review exists.
- This rework records the charter, the Statement of Architecture Work, the delivery contract, the seven A–D artefacts, the scope baseline, the Phase-G review and this closure review; it declares the closure output `closure-review` and publishes the expected outputs `project-brief` and `evidence`.

## Open items

- **v1-s03-1 (P1, package owned by S03).** Either add a race of 32 distinct `app_user`s against one live lease and assert exactly one grant, or remove the same-assignee arm from `claim_card_tx`; restate property (b) to match the renewal semantics. A P1 does not block closure under this programme's manifest.
- **v1-s03-2 (P2, package owned by S03).** Restate the archive claim to name the two board-scan indexes and list the lease and search indexes that deliberately include stamped cards; add `archived_at IS NULL` only where exclusion is intended.
- **The run-tree amendment is later than the plan says.** The 2026-11-09 amendment places the tree in migration 0033; the repository settles it in `0037_run_tree_workflow_step.sql` around `parent_run_id` with `workflow_step_id` rather than the plan's `step_id`.
- **No contemporaneous schema-review record.** The plan requires a second reader against §2.3/§2.4; none exists at the snapshot. This retrospective review re-performs the check and admits the two findings.
- **Tranche 2 is `planned` and unauthorised** at the 2026-11-21T19:24:46Z snapshot (`authorised_at` null, `authorisation_review_id` null). The closure stands on the standing delegation and the accepted P0 exception U3-EXC-S03, not on a tranche-2 review.
- **No project-brief document existed**; this rework publishes it. The plan frontmatter remains `status: planned` although `meta.measured_status` is `built`.

## Decision

Record the compliance level **compliant** and close S03 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` on the P0-only gate of `acceptance/programme/S03.toml`. The two admitted findings are packages owned by S03; a P1 is not a P0 and does not block closure. Re-close the project through the one gate with the closure output `closure-review` and the expected outputs `project-brief` and `evidence`, decided by an approver other than its requester. This is a retrospective record: it states the evidence that exists and does not claim a contemporaneous review that was never written.
