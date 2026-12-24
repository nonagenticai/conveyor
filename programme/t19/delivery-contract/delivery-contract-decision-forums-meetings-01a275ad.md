---
document_id: "01a275ad-1e35-7517-b4c4-2c63ca2711ba"
version: 1
title: "Delivery Contract — Decision forums (meetings)"
project: "T19"
unit: "artefact:T19:delivery-contract:56b4d6ef6991a396"
category: "delivery-contract"
published_at: "2026-12-14T17:53:50.322487+00:00"
---

# Delivery Contract — Decision forums (meetings)

## Commitments

This document is the governed delivery contract `artefact:T19:delivery-contract:56b4d6ef6991a396` in category `delivery-contract`, recorded under unit `artefact:T19:delivery-contract:56b4d6ef6991a396`. Its contract of record is `01a22409-123f-754d-bb53-ba49188449b5`, titled “Delivery contract — T19 Decision forums (meetings) (retrospective, 2026-11-24)”, at version 2 with status `live` and phase code `f`, held for project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:21:47.033293+00:00`, with creation at `2026-11-28T21:21:43.993719+00:00` and last update at `2026-11-28T21:21:47.033293+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:T19:delivery-contract:56b4d6ef6991a396` |
| Unit | `artefact:T19:delivery-contract:56b4d6ef6991a396` |
| Contract id | `01a22409-123f-754d-bb53-ba49188449b5` |
| Contract title | Delivery contract — T19 Decision forums (meetings) (retrospective, 2026-11-24) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-28T21:21:47.033293+00:00` |
| Created at | `2026-11-28T21:21:43.993719+00:00` |
| Updated at | `2026-11-28T21:21:47.033293+00:00` |
| Supersedes | `01a20cea-91bb-77f4-a880-044c90bb5f0e` |

The contract `01a22409-123f-754d-bb53-ba49188449b5` supersedes `01a20cea-91bb-77f4-a880-044c90bb5f0e` — “Delivery contract — T19 decision forums (2026-11-24)” — a version 3 record with status `superseded`, created `2026-11-24T09:37:08.890908+00:00`, updated `2026-11-28T21:21:43.993719+00:00`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-24T09:37:19.527985+00:00`, and itself superseded by `01a22409-123f-754d-bb53-ba49188449b5`. The predecessor's recorded fields are:

**Commitments.**

- The twelve meetings.* actions, the five tables and the approval_decision participant extension are delivered and live (migration 0065).
- The human seat is available in the web room, over Telegram and over MCP, and the first decision across surfaces counts.
- Minutes are a governed asset published behind the chair's approval; the meeting closes only with them.
- The slice's acceptance is the D1–D8 evidence and the live gate recorded in docs/plans/T19/evidence.md.

**Compliance method.** The Architecture Board's Phase-G compliance review reads the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.

**Approval.** The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.

**Delegation ref.** `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`

**Commitments.** T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision.

**Retrospective basis.** This delivery contract is authored retrospectively on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. It reconstructs the compliance record for the decision-forums slice and records the retrospective re-close dated 2026-11-24: the closure and closure_review objects accompany the pack, consistent with the row's status closed and the CLOSED linked issues #605 and #606.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22409-123f-754d-bb53-ba49188449b5",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision.",
      "value": "T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 2,
  "rows": [
    {
      "approval_id": "01a20cea-a68f-7e08-8d0c-399759ef16e0",
      "approved_at": "2026-11-24T09:37:19.527985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "The twelve meetings.* actions, the five tables and the approval_decision participant extension are delivered and live (migration 0065).",
          "The human seat is available in the web room, over Telegram and over MCP, and the first decision across surfaces counts.",
          "Minutes are a governed asset published behind the chair's approval; the meeting closes only with them.",
          "The slice's acceptance is the D1\u2013D8 evidence and the live gate recorded in docs/plans/T19/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-24T09:37:08.890908+00:00",
      "id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": "01a22409-123f-754d-bb53-ba49188449b5",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19 decision forums (2026-11-24)",
      "updated_at": "2026-11-28T21:21:43.993719+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22409-1838-7887-9949-85e2796c05a4",
      "approved_at": "2026-11-28T21:21:47.033293+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The live record at the 2026-11-24 rework snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, status closed, meta measured_status built, tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised at 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; seven approved artefacts; two live contracts; two conformant contract reviews dated 2026-11-24T09:37\u201309:38Z; issues #605 and #606 CLOSED.",
        "approval": "The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 2026-11-24 rests on that record, and the Phase-G verdict is consistent because no acceptance run of the manifest or the eight meetings suites is recorded.",
        "commitments": "T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision.",
        "compliance": "T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T19.toml",
        "retrospective": "This delivery contract is authored retrospectively on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. It reconstructs the compliance record for the decision-forums slice and records the retrospective re-close dated 2026-11-24: the closure and closure_review objects accompany the pack, consistent with the row's status closed and the CLOSED linked issues #605 and #606."
      },
      "created_at": "2026-11-28T21:21:43.993719+00:00",
      "id": "01a22409-123f-754d-bb53-ba49188449b5",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "title": "Delivery contract \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:21:47.033293+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a22409-123f-754d-bb53-ba49188449b5` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`.

**Compliance.** T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass.

**Acceptance snapshot.** The live record at the 2026-11-24 rework snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, status closed, meta measured_status built, tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised at 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; seven approved artefacts; two live contracts; two conformant contract reviews dated 2026-11-24T09:37–09:38Z; issues #605 and #606 CLOSED.

**Manifest.** acceptance/programme/T19.toml

The contract carries the category `delivery-contract` with natural key `artefact:T19:delivery-contract:56b4d6ef6991a396`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22409-123f-754d-bb53-ba49188449b5",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass.",
      "value": "T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 2,
  "rows": [
    {
      "approval_id": "01a20cea-a68f-7e08-8d0c-399759ef16e0",
      "approved_at": "2026-11-24T09:37:19.527985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "The twelve meetings.* actions, the five tables and the approval_decision participant extension are delivered and live (migration 0065).",
          "The human seat is available in the web room, over Telegram and over MCP, and the first decision across surfaces counts.",
          "Minutes are a governed asset published behind the chair's approval; the meeting closes only with them.",
          "The slice's acceptance is the D1\u2013D8 evidence and the live gate recorded in docs/plans/T19/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-24T09:37:08.890908+00:00",
      "id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": "01a22409-123f-754d-bb53-ba49188449b5",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19 decision forums (2026-11-24)",
      "updated_at": "2026-11-28T21:21:43.993719+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22409-1838-7887-9949-85e2796c05a4",
      "approved_at": "2026-11-28T21:21:47.033293+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The live record at the 2026-11-24 rework snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, status closed, meta measured_status built, tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised at 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; seven approved artefacts; two live contracts; two conformant contract reviews dated 2026-11-24T09:37\u201309:38Z; issues #605 and #606 CLOSED.",
        "approval": "The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 2026-11-24 rests on that record, and the Phase-G verdict is consistent because no acceptance run of the manifest or the eight meetings suites is recorded.",
        "commitments": "T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision.",
        "compliance": "T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T19.toml",
        "retrospective": "This delivery contract is authored retrospectively on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. It reconstructs the compliance record for the decision-forums slice and records the retrospective re-close dated 2026-11-24: the closure and closure_review objects accompany the pack, consistent with the row's status closed and the CLOSED linked issues #605 and #606."
      },
      "created_at": "2026-11-28T21:21:43.993719+00:00",
      "id": "01a22409-123f-754d-bb53-ba49188449b5",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "title": "Delivery contract \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:21:47.033293+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a22409-123f-754d-bb53-ba49188449b5` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-28T21:21:47.033293+00:00`, `status` `live` and `version` 2.

**Approval.** The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 2026-11-24 rests on that record, and the Phase-G verdict is consistent because no acceptance run of the manifest or the eight meetings suites is recorded.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a22409-1838-7887-9949-85e2796c05a4` — “approval 01a22409-1838-7887-9949-85e2796c05a4 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T21:21:47.033293+00:00`.

The live contract row `01a22409-123f-754d-bb53-ba49188449b5` retains status `live` at version 2 under phase code `f` for project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T21:21:47.033293+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22409-1838-7887-9949-85e2796c05a4",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22409-1838-7887-9949-85e2796c05a4 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 2,
  "rows": [
    {
      "approval_id": "01a20cea-a68f-7e08-8d0c-399759ef16e0",
      "approved_at": "2026-11-24T09:37:19.527985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "The twelve meetings.* actions, the five tables and the approval_decision participant extension are delivered and live (migration 0065).",
          "The human seat is available in the web room, over Telegram and over MCP, and the first decision across surfaces counts.",
          "Minutes are a governed asset published behind the chair's approval; the meeting closes only with them.",
          "The slice's acceptance is the D1\u2013D8 evidence and the live gate recorded in docs/plans/T19/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-24T09:37:08.890908+00:00",
      "id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": "01a22409-123f-754d-bb53-ba49188449b5",
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19 decision forums (2026-11-24)",
      "updated_at": "2026-11-28T21:21:43.993719+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22409-1838-7887-9949-85e2796c05a4",
      "approved_at": "2026-11-28T21:21:47.033293+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The live record at the 2026-11-24 rework snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, status closed, meta measured_status built, tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised at 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; seven approved artefacts; two live contracts; two conformant contract reviews dated 2026-11-24T09:37\u201309:38Z; issues #605 and #606 CLOSED.",
        "approval": "The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 2026-11-24 rests on that record, and the Phase-G verdict is consistent because no acceptance run of the manifest or the eight meetings suites is recorded.",
        "commitments": "T19 commits to the decision-forums slice: a meeting is a card plus a typed record; an item that decides names exactly one approval; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting rule and the approval policy, with quorum, departments, dual control, evidence and conflict exclusion applied; an observer never counts; and no transcript or chat is a decision.",
        "compliance": "T19 is assessed clause by clause against acceptance/programme/T19.toml, whose P0 gate requires: a meeting is a card plus a typed record; an item that decides names exactly one approval; one position per qualifying seat; close_item writes one approval_decision per qualifying participant with via='meeting'; the item outcome is arithmetic under the stricter of the meeting type's rule and the approval's policy (quorum, required departments, dual control, evidence, P4 conflict exclusion); an observer never counts; a missing required department defers inquorate; an item with no outcome cannot close; and no transcript or chat is a decision. The gate also names the eight suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, plus the web room spec meetings.spec.ts. The snapshot records no rework-time run of these checks; this contract records that limit and claims no fresh pass.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T19.toml",
        "retrospective": "This delivery contract is authored retrospectively on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. It reconstructs the compliance record for the decision-forums slice and records the retrospective re-close dated 2026-11-24: the closure and closure_review objects accompany the pack, consistent with the row's status closed and the CLOSED linked issues #605 and #606."
      },
      "created_at": "2026-11-28T21:21:43.993719+00:00",
      "id": "01a22409-123f-754d-bb53-ba49188449b5",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": "01a20cea-91bb-77f4-a880-044c90bb5f0e",
      "title": "Delivery contract \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T21:21:47.033293+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
