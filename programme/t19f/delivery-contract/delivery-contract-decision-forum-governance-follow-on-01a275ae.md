---
document_id: "01a275ae-89e1-7438-930b-7bb727d4ce7c"
version: 1
title: "Delivery Contract — Decision-forum governance (follow-on)"
project: "T19F"
unit: "artefact:T19F:delivery-contract:f19be660dd12d516"
category: "delivery-contract"
published_at: "2026-12-14T17:57:05.255594+00:00"
---

# Delivery Contract — Decision-forum governance (follow-on)

## Commitments

The live contract row `01a210c8-7ea8-7dc9-8104-700ecfe2905b` — titled "T19F live gate — the sitting subject", status `live`, version 2 — carries no body fields in the record.

The commitments are carried by the contract row `01a210bd-f408-778a-b67e-9b6cf36ca62a` — titled "Delivery contract — T19F forum bindings (2026-11-25)", status `superseded`, version 3, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-25T03:27:03.799814+00:00` under approval `01a210be-08ae-77ff-8656-fd9da2828264`.

Its body lists the commitments as:

1. Migration 0073 is live: the authoring output link, the body and cadence meeting-type keys, and no new index on meeting.
2. A reviewed kind=policy asset publishes the next immutable meeting_type version; an in-flight meeting keeps its pinned version.
3. A board sitting decides a real subject through T19's close_item_tx with per-seat via='meeting' rows; the direct board path is unchanged.
4. cadences.materialise schedules the cadence's meeting once, serialised on the cadence row; a second call returns the first.
5. The slice's acceptance is the live gate recorded in docs/plans/T19F/evidence.md.

The delegation cited by that contract body is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.

```json
{
  "category": "delivery-contract",
  "count": 3,
  "rows": [
    {
      "approval_id": "01a210be-08ae-77ff-8656-fd9da2828264",
      "approved_at": "2026-11-25T03:27:03.799814+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "Migration 0073 is live: the authoring output link, the body and cadence meeting-type keys, and no new index on meeting.",
          "A reviewed kind=policy asset publishes the next immutable meeting_type version; an in-flight meeting keeps its pinned version.",
          "A board sitting decides a real subject through T19's close_item_tx with per-seat via='meeting' rows; the direct board path is unchanged.",
          "cadences.materialise schedules the cadence's meeting once, serialised on the cadence row; a second call returns the first.",
          "The slice's acceptance is the live gate recorded in docs/plans/T19F/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance reviews read the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-25T03:26:53.805668+00:00",
      "id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19F forum bindings (2026-11-25)",
      "updated_at": "2026-11-29T17:54:53.433569+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22872-168d-7aef-8dd8-c459258e07cd",
      "approved_at": "2026-11-29T17:54:56.917171+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": null,
      "created_at": "2026-11-25T03:38:24.653635+00:00",
      "id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-29T17:54:56.917171+00:00",
      "version": 2
    },
    {
      "approval_id": null,
      "approved_at": null,
      "approved_by": null,
      "body": null,
      "created_at": "2026-11-25T08:38:21.802439+00:00",
      "id": "01a211db-1c05-78c9-8607-fea6634193e8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-25T08:41:16.158173+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The live contract row `01a210c8-7ea8-7dc9-8104-700ecfe2905b` — titled "T19F live gate — the sitting subject", status `live`, version 2 — carries no body fields in the record.

The compliance method is carried by the contract row `01a210bd-f408-778a-b67e-9b6cf36ca62a` — titled "Delivery contract — T19F forum bindings (2026-11-25)", status `superseded` — whose body field `compliance_method` states:

> The Architecture Board's Phase-G compliance reviews read the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.

That earlier contract was approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-25T03:27:03.799814+00:00` under approval `01a210be-08ae-77ff-8656-fd9da2828264`, and its body also carries the approval statement quoted under the Approval section below. The live contract `01a210c8-7ea8-7dc9-8104-700ecfe2905b` has a null body in the record, so no separate compliance text is quoted from it.

The delegation cited by that contract body is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.

```json
{
  "category": "delivery-contract",
  "count": 3,
  "rows": [
    {
      "approval_id": "01a210be-08ae-77ff-8656-fd9da2828264",
      "approved_at": "2026-11-25T03:27:03.799814+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "Migration 0073 is live: the authoring output link, the body and cadence meeting-type keys, and no new index on meeting.",
          "A reviewed kind=policy asset publishes the next immutable meeting_type version; an in-flight meeting keeps its pinned version.",
          "A board sitting decides a real subject through T19's close_item_tx with per-seat via='meeting' rows; the direct board path is unchanged.",
          "cadences.materialise schedules the cadence's meeting once, serialised on the cadence row; a second call returns the first.",
          "The slice's acceptance is the live gate recorded in docs/plans/T19F/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance reviews read the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-25T03:26:53.805668+00:00",
      "id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19F forum bindings (2026-11-25)",
      "updated_at": "2026-11-29T17:54:53.433569+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22872-168d-7aef-8dd8-c459258e07cd",
      "approved_at": "2026-11-29T17:54:56.917171+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": null,
      "created_at": "2026-11-25T03:38:24.653635+00:00",
      "id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-29T17:54:56.917171+00:00",
      "version": 2
    },
    {
      "approval_id": null,
      "approved_at": null,
      "approved_by": null,
      "body": null,
      "created_at": "2026-11-25T08:38:21.802439+00:00",
      "id": "01a211db-1c05-78c9-8607-fea6634193e8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-25T08:41:16.158173+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22872-168d-7aef-8dd8-c459258e07cd` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T17:54:56.917171+00:00`, and the request was raised by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approval row approves the live contract `01a210c8-7ea8-7dc9-8104-700ecfe2905b` — titled "T19F live gate — the sitting subject", status `live`, version 2, phase `f`, requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` — carrying approval `01a22872-168d-7aef-8dd8-c459258e07cd` at `2026-11-29T17:54:56.917171+00:00` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`.

The earlier contract row `01a210bd-f408-778a-b67e-9b6cf36ca62a` — titled "Delivery contract — T19F forum bindings (2026-11-25)", status `superseded`, version 3, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-25T03:27:03.799814+00:00` under approval `01a210be-08ae-77ff-8656-fd9da2828264`.

The `approval` statement in its body reads:

> The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.

The delegation cited by that contract body is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.

The earlier contract row `01a211db-1c05-78c9-8607-fea6634193e8` — titled "T19F live gate — the sitting subject", status `superseded`, version 2, with no approver or approval timestamp recorded.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:54:56.917171+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22872-168d-7aef-8dd8-c459258e07cd",
      "kind": "contract_approval",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "approved",
      "title": "approval 01a22872-168d-7aef-8dd8-c459258e07cd \u2014 approved"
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
      "approval_id": "01a210be-08ae-77ff-8656-fd9da2828264",
      "approved_at": "2026-11-25T03:27:03.799814+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
        "commitments": [
          "Migration 0073 is live: the authoring output link, the body and cadence meeting-type keys, and no new index on meeting.",
          "A reviewed kind=policy asset publishes the next immutable meeting_type version; an in-flight meeting keeps its pinned version.",
          "A board sitting decides a real subject through T19's close_item_tx with per-seat via='meeting' rows; the direct board path is unchanged.",
          "cadences.materialise schedules the cadence's meeting once, serialised on the cadence row; a second call returns the first.",
          "The slice's acceptance is the live gate recorded in docs/plans/T19F/evidence.md."
        ],
        "compliance_method": "The Architecture Board's Phase-G compliance reviews read the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "created_at": "2026-11-25T03:26:53.805668+00:00",
      "id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 T19F forum bindings (2026-11-25)",
      "updated_at": "2026-11-29T17:54:53.433569+00:00",
      "version": 3
    },
    {
      "approval_id": "01a22872-168d-7aef-8dd8-c459258e07cd",
      "approved_at": "2026-11-29T17:54:56.917171+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": null,
      "created_at": "2026-11-25T03:38:24.653635+00:00",
      "id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-29T17:54:56.917171+00:00",
      "version": 2
    },
    {
      "approval_id": null,
      "approved_at": null,
      "approved_by": null,
      "body": null,
      "created_at": "2026-11-25T08:38:21.802439+00:00",
      "id": "01a211db-1c05-78c9-8607-fea6634193e8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "superseded",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "T19F live gate \u2014 the sitting subject",
      "updated_at": "2026-11-25T08:41:16.158173+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
