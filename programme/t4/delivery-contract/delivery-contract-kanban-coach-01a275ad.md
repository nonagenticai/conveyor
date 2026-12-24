---
document_id: "01a275ad-274a-7266-ba50-85749590bb60"
version: 1
title: "Delivery Contract — Kanban coach"
project: "T4"
unit: "artefact:T4:delivery-contract:5636f80a5ca59422"
category: "delivery-contract"
published_at: "2026-12-14T17:54:07.863998+00:00"
---

# Delivery Contract — Kanban coach

## Commitments

This document is the governed delivery contract `artefact:T4:delivery-contract:5636f80a5ca59422` in category `delivery-contract`, recorded under unit `artefact:T4:delivery-contract:5636f80a5ca59422`. Its contract of record is `01a2240f-ef84-7519-8ff8-7c74f8b90289`, titled “Delivery contract — T4 Kanban coach (retrospective, 2026-11-24)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d33-7e7e-890e-b437b0c78db9`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:29:16.939727+00:00`, with creation at `2026-11-28T21:29:13.857335+00:00` and last update at `2026-11-28T21:29:16.939727+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:T4:delivery-contract:5636f80a5ca59422` |
| Unit | `artefact:T4:delivery-contract:5636f80a5ca59422` |
| Contract id | `01a2240f-ef84-7519-8ff8-7c74f8b90289` |
| Contract title | Delivery contract — T4 Kanban coach (retrospective, 2026-11-24) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d33-7e7e-890e-b437b0c78db9` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-28T21:29:16.939727+00:00` |
| Created at | `2026-11-28T21:29:13.857335+00:00` |
| Updated at | `2026-11-28T21:29:16.939727+00:00` |
| Supersedes | `01a21d2c-88df-7544-8271-da1ba078edf4` |

The contract `01a2240f-ef84-7519-8ff8-7c74f8b90289` supersedes `01a21d2c-88df-7544-8271-da1ba078edf4` — “Delivery contract — T4 Kanban coach (retrospective, U5a) — v2” — a version 3 record with status `superseded`, created `2026-11-27T13:23:07.599224+00:00`, updated `2026-11-28T21:29:13.857335+00:00`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-27T13:23:15.998564+00:00`, and itself superseded by `01a2240f-ef84-7519-8ff8-7c74f8b90289`. The predecessor's recorded fields are:

**Compliance.** T4 is assessed clause by clause against the SPEC_V2 section 12 gate on the post-#831 record. Clause 1 ('an injected failure yields exactly one coach card and one remedy'): the remedy's missing effect (v1-p6-1, P0) is fixed — `coach.remedy` applies the bounded effect in its own transaction (block/move/retry/repull; ask is the gate and writes no effect) and `process_runs.start` refuses a blocked card or a pending ask (409 `coach_blocked` / `coach_ask_pending`), proved by `crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch, a_retry_remedy_lets_the_next_dispatch_run, a_move_remedy_places_the_card}` with the v1 ledger receipt at 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0. Clause 1 remains refuted as a universal by v1-p6-4 (P1, open). Clause 2 ('a repeat signature escalates') stands as proved by `::a_repeat_signature_escalates_instead_of_a_second_card`. Clause 3 ('no coach card about a coach card') stands as proved by `::a_failed_coach_run_never_opens_a_coach_card` and `::a_nested_coach_run_is_refused`. Clause 4 ('a systemic class opens a kata') stands as proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` with `::a_transient_class_opens_no_kata`, and v1-p6-2 remains open. Open findings after this unit: v1-p6-2, v1-p6-3, v1-p6-4, v1-p6-5 (P1) and v1-p6-6 (P2), all tracked in docs/evidence/v1-conformance-findings.json; no P0 remains for T4. The rework's acceptance instrument is `acceptance/programme/T4.toml`.

**Acceptance snapshot.** the #831 fix merged on main at 80f34818 (PR #843, branch head a26e9d6bb), its tests at that head, and the deployed image from merged main

**Delegation ref.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

**Manifest.** acceptance/programme/T4.toml

**Retrospective.** `true`

The contract `01a21d2c-88df-7544-8271-da1ba078edf4` supersedes `01a2028d-942b-759a-ad59-ab9c38629977` — “Delivery contract — T4 Kanban coach (retrospective, U5a)” — a version 3 record with status `superseded`, created `2026-11-22T09:19:22.210541+00:00`, updated `2026-11-27T13:23:07.599224+00:00`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-22T09:19:34.155323+00:00`, and itself superseded by `01a21d2c-88df-7544-8271-da1ba078edf4`. The predecessor's recorded fields are:

**Compliance.** T4 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 ('an injected failure yields exactly one coach card and one remedy') is proved for a first interruption by `crates/actions/tests/coach.rs::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` (line 577) and by the seeded-process test (line 1131), but is refuted as a universal by v1-p6-4: the per-card cap counts every interruption regardless of signature and refuses a fourth failed run with no coach card and no escalation, and `err.card` suppresses coaching when a live root run exists. Clause 2 ('a repeat signature escalates') is proved by `::a_repeat_signature_escalates_instead_of_a_second_card` (line 683). Clause 3 ('no coach card about a coach card') is proved by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) and `::a_nested_coach_run_is_refused` (line 1343). Clause 4 ('a systemic class opens a kata') is proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` (line 816), with `::a_transient_class_opens_no_kata` (line 864), and v1-p6-2 shows the path stores a run id, not a kata with instrument and threshold. The batch admitted four findings — v1-p6-2, v1-p6-4 and v1-p6-5 (P1) and v1-p6-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T4.toml`.

**Acceptance snapshot.** the 2026-11-22 snapshot of the project row (programme.json version 10, updated 2026-11-21T01:08:53Z) and the named tests at HEAD

**Delegation ref.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

**Manifest.** acceptance/programme/T4.toml

**Retrospective.** `true`

**Commitments.** T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card.

**Capacity.** T4 delivers the kanban coach as one write path over the board and the action spine. coach.interrupt opens exactly one coach card and one coach_interruption row keyed by (tenant, card, signature); coach.triage records one class from the closed five-term triage set; coach.remedy applies at most one class from the closed six-term remedy set (retry, move, repull, block, ask, note). The window is the coach.window policy (24 hours by default), the confidence floor is 0.7 (below it the remedy is ask and the coach.ask gate opens the ask_fr process), and a repeat signature inside the window is handled by coach.escalation rather than a second card. A systemic class (conveyor_defect by default) opens one measured kata through kata.open; the kata lifecycle after open belongs to T5 (issue #77).

**Retrospective basis.** `true`

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card.",
      "value": "T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 3,
  "rows": [
    {
      "approval_id": "01a2028d-abf9-78fb-a9c6-eb06c4bdd634",
      "approved_at": "2026-11-22T09:19:34.155323+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the 2026-11-22 snapshot of the project row (programme.json version 10, updated 2026-11-21T01:08:53Z) and the named tests at HEAD",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 ('an injected failure yields exactly one coach card and one remedy') is proved for a first interruption by `crates/actions/tests/coach.rs::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` (line 577) and by the seeded-process test (line 1131), but is refuted as a universal by v1-p6-4: the per-card cap counts every interruption regardless of signature and refuses a fourth failed run with no coach card and no escalation, and `err.card` suppresses coaching when a live root run exists. Clause 2 ('a repeat signature escalates') is proved by `::a_repeat_signature_escalates_instead_of_a_second_card` (line 683). Clause 3 ('no coach card about a coach card') is proved by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) and `::a_nested_coach_run_is_refused` (line 1343). Clause 4 ('a systemic class opens a kata') is proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` (line 816), with `::a_transient_class_opens_no_kata` (line 864), and v1-p6-2 shows the path stores a run id, not a kata with instrument and threshold. The batch admitted four findings \u2014 v1-p6-2, v1-p6-4 and v1-p6-5 (P1) and v1-p6-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-22T09:19:22.210541+00:00",
      "id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a)",
      "updated_at": "2026-11-27T13:23:07.599224+00:00",
      "version": 3
    },
    {
      "approval_id": "01a21d2c-9949-7b5d-bc15-829f5153d494",
      "approved_at": "2026-11-27T13:23:15.998564+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the #831 fix merged on main at 80f34818 (PR #843, branch head a26e9d6bb), its tests at that head, and the deployed image from merged main",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate on the post-#831 record. Clause 1 ('an injected failure yields exactly one coach card and one remedy'): the remedy's missing effect (v1-p6-1, P0) is fixed \u2014 `coach.remedy` applies the bounded effect in its own transaction (block/move/retry/repull; ask is the gate and writes no effect) and `process_runs.start` refuses a blocked card or a pending ask (409 `coach_blocked` / `coach_ask_pending`), proved by `crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch, a_retry_remedy_lets_the_next_dispatch_run, a_move_remedy_places_the_card}` with the v1 ledger receipt at 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0. Clause 1 remains refuted as a universal by v1-p6-4 (P1, open). Clause 2 ('a repeat signature escalates') stands as proved by `::a_repeat_signature_escalates_instead_of_a_second_card`. Clause 3 ('no coach card about a coach card') stands as proved by `::a_failed_coach_run_never_opens_a_coach_card` and `::a_nested_coach_run_is_refused`. Clause 4 ('a systemic class opens a kata') stands as proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` with `::a_transient_class_opens_no_kata`, and v1-p6-2 remains open. Open findings after this unit: v1-p6-2, v1-p6-3, v1-p6-4, v1-p6-5 (P1) and v1-p6-6 (P2), all tracked in docs/evidence/v1-conformance-findings.json; no P0 remains for T4. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-27T13:23:07.599224+00:00",
      "id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "supersedes_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a) \u2014 v2",
      "updated_at": "2026-11-28T21:29:13.857335+00:00",
      "version": 3
    },
    {
      "approval_id": "01a2240f-f585-72d2-9be8-688eed7cd795",
      "approved_at": "2026-11-28T21:29:16.939727+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "SPEC_V2 \u00a712's gate, executable in scripts/check-t4-coach-gate.py and proved by the twelve tests in crates/actions/tests/coach.rs: one interruption yields one coach card, one triage and one remedy; a repeat signature escalates and an escalated signature is not retried; no coach card about a coach card, because a failed coach run never opens one, a nested run is refused, the public card path refuses card_type coach, and the chain settles at one card; a systemic class opens one measured kata, a systemic class without a pinned instrument escalates, and a transient class opens no kata. The manifest is acceptance/programme/T4.toml. The gate is red at the 2026-11-24 snapshot, so this contract records the acceptance terms and does not certify them.",
        "approval": "The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level or a closure.",
        "capacity": "T4 delivers the kanban coach as one write path over the board and the action spine. coach.interrupt opens exactly one coach card and one coach_interruption row keyed by (tenant, card, signature); coach.triage records one class from the closed five-term triage set; coach.remedy applies at most one class from the closed six-term remedy set (retry, move, repull, block, ask, note). The window is the coach.window policy (24 hours by default), the confidence floor is 0.7 (below it the remedy is ask and the coach.ask gate opens the ask_fr process), and a repeat signature inside the window is handled by coach.escalation rather than a second card. A systemic class (conveyor_defect by default) opens one measured kata through kata.open; the kata lifecycle after open belongs to T5 (issue #77).",
        "commitments": "T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card.",
        "compliance": "The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "evidence": "The evidence route is docs/evidence/rework/T4.json (the 2026-11-24 project acceptance run at 2026-11-24T21:07:28Z), docs/evidence/rework/T4-coach-gate.json (the sha-bound run file the instrument writes), the twelve named tests in crates/actions/tests/coach.rs, and the published evidence output 01a1f2c9-b705-7665-b4e9-1b0ea03e5c95. The existing project-brief publication is 01a2028e-0490-74e9-8334-3deb68d10593 (2026-11-22T09:19:58Z); the retrospective's change record is . The snapshot contains no green coach-gate run, and this contract claims none.",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T21:29:13.857335+00:00",
      "id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:29:16.939727+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a2240f-ef84-7519-8ff8-7c74f8b90289` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d33-7e7e-890e-b437b0c78db9`.

**Compliance.** The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open.

**Acceptance.** SPEC_V2 §12's gate, executable in scripts/check-t4-coach-gate.py and proved by the twelve tests in crates/actions/tests/coach.rs: one interruption yields one coach card, one triage and one remedy; a repeat signature escalates and an escalated signature is not retried; no coach card about a coach card, because a failed coach run never opens one, a nested run is refused, the public card path refuses card_type coach, and the chain settles at one card; a systemic class opens one measured kata, a systemic class without a pinned instrument escalates, and a transient class opens no kata. The manifest is acceptance/programme/T4.toml. The gate is red at the 2026-11-24 snapshot, so this contract records the acceptance terms and does not certify them.

**Manifest.** acceptance/programme/T4.toml

**Evidence.** The evidence route is docs/evidence/rework/T4.json (the 2026-11-24 project acceptance run at 2026-11-24T21:07:28Z), docs/evidence/rework/T4-coach-gate.json (the sha-bound run file the instrument writes), the twelve named tests in crates/actions/tests/coach.rs, and the published evidence output 01a1f2c9-b705-7665-b4e9-1b0ea03e5c95. The existing project-brief publication is 01a2028e-0490-74e9-8334-3deb68d10593 (2026-11-22T09:19:58Z); the retrospective's change record is . The snapshot contains no green coach-gate run, and this contract claims none.

The contract carries the category `delivery-contract` with natural key `artefact:T4:delivery-contract:5636f80a5ca59422`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open.",
      "value": "The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 3,
  "rows": [
    {
      "approval_id": "01a2028d-abf9-78fb-a9c6-eb06c4bdd634",
      "approved_at": "2026-11-22T09:19:34.155323+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the 2026-11-22 snapshot of the project row (programme.json version 10, updated 2026-11-21T01:08:53Z) and the named tests at HEAD",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 ('an injected failure yields exactly one coach card and one remedy') is proved for a first interruption by `crates/actions/tests/coach.rs::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` (line 577) and by the seeded-process test (line 1131), but is refuted as a universal by v1-p6-4: the per-card cap counts every interruption regardless of signature and refuses a fourth failed run with no coach card and no escalation, and `err.card` suppresses coaching when a live root run exists. Clause 2 ('a repeat signature escalates') is proved by `::a_repeat_signature_escalates_instead_of_a_second_card` (line 683). Clause 3 ('no coach card about a coach card') is proved by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) and `::a_nested_coach_run_is_refused` (line 1343). Clause 4 ('a systemic class opens a kata') is proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` (line 816), with `::a_transient_class_opens_no_kata` (line 864), and v1-p6-2 shows the path stores a run id, not a kata with instrument and threshold. The batch admitted four findings \u2014 v1-p6-2, v1-p6-4 and v1-p6-5 (P1) and v1-p6-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-22T09:19:22.210541+00:00",
      "id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a)",
      "updated_at": "2026-11-27T13:23:07.599224+00:00",
      "version": 3
    },
    {
      "approval_id": "01a21d2c-9949-7b5d-bc15-829f5153d494",
      "approved_at": "2026-11-27T13:23:15.998564+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the #831 fix merged on main at 80f34818 (PR #843, branch head a26e9d6bb), its tests at that head, and the deployed image from merged main",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate on the post-#831 record. Clause 1 ('an injected failure yields exactly one coach card and one remedy'): the remedy's missing effect (v1-p6-1, P0) is fixed \u2014 `coach.remedy` applies the bounded effect in its own transaction (block/move/retry/repull; ask is the gate and writes no effect) and `process_runs.start` refuses a blocked card or a pending ask (409 `coach_blocked` / `coach_ask_pending`), proved by `crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch, a_retry_remedy_lets_the_next_dispatch_run, a_move_remedy_places_the_card}` with the v1 ledger receipt at 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0. Clause 1 remains refuted as a universal by v1-p6-4 (P1, open). Clause 2 ('a repeat signature escalates') stands as proved by `::a_repeat_signature_escalates_instead_of_a_second_card`. Clause 3 ('no coach card about a coach card') stands as proved by `::a_failed_coach_run_never_opens_a_coach_card` and `::a_nested_coach_run_is_refused`. Clause 4 ('a systemic class opens a kata') stands as proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` with `::a_transient_class_opens_no_kata`, and v1-p6-2 remains open. Open findings after this unit: v1-p6-2, v1-p6-3, v1-p6-4, v1-p6-5 (P1) and v1-p6-6 (P2), all tracked in docs/evidence/v1-conformance-findings.json; no P0 remains for T4. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-27T13:23:07.599224+00:00",
      "id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "supersedes_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a) \u2014 v2",
      "updated_at": "2026-11-28T21:29:13.857335+00:00",
      "version": 3
    },
    {
      "approval_id": "01a2240f-f585-72d2-9be8-688eed7cd795",
      "approved_at": "2026-11-28T21:29:16.939727+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "SPEC_V2 \u00a712's gate, executable in scripts/check-t4-coach-gate.py and proved by the twelve tests in crates/actions/tests/coach.rs: one interruption yields one coach card, one triage and one remedy; a repeat signature escalates and an escalated signature is not retried; no coach card about a coach card, because a failed coach run never opens one, a nested run is refused, the public card path refuses card_type coach, and the chain settles at one card; a systemic class opens one measured kata, a systemic class without a pinned instrument escalates, and a transient class opens no kata. The manifest is acceptance/programme/T4.toml. The gate is red at the 2026-11-24 snapshot, so this contract records the acceptance terms and does not certify them.",
        "approval": "The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level or a closure.",
        "capacity": "T4 delivers the kanban coach as one write path over the board and the action spine. coach.interrupt opens exactly one coach card and one coach_interruption row keyed by (tenant, card, signature); coach.triage records one class from the closed five-term triage set; coach.remedy applies at most one class from the closed six-term remedy set (retry, move, repull, block, ask, note). The window is the coach.window policy (24 hours by default), the confidence floor is 0.7 (below it the remedy is ask and the coach.ask gate opens the ask_fr process), and a repeat signature inside the window is handled by coach.escalation rather than a second card. A systemic class (conveyor_defect by default) opens one measured kata through kata.open; the kata lifecycle after open belongs to T5 (issue #77).",
        "commitments": "T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card.",
        "compliance": "The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "evidence": "The evidence route is docs/evidence/rework/T4.json (the 2026-11-24 project acceptance run at 2026-11-24T21:07:28Z), docs/evidence/rework/T4-coach-gate.json (the sha-bound run file the instrument writes), the twelve named tests in crates/actions/tests/coach.rs, and the published evidence output 01a1f2c9-b705-7665-b4e9-1b0ea03e5c95. The existing project-brief publication is 01a2028e-0490-74e9-8334-3deb68d10593 (2026-11-22T09:19:58Z); the retrospective's change record is . The snapshot contains no green coach-gate run, and this contract claims none.",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T21:29:13.857335+00:00",
      "id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:29:16.939727+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a2240f-ef84-7519-8ff8-7c74f8b90289` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-28T21:29:16.939727+00:00`, `status` `live` and `version` 2.

**Approval.** The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level or a closure.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a2240f-f585-72d2-9be8-688eed7cd795` — “approval 01a2240f-f585-72d2-9be8-688eed7cd795 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:29:16.939727+00:00`.

The live contract row `01a2240f-ef84-7519-8ff8-7c74f8b90289` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d33-7e7e-890e-b437b0c78db9`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T21:29:16.939727+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2240f-f585-72d2-9be8-688eed7cd795",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a2240f-f585-72d2-9be8-688eed7cd795 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 3,
  "rows": [
    {
      "approval_id": "01a2028d-abf9-78fb-a9c6-eb06c4bdd634",
      "approved_at": "2026-11-22T09:19:34.155323+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the 2026-11-22 snapshot of the project row (programme.json version 10, updated 2026-11-21T01:08:53Z) and the named tests at HEAD",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 ('an injected failure yields exactly one coach card and one remedy') is proved for a first interruption by `crates/actions/tests/coach.rs::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` (line 577) and by the seeded-process test (line 1131), but is refuted as a universal by v1-p6-4: the per-card cap counts every interruption regardless of signature and refuses a fourth failed run with no coach card and no escalation, and `err.card` suppresses coaching when a live root run exists. Clause 2 ('a repeat signature escalates') is proved by `::a_repeat_signature_escalates_instead_of_a_second_card` (line 683). Clause 3 ('no coach card about a coach card') is proved by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) and `::a_nested_coach_run_is_refused` (line 1343). Clause 4 ('a systemic class opens a kata') is proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` (line 816), with `::a_transient_class_opens_no_kata` (line 864), and v1-p6-2 shows the path stores a run id, not a kata with instrument and threshold. The batch admitted four findings \u2014 v1-p6-2, v1-p6-4 and v1-p6-5 (P1) and v1-p6-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-22T09:19:22.210541+00:00",
      "id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a)",
      "updated_at": "2026-11-27T13:23:07.599224+00:00",
      "version": 3
    },
    {
      "approval_id": "01a21d2c-9949-7b5d-bc15-829f5153d494",
      "approved_at": "2026-11-27T13:23:15.998564+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the #831 fix merged on main at 80f34818 (PR #843, branch head a26e9d6bb), its tests at that head, and the deployed image from merged main",
        "compliance": "T4 is assessed clause by clause against the SPEC_V2 section 12 gate on the post-#831 record. Clause 1 ('an injected failure yields exactly one coach card and one remedy'): the remedy's missing effect (v1-p6-1, P0) is fixed \u2014 `coach.remedy` applies the bounded effect in its own transaction (block/move/retry/repull; ask is the gate and writes no effect) and `process_runs.start` refuses a blocked card or a pending ask (409 `coach_blocked` / `coach_ask_pending`), proved by `crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch, a_retry_remedy_lets_the_next_dispatch_run, a_move_remedy_places_the_card}` with the v1 ledger receipt at 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0. Clause 1 remains refuted as a universal by v1-p6-4 (P1, open). Clause 2 ('a repeat signature escalates') stands as proved by `::a_repeat_signature_escalates_instead_of_a_second_card`. Clause 3 ('no coach card about a coach card') stands as proved by `::a_failed_coach_run_never_opens_a_coach_card` and `::a_nested_coach_run_is_refused`. Clause 4 ('a systemic class opens a kata') stands as proved only as a `kata.open` process start by `::a_systemic_class_opens_one_kata` with `::a_transient_class_opens_no_kata`, and v1-p6-2 remains open. Open findings after this unit: v1-p6-2, v1-p6-3, v1-p6-4, v1-p6-5 (P1) and v1-p6-6 (P2), all tracked in docs/evidence/v1-conformance-findings.json; no P0 remains for T4. The rework's acceptance instrument is `acceptance/programme/T4.toml`.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-27T13:23:07.599224+00:00",
      "id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "superseded",
      "superseded_by_id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "supersedes_id": "01a2028d-942b-759a-ad59-ab9c38629977",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, U5a) \u2014 v2",
      "updated_at": "2026-11-28T21:29:13.857335+00:00",
      "version": 3
    },
    {
      "approval_id": "01a2240f-f585-72d2-9be8-688eed7cd795",
      "approved_at": "2026-11-28T21:29:16.939727+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance": "SPEC_V2 \u00a712's gate, executable in scripts/check-t4-coach-gate.py and proved by the twelve tests in crates/actions/tests/coach.rs: one interruption yields one coach card, one triage and one remedy; a repeat signature escalates and an escalated signature is not retried; no coach card about a coach card, because a failed coach run never opens one, a nested run is refused, the public card path refuses card_type coach, and the chain settles at one card; a systemic class opens one measured kata, a systemic class without a pinned instrument escalates, and a transient class opens no kata. The manifest is acceptance/programme/T4.toml. The gate is red at the 2026-11-24 snapshot, so this contract records the acceptance terms and does not certify them.",
        "approval": "The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level or a closure.",
        "capacity": "T4 delivers the kanban coach as one write path over the board and the action spine. coach.interrupt opens exactly one coach card and one coach_interruption row keyed by (tenant, card, signature); coach.triage records one class from the closed five-term triage set; coach.remedy applies at most one class from the closed six-term remedy set (retry, move, repull, block, ask, note). The window is the coach.window policy (24 hours by default), the confidence floor is 0.7 (below it the remedy is ask and the coach.ask gate opens the ask_fr process), and a repeat signature inside the window is handled by coach.escalation rather than a second card. A systemic class (conveyor_defect by default) opens one measured kata through kata.open; the kata lifecycle after open belongs to T5 (issue #77).",
        "commitments": "T4 commits to the kanban coach as one write path over the board and the action spine: one interruption yields one coach card, one triage from the closed five-term set and at most one remedy from the closed six-term set; a repeat signature inside the coach.window policy escalates instead of opening a second card; a systemic class opens one measured kata; and no coach card is ever opened about a coach card.",
        "compliance": "The Phase-G findings record the level non_conformant carried by the facts: the live delivery contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b has no published delegation_ref and no active waiver exists, while the acceptance record docs/evidence/rework/T4.json is red on the charter, review, artefact-standard and rework-resolution checks and fifteen mandatory artefact packages remain open.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "evidence": "The evidence route is docs/evidence/rework/T4.json (the 2026-11-24 project acceptance run at 2026-11-24T21:07:28Z), docs/evidence/rework/T4-coach-gate.json (the sha-bound run file the instrument writes), the twelve named tests in crates/actions/tests/coach.rs, and the published evidence output 01a1f2c9-b705-7665-b4e9-1b0ea03e5c95. The existing project-brief publication is 01a2028e-0490-74e9-8334-3deb68d10593 (2026-11-22T09:19:58Z); the retrospective's change record is . The snapshot contains no green coach-gate run, and this contract claims none.",
        "manifest": "acceptance/programme/T4.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T21:29:13.857335+00:00",
      "id": "01a2240f-ef84-7519-8ff8-7c74f8b90289",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a21d2c-88df-7544-8271-da1ba078edf4",
      "title": "Delivery contract \u2014 T4 Kanban coach (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:29:16.939727+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
