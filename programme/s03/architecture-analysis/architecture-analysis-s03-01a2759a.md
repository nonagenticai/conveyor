---
document_id: "01a2759a-27ac-7635-8fa7-54dab49933e4"
version: 1
title: "Architecture Analysis — S03"
project: "S03"
unit: "S03"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:25.882675+00:00"
---

# Architecture Analysis — S03

## Current state

S02 had shipped `0001_platform.sql` (eleven platform tables), `begin_scoped`, the `conveyor_runtime` role and `domain::{TenantId, Id, Version}`, while `crates/store` carried pool, outbox, jobs, audit and idempotency but no domain query module; the routes were health, `/api/me` and `/api/events`. S03 adds fourteen aggregates — nine from data-architecture §2.3 and five from §2.4 — as total Rust functions in `crates/domain`, the SQL in `crates/store` under `_tx`, and `0002_domain.sql` with columns, foreign keys, partial unique indexes, `ENABLE`+`FORCE` RLS and fourteen policies. The gate is proptest on transitions plus a second-reader schema review against §2.3/§2.4 line by line. The slice fixes the catalogue vocabulary in the same migration so no later slice invents a table or a kind.

## Options considered

Labels are `text` + `CHECK`, never `CREATE TYPE`, because `ALTER TYPE … ADD VALUE` cannot share a transaction with an index on the new label and each migration file is one transaction. The card-type × list matrix is one `catalogue_entry` row (`kind='project_type'`, `code=project_type_code`, `meta.matrix`) rather than a separate matrix kind or a second row. Archive has two depths with distinct jobs: `list.kind='archive'` is a positionable lane the UI drops into, while `archived_at` excludes the card from every hot index and is written only by the sweep, under the proptested invariant `archived_at ⇒ list.kind='archive'`. Concurrency guarantees are partial unique indexes — `uq_run_live` for one live root run per card and `uq_appr_pending` for one pending approval per `(run, gate)` — with `23505` mapped to a typed conflict, never a check-then-insert.

## Risks

List-as-state has no second source: a `CardState` derived from `list.kind` is a read, and caching it recreates fr's disagreement class, so there is no `UPDATE card SET status`. `position numeric` uses midpoint inserts and `max+1024` appends, because Planka's `double precision` halved roughly fifty times before the compaction job nobody wrote. `revision` is unbounded for assets but capped at 50 for models through a job-applied policy on `entity_type`, never a trigger, because a wrong cap deletes history. The partial index, not the handler, is the guarantee; `run_id IS NULL` escapes `uq_appr_pending` because NULLs are distinct, and gate approvals therefore carry a run while card-level ones use `INSERT … WHERE NOT EXISTS`. Every lease test compares `lease_expires_at < now()` in SQL rather than a Rust clock, and `card.board_id` must equal `list.board_id` in the same statement that moves or claims.

## Dependency map

`depends_on: [S02]`; the fourteen tables are the baseline every later slice must not reinvent. S04 adds routes and actions over the aggregates; S05 adds board satellites and the move/archive emitters; S06 builds claims, runs, approvals and andon on `card`, `run`, `approval`, `approval_decision` and `andon_state`; S07 seeds the catalogue. `run.procedure_id` and `run.workflow_id` arrive with S11/S13's foreign keys and `run.capability_id`/`capability_agent_id` with S15's `0020`, never in `0002`, so the edge direction is S02 → S03 → S04/S05/S06, with S11/S13/S15 adding columns later.

Sources: docs/plans/slices/S03-domain-schema.md
