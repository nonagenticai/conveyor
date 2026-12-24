---
document_id: "01a2759a-591b-766d-862e-56fca2609c4c"
version: 1
title: "Architecture Design — S03"
project: "S03"
unit: "S03"
category: "architecture-design"
published_at: "2026-12-14T17:45:41.645335+00:00"
---

# Architecture Design — S03

## Context and boundary
S03 turns the domain into fourteen aggregates as total Rust functions plus the one migration that stores them, so no later slice invents a table. It builds on S02's eleven platform tables and `conveyor_runtime` RLS scope; the gate is SPEC §8 S3: proptest on transitions and schema review. In scope are the fourteen aggregates of §2.3/§2.4, `may_move`, the run/approval/asset transitions, store modules taking `TenantId` under a `_tx` convention, `0002_domain.sql` with columns, FKs, partial uniques, indexes, `ENABLE`+`FORCE` RLS and fourteen policies, and the `catalogue_entry.kind` vocabulary. Out of scope are every route and action, board satellites, channels and delivery, outlines/quality/project_request, models/views/portfolio, documents/repositories/secrets, conversations, procedures, workflow, and the later forward references `run.procedure_id`, `run.workflow_id`, `run.capability_id` and `run.capability_agent_id`.

## Aggregates, tables and actions
The migration creates fourteen tables: `programme`, `project`, `board`, `list`, `card_type`, `card`, `run`, `approval`, `approval_decision`, `governed_asset`, `trace_link`, `catalogue_entry`, `revision` and `andon_state`; it adds no action. The Rust domain carries `ListKind` (`Intake|Active|Waiting|Done|Archive`), `RunStatus` (`Queued|Running|WaitingApproval|Succeeded|Failed|Cancelled`), `ApprovalStatus` (`Pending|Approved|Rejected|Expired|Voided`), `AssetKind` (`Requirement|Principle|Adr`) and `AssetStatus` (`Draft|InReview|Approved|Superseded|Archived`), with `may_move(card, from, to, rules)`, `Run::transition`, `Approval::decide`/`expire` and `GovernedAsset::transition`. `Card` has no `state` field and no accessor naming one; list is the state, and `archived_at` plus `list.kind='archive'` are two depths — the kind is a positionable lane, the stamp is exclusion from every hot index. The partial uniques are `uq_run_live` on root runs and `uq_appr_pending` on `(tenant_id, run_id, gate) WHERE status='pending'`; `catalogue_entry.kind` has no CHECK by design and S03 fixes eleven values, with the project-type matrix stored as one `project_type` row under `meta.matrix`.

## Decisions
S3-D1 stores the matrix as one row (`kind='project_type'`, `code = project_type_code`, `meta.matrix`) rather than a separate matrix kind; S3-D2 makes `archived_at ⇒ list.kind='archive'` the one proptestable archive invariant, with the UI archiving by list kind and only the sweep stamping; S3-D3 denies an absent matrix entry, card type or row. S3-D4 makes `revision.seq = governed_asset.version`, both from 1, so "revision 7" means one thing everywhere; and S3-D5 makes `approval_decision` immutable without a `version`, `andon_state` one lazily created row per tenant keyed by `tenant_id`, and claim TTL a store parameter `DEFAULT_CLAIM_TTL = 900 s`. The design rejects a derived `CardState` cache, `UPDATE card SET status`, Planka's floating-point position with an unwritten compaction job, and porting fr's 224 migrations; `position numeric` uses midpoint insert `(a+b)/2` with `max+1024` on append, and a move writes `list_id, prev_list_id, list_changed_at, position` in one statement.

## Acceptance
The gate runs `cargo test -p conveyor-domain` (proptests (a) and (d) with ≥256 cases), `cargo test -p conveyor-store` (database cases (b) and (c)), `migrate` twice, and SQL checks for at least two `_sqlx_migrations` rows, zero `card` columns named `state`/`status`, zero `CREATE TYPE`, and exactly fourteen `FORCE ROW LEVEL SECURITY` lines. Property (a) has no transition leaving `list.kind` and `archived_at` contradictory; property (b) races 32 distinct users on one card and requires exactly one `Some`, 31 `None`, strict fence growth, and a stale fence writing nothing; property (c) runs 16 concurrent approval inserts and requires one `Ok`, fifteen `ApprovalConflict` and a pending count of one; property (d) requires a terminal run to reject every transition, revision seq dense from 1, and `is_prunable("model")` true past 50 while `"requirement"` is false at any depth. RLS is re-run for all fourteen tables as `conveyor_runtime` with the owner seeing zero and a superuser seeing both, and the schema review is a second reader against §2.3/§2.4 line by line with zero deviations or a reviewed list.

## Architecture artefacts
The design record is `migrations/0002_domain.sql`, the `crates/domain` modules (`id`, `version`, `catalogue`, `board`, `run`, `approval`, `governance`), the `crates/store` modules (`project`, `board`, `list`, `card`, `run`, `approval`, `governance`, `catalogue`, `revision`, `andon`), and the tests `rls_domain`, `claim_race`, `approval_race` and `transitions`. The card-state proof is three executable checks: `information_schema.columns` returns zero rows for `card` with `state`/`status`, an `insta` snapshot pins `serde_json::to_value(&Card)`, and the migration grep is supplementary because `andon_state` does not match on a word boundary. The migration is the schema contract and the proptests are its executable acceptance; no typed `architecture_artifact` row or diagram is recorded by this plan.

Sources: docs/plans/slices/S03-domain-schema.md
