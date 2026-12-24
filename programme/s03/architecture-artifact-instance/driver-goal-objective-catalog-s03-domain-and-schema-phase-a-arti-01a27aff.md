---
document_id: "01a27aff-24bf-77ae-b2bd-484af44d6990"
version: 1
title: "Driver/Goal/Objective Catalog — S03 Domain and schema (Phase A) - artifact document (2026-11-22)"
project: "S03"
unit: "S03"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:41:24.208776+00:00"
---

## Metadata

- Artefact: Driver/Goal/Objective Catalog — S03 Domain and schema (Phase A)
- Phase: a
- Kind: catalog
- Purpose: The drivers behind the baseline domain, the goal each serves and the objective the migration and the machines install.
- Scope: one migration, list-as-state, claim and lease, approval uniqueness, FORCE RLS, the anti-accretion rule and the archive invariant.

## Entries

- **D1 Fourteen aggregates with no single owning schema / G1 One baseline migration owns the tables** - {"objective": "migrations/0002_domain.sql creates exactly 14 tables (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state); `grep -c 'CREATE TABLE'` returns 14; later slices add tables but never re-invent one (S3 mandate; plan \u00a71)."}
- **D2 A card carries its own status column, which drifts from its list / G2 list.kind is the only state** - {"objective": "`card` has no state or status column; `information_schema.columns` for card and (state,status) returns zero rows; `may_move` reads project_type.meta.matrix and an absent entry, card type or row denies (S3-D1, S3-D3; plan trap 1)."}
- **D3 Two claims can grant the same card / G3 A conditional claim UPDATE with a fence** - {"objective": "claim_card_tx is one `UPDATE \u2026 WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; claim_fence rises on every grant and release is fenced. The lease arm also lets the current assignee renew, so the exclusive reading is the P1 package v1-s03-1."}
- **D4 Two pending approvals per (run, gate) / G4 A partial unique index is the guarantee** - {"objective": "uq_appr_pending (tenant_id, run_id, gate) WHERE status='pending'; a duplicate is 23505 and maps to ApprovalConflict; sixteen concurrent inserts yield one pending row. A NULL run_id escapes the index; the card-level path is S06's (plan trap 5)."}
- **D5 ENABLE RLS still lets the table owner read everything / G5 FORCE RLS on all fourteen tables** - {"objective": "every table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY and the tenant_isolation policy; as conveyor_runtime scoped to A, B's rows are absent and a forged tenant_id=B insert fails WITH CHECK; the owner sees 0 and a superuser both (plan trap 7)."}
- **D6 Porting fr's 224-migration accretion is the largest failure mode / G6 The baseline is SPEC §6, not fr's history** - {"objective": "R10: a column enters only because \u00a72.3/\u00a72.4 names it; a deviation is a contract change; the schema-review step checks every table line by line and records a reviewed list rather than a silent drift (plan trap 10)."}
- **D7 Archive has two notions — a lane and a stamp — that can disagree / G7 One proptestable archive invariant** - {"objective": "archived_at IS NOT NULL implies list.kind='archive', proved by board.rs::archived_implies_the_card_sits_in_an_archive_list; restore off a non-archive list is an error. The stronger claim that every hot index filters archived cards is true only of the two board-scan indexes \u2014 the P2 package v1-s03-2."}

## Links

This catalogue records the drivers behind the S03 baseline domain and opens the S03 artefact chain. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (status built; gate: proptest on transitions and schema review) and from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` §2.3–§2.4. It is listed in the S03 architecture index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and its entries are realised by the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` and the approved Solution Concept Diagram artefact `01a23aa4-b608-7628-b864-29898587924a` whose published document is `01a275ba-f40b-70a8-8a45-0ba9ca418e51`. The index names two contracts governing the project, `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and this artefact carries the phase a, plateau psa placement shown in its Metadata.

## Document

This document is the artefact document of the approved Driver/Goal/Objective Catalog row `01a2020c-5529-792e-adaa-993d63595ce9` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a2020c-684b-7277-b45f-e20c5377ed2b`. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` names the project's recorded artefact set, and the entries above state the checkable objective for each driver against `migrations/0002_domain.sql`, the Rust machines in `crates/domain` and the named store tests. The artefact was authored retrospectively from the S03 plan and the merged domain code ; the P2 review note v1-s03-2 is retained in the Driver/Goal/Objective entries rather than silently dropped.
