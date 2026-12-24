---
document_id: "01a27599-fb32-74a6-8928-7637d413846e"
version: 1
title: "Inception Analysis — T19F"
project: "T19F"
unit: "T19F"
category: "inception-analysis"
published_at: "2026-12-14T17:45:10.673008+00:00"
---

# Inception Analysis — T19F

## Current state

Measured at `main@2debb226` (2026-11-24): policy versioning is PARTIAL — `migrations/0065_meetings.sql` makes `meeting_type` versioned and immutable, and `crates/store/src/meetings.rs:schedule_tx` creates v1 and refuses a change ("a policy change is a new version through the governance route") — but the authoring route is ABSENT (`git grep 'name = "meetings.type'` returns 0 and `authoring.publish` writes no `meeting_type` row). Board binding is ABSENT: `0054_architecture.sql`'s `governance_body` has no meeting-type column and `crates/store/src/architecture.rs:decide_board_tx` writes one approval row directly. Cadence binding is ABSENT: `0044_plan_spine.sql`'s `programme_cadence` has only `meta`, and no action materialises a meeting from a cadence row. T19's meeting arithmetic (`close_item_tx`, the 26-scenario D4 evidence) and T17's authoring route (`authoring.intake|draft|review|publish|assets`, `kind='policy'`) are DONE and reused; the mock UI and real app are PARTIAL, and no T19F programme row exists.

## Reuse sources

T19's `crates/store/src/meetings.rs:close_item_tx` supplies the whole outcome arithmetic — quorum, required departments, the meeting rule, the linked approval's stricter policy, P4 exclusion and the `via='meeting'` decision rows — and `uq_meeting_live` owns the slot rule. T17's authoring route supplies the reviewed policy path: one published row per `(tenant, kind, key)`, so a new version needs a new asset key carrying the same `meeting_type_key`. The immutable `meeting_type` v1 and the meeting's pinned `meeting_type_id`/`meeting_type_version` are the versioning primitive the new route publishes into. The mock UI's `meetingsPage` and `apps/web/src/screens/meetings.rs` are the surfaces to extend, not rebuild. Explicitly outside the reuse: a second decision store, a chat/AV/transcript store, a rebuild of T9's board, T10's cadence or the approval primitive, and any LLM that selects agenda items, positions or attendance.

## Build vs reuse

Build migration `0073_meeting_bindings.sql`, additive only: `authoring_asset.published_meeting_type_id` with its `kind='policy'` CHECK and partial unique index, `governance_body.meeting_type_key` and `programme_cadence.meeting_type_key` with blank checks, and no new table or FK on a versioned key. Build five actions — `meetings.type_list|type_get`, `architecture.board_sit_open|board_sit_decide`, `cadences.materialise` — and the changed `authoring.publish` hook that writes the next `max(version)+1` row in the same transaction and records the output link. `architecture.board_sit_decide` calls T19's `close_item_tx` rather than re-deriving outcomes, and `cadences.materialise` locks the cadence row before the existing-instance lookup so the one-instance promise does not become a stronger scheduling rule. The direct `architecture.board_decide` path, the approval primitive, T19's arithmetic and the minutes gate are unchanged.

## Risks

- **A meeting follows a later version**: the policy mutates under a live forum. First check: `policy_publish_versions_meeting_type` — a meeting pinned to v1 still resolves v1 after v2 publishes.
- **Reused asset key**: T17 keeps one published row per `(tenant, kind, key)`. First check: `a_reused_asset_key_is_refused` and a new asset key per version.
- **Double materialisation**: a cadence slot gets two live meetings. First check: `cadence_materialise_is_idempotent` with the row locked `FOR UPDATE`; a cancelled instance may be replaced, and no stronger unique index is added.
- **Quorum miss treated as an error**: it defers. First check: `a_quorum_miss_defers_inquorate`.
- **Direct board path regression**: the sitting becomes the only path. First check: `the_direct_board_decide_path_still_works`.
- **Programme record absent**: the project exists only in the plan. First check: `migrate --seed` plus `programmes.refresh` produce the T19F row, its board and the B7 link, and the strict publish reports no new T19F P0/P1.

Sources: docs/plans/T19F-meeting-bindings.md
