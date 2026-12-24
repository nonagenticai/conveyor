---
document_id: "01a27589-e8f8-75a3-8e30-a85825ac2177"
version: 1
title: "Definition of ready — Domain and schema (S03)"
project: "S03"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:25.428538+00:00"
---

# Definition of ready — Domain and schema (S03)

## Independent

The unit's files are one migration and two crate trees: `migrations/0002_domain.sql`, `crates/domain/src/{ids,catalogue,board,run,approval,governance}.rs`, `crates/store/src/{project,board,list,card,run,approval,governance,catalogue,revision,andon}.rs` and `crates/store/tests/{rls_domain,claim_race,approval_race,transitions}.rs`. It ships no route and no action (S04–S06), no board satellite (S05) and no channel (S06); those slices hold their files disjoint from S03's. Its only ordering constraint is the typed dependency on S02.

## Negotiable

The outcome is fixed — 14 aggregates, one schema, the RLS and the machines — while the implementation was settled by the five decisions the plan closes (§9): the matrix is one `project_type` row (S3-D1); `archived_at ⇒ list.kind='archive'` (S3-D2); absent entry, type or row denies (S3-D3); `revision.seq = governed_asset.version` (S3-D4); `approval_decision` is immutable, `andon_state` is one lazy row per tenant, and the claim TTL is a 900 s store parameter (S3-D5). Open question 1 (900 s against `agent`'s 600 s) carries its default and is revisited at S06.

## Valuable

It removes the named gap: before S03 neither the 14 tables nor their Rust machines existed, so S04–S16 had nothing typed to call and every later slice would have invented a table. It is the substrate for S04–S06 (routes, actions and board satellites), S07 (`governed_asset`), S11/S13 (`run.procedure_id` and `run.workflow_id` arrive with their FKs) and S15 (capability columns), and it closes R8 (tenancy typed, never remembered) and R10 (the schema is SPEC §6's model, not fr's 224 migrations transcribed).

## Estimable

Starting state measured: S02 shipped `0001_platform.sql` with 11 tables, `begin_scoped`, `conveyor_runtime` and `domain::{TenantId, Id, Version}`. The plan §6 gives a 13-step build order with every file named, the §7 gate block, and the proptest case count (at least 256).

## Small

One migration file, two crates, four store test files and one schema review. No route, no action, no seed. The 14 tables are one migration because they are one contract, and each migration file is one transaction (data-arch §1.8).

## Testable

Every property carries an executable proof: proptest (a) over archive and kind sequences and (d) over terminal runs and revision pruning, at 256 cases; claim race (b) with 32 users; approval race (c) with 16 concurrent inserts; RLS across 14 tables as `conveyor_runtime`, owner and superuser; and the §7 shell gate for the migration counts, the no-`CREATE TYPE` and the no-`state`/`status` checks. Each acceptance scenario names its command.

## Dependencies

- blocked-by: S02 — `0001_platform.sql`, `begin_scoped`, `conveyor_runtime` and `domain::{TenantId, Id, Version}`.
- blocks: S04–S06 (routes, actions and board satellites sit on these machines and store modules); S07 (`governed_asset` transitions); S11/S13 (the `run.procedure_id` and `run.workflow_id` FKs land with their slices); S15 (capability columns).
- related: `02-DATA-ARCHITECTURE` §2.3/§2.4 (the 14 bodies, verbatim) and §4 (the claim `UPDATE`).

## Notes

Reconstructed for standard v4 on 2026-11-28 from the S03 plan and the built tree; the plan, not an issue list, is the build record.
