---
document_id: "01a27599-fac8-7226-9537-afc4d946392d"
version: 1
title: "Inception Analysis — S03"
project: "S03"
unit: "S03"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.287687+00:00"
---

# Inception Analysis — S03

## Current state

S02 shipped `migrations/0001_platform.sql` (eleven tables), `begin_scoped`, the `conveyor_runtime` role and `domain::{TenantId, Id, Version}`. `crates/store` has pool, outbox, jobs, audit and idempotency but no domain query module; the served routes are health, `/api/me` and `/api/events`. S03 is the one migration and domain layer every later slice builds on: fourteen aggregates from `02-DATA-ARCHITECTURE §2.3/§2.4`, with the domain as total Rust functions and Postgres enforcing the same refusal. `crates/domain` depends only on serde, uuid, time and thiserror — no sqlx, tokio or axum.

## Reuse sources

`02-DATA-ARCHITECTURE §2.3/§2.4` supplies the fourteen table bodies verbatim; a deviation is a contract change. `agent@83b8de7` — `crates/agent-api/src/{lease,tenancy}.rs` and `0190_b8_worker_lease.sql` — supplies the conditional `UPDATE … RETURNING`, the paired-null CHECK and `begin_scoped`, not its resume targets or tenant header. `strata_rag@b9426c3` `store_providers.rs` supplies the `_tx` convention (`put_store_providers_tx`), not its schema. `fr@6f7c509` `100_card_phase_lease.sql` §3.4 supplies the closed-degradation argument ("a lease that grants itself when the arbiter is down is not a lease"), and the `card_*` satellites plus `30-rm-planka` §1's `pm_*` supply a concept list to keep, never a schema to port.

## Build vs reuse

Build `crates/domain`'s machines (`may_move`, `Run::transition`, `Approval::decide`/`expire`, `GovernedAsset::transition`) and `0002_domain.sql` with the fourteen tables, columns, FKs, partial uniques, indexes and forced RLS with fourteen policies; `crates/store` gets the matching `_tx` modules taking `TenantId` first. Build the `catalogue_entry.kind` vocabulary (eleven kinds) with the project-type matrix as one row (`kind='project_type'`, `meta.matrix`) — no separate matrix kind and no second row. Do not port `fr`'s accreted migration history (R10), do not add routes or actions (S04–S06 own them), and do not add the `workflow` table or `run.workflow_id` (dropped by S13's model). Cards carry no `state` column or accessor naming one; list kind is the place and `archived_at` is exclusion.

## Risks

- **List-as-state second source**: a cached `CardState` is fr's disagreement class reborn. First check: `information_schema.columns` for `card` with `column_name IN ('state','status')` returns zero rows.
- **`position numeric` midpoint drift**: repeated `(a+b)/2` runs out of precision, and Planka's `double precision` compaction job was never written. First check: a move writes `list_id, prev_list_id, list_changed_at, position` in one statement and appends with `max+1024`.
- **`governed_asset` forked by kind**: a kind needing a filtered field gets a nullable column, never a second table. First check: `superseded ⇒ superseded_by_id IS NOT NULL` is an immediate CHECK, with both pointers written by the one UPDATE.
- **`revision` pruning**: unbounded for assets, 50 for models, policy on `entity_type` — never a trigger. First check: `is_prunable("model")` true past 50 and false for `"requirement"` at any depth.
- **Partial index versus check-then-insert**: the index is the guarantee. First check: 16 concurrent inserts yield one `Ok` and fifteen `ApprovalConflict`; `run_id IS NULL` escapes `uq_appr_pending` and needs `INSERT … WHERE NOT EXISTS`.
- **RLS**: `ENABLE` alone lets the owner read everything. First check: as `conveyor_runtime` scoped to A, B's rows are absent from all fourteen tables and a forged `tenant_id=B` insert fails; owner sees 0 and superuser both.
- **Denormalised `card.board_id`**: it must equal `list.board_id`. First check: `move_card_tx`/`claim_card_tx` join `list` in the same statement.

Sources: docs/plans/slices/S03-domain-schema.md
