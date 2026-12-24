---
document_id: "01a27aff-51a3-75f5-9bf0-ed43f4035a6f"
version: 1
title: "Requirements Catalog — S03 Domain and schema (Phase A) - artifact document (2026-11-22)"
project: "S03"
unit: "S03"
category: "architecture-artifact-instance"
published_at: "2026-12-15T18:41:37.180449+00:00"
---

## Metadata

- Artefact: Requirements Catalog — S03 Domain and schema (Phase A)
- Phase: a
- Kind: catalog
- Purpose: The requirements the S03 gate and its contracts must satisfy, each with an executable acceptance.
- Scope: the four gate properties, tenant isolation, migration idempotence, the card-state proof, the catalogue vocabulary and the schema review.

## Entries

- **R1 Property (a) / No transition leaves list.kind and archived_at contradictory** - {"acceptance": "proptest \u2265256 cases: archived_at.is_some() implies from_kind == Archive; restore off a non-archive list is Err. crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error.", "priority": "must"}
- **R2 Property (b) / A claim never succeeds twice without release or expiry** - {"acceptance": "crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic \u2014 exactly one Some, fence 1 then monotonic renewals, stale-fence completion writes nothing. Admitted limit (v1-s03-1): all 32 racers share seed.user and Version::INITIAL, so the version predicate decides the winner and the test would pass with the lease arm deleted.", "priority": "must"}
- **R3 Property (c) / One pending approval per (run, gate)** - {"acceptance": "approval_race.rs::sixteen_racers_create_exactly_one_pending_approval \u2014 one Ok, fifteen ApprovalConflict, pending count 1; uq_appr_pending is the guarantee.", "priority": "must"}
- **R4 Property (d) / Terminal-run and revision invariants** - {"acceptance": "transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense \u2014 a terminal run rejects every transition; revision seq is dense from 1; is_prunable('model') is true past 50 and false for 'requirement' at any depth.", "priority": "must"}
- **R5 Tenant isolation / All fourteen tables isolate runtime, owner and superuser** - {"acceptance": "rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser \u2014 runtime scoped to A sees none of B's rows; a forged tenant_id=B insert fails WITH CHECK; owner 0; superuser both.", "priority": "must"}
- **R6 Migration idempotence / Two migrations, one embedded set, no IF NOT EXISTS** - {"acceptance": "fresh database applies 2; the second `cargo run -p conveyor-server -- migrate` exits 0 with _sqlx_migrations unchanged; store/src/migrate.rs asserts [(1,\"platform\"),(2,\"domain\")]; no `IF NOT EXISTS` in the file.", "priority": "must"}
- **R7 Card-state proof / A card has no state or status column** - {"acceptance": "information_schema.columns for card and column_name in ('state','status') returns zero rows; an insta snapshot pins Card's field set; the plan's word-boundary grep returns 0.", "priority": "must"}
- **R8 FORCE RLS count / Fourteen FORCE policies, no exception** - {"acceptance": "`grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` returns 14; every policy is FOR ALL USING (tenant_id = app_current_tenant()) WITH CHECK (the same).", "priority": "must"}
- **R9 Catalogue vocabulary / Eleven kinds and one delivery matrix row** - {"acceptance": "catalogue_entry.kind has no CHECK by design; S03 fixes the eleven labels (project_type, phase, recipe, wip_limit, gate, capability, deliverable_kind, milestone_kind, priority_level, board_template, architecture_standard); the delivery matrix is one project_type row with code='delivery' and meta.matrix (S3-D1).", "priority": "must"}
- **R10 Schema review / A second reader checks 14 tables against §2.3/§2.4** - {"acceptance": "a line-by-line review yielding 14 tables with zero deviations or a reviewed list. No contemporaneous review record exists; this retrospective review re-performs the check and admits v1-s03-2 (the archive-exclusion claim covers only the two board-scan indexes).", "priority": "must"}
- **R11 Move invariant / A move keeps the boards in agreement and refuses a stale version** - {"acceptance": "transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version \u2014 card.board_id equals list.board_id in the same statement; a move from a stale version is refused (plan trap 8).", "priority": "must"}

## Links

The Requirements Catalog states the eleven requirements the S03 gate and its contracts must satisfy. It derives from the Driver/Goal/Objective Catalog `01a2020c-684b-7277-b45f-e20c5377ed2b` and from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (gate: proptest on transitions and schema review). Its requirements R1–R11 are realised by the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` (document `01a275ba-f40b-70a8-8a45-0ba9ca418e51`), the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`. It is listed in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`.

## Document

This document is the artefact document of the approved Requirements Catalog row `01a20210-ba6d-7f89-9b0a-93932ef5da7b` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20210-cab7-71e6-b75b-552aa081715f`. Each entry names its executable acceptance, from `crates/domain/src/board.rs` proptests and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs` to the migration idempotence check, and the admitted limits recorded as v1-s03-1 and v1-s03-2 remain stated alongside the requirements they qualify. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index of this document.
