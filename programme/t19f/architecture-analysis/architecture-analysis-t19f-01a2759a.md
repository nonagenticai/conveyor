---
document_id: "01a2759a-5621-7434-ab7c-2381e79b81e4"
version: 1
title: "Architecture Analysis — T19F"
project: "T19F"
unit: "T19F"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:39.742386+00:00"
---

# Architecture Analysis — T19F

## Current state

Measured at `main@2debb226` on 2026-11-24: policy versioning is PARTIAL — `0065_meetings.sql` makes `meeting_type` versioned and immutable and `schedule_tx` refuses a change — but the policy authoring route is ABSENT (`git grep -n 'name = "meetings.type' origin/main -- crates` returns 0 and `authoring.publish` writes no `meeting_type` row). The board binding is ABSENT (`governance_body` has no meeting-type column and `decide_board_tx` writes one approval row directly) and the cadence binding is ABSENT (`programme_cadence` has only `meta` and no action materialises a meeting), while T19's meeting arithmetic and T17's authoring route are DONE and reused. The T19F programme row is ABSENT from `seed/programme.json`, coverage and the programme doc, and the mock UI has a Meetings page but no policy, sitting or cadence panel. The plan therefore closes two seams without rebuilding either consumer.

## Options considered

A policy change is a new versioned release, not an edit: `meeting_type` rows stay immutable, a `kind='policy'` asset is reviewed through `authoring.review` and published by `authoring.publish`, and publication writes `max(version)+1` for the policy key in the same transaction. Because T17 keeps one published row per `(tenant, kind, key)`, a new version needs a new asset key carrying the same `meeting_type_key`, and an in-flight meeting pins `meeting_type_id` and `meeting_type_version` at schedule time rather than following a later version. The board sits through T19's existing `close_item_tx` arithmetic instead of a second decision store, so quorum, required departments, the meeting rule, the linked approval's stricter policy, P4 exclusion and `via='meeting'` rows all come from one implementation, while the direct `architecture.board_decide` path stays unchanged. Cadence materialisation locks the cadence row (`SELECT … FOR UPDATE`) before the existing-instance lookup rather than adding a stronger unique index, because T19's `uq_meeting_live` already owns the slot rule and permits a second scheduled meeting.

## Risks

The route's first check is that an unreviewed policy asset is refused and an already-published asset key cannot be rewritten — a new version needs a new key — which the `meetings_authoring` tests assert. An in-flight meeting must keep its pinned version after a publication, or versioning is theatre. A quorum miss must defer `inquorate` rather than error, and the sitting must leave the direct `board_decide` path working. Cadence materialisation must return the existing non-cancelled instance on a repeat without changing T19's slot contract; a cancelled instance may be replaced. The migration is additive only (`0073_meeting_bindings.sql`, no new table and no FK on a versioned key), and the ledger must reach 68.

## Dependency map

`depends_on: [T19, T17, T9, T10, P0]`; T19 and T17 are built, so the dependency is provenance rather than a frozen construction order. The plan is blocked by #682 (this plan and its artefacts) and related to #606/#650 (T19 implementation and close-out), #655 (`authoring.intakes`, file-adjacent with no ordering), #565/#566 (T18's Meetings screen, screen-local) and #526 (the tranche 2→4 retrospective chain, with T19F staying active). T19F is a follow-on at tranche 6 by the coverage graph, and its closure review defers closure to the tranche-6 review. The direction is T19/T17 → T19F, adding a binding layer without rebuilding T9's board, T10's cadence or the approval primitive.

Sources: docs/plans/T19F-meeting-bindings.md
