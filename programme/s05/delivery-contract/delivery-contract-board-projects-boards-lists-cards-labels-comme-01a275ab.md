---
document_id: "01a275ab-a587-7793-919e-94cbeccb49ea"
version: 1
title: "Delivery Contract — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "artefact:S05:delivery-contract:387539191232b747"
category: "delivery-contract"
published_at: "2026-12-14T17:52:11.673180+00:00"
---

# Delivery Contract — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Commitments

This document is the governed delivery contract `artefact:S05:delivery-contract:387539191232b747` in category `delivery-contract`, recorded under unit `artefact:S05:delivery-contract:387539191232b747`. Its contract of record is `01a223e8-41b7-7774-8e0e-05e152abd1d8`, titled “Delivery contract — S05 Board (retrospective, 2026-11-24)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d29-796d-967b-1e819a4dd40a`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T20:45:56.847541+00:00`, with creation at `2026-11-28T20:45:53.461739+00:00` and last update at `2026-11-28T20:45:56.847541+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S05:delivery-contract:387539191232b747` |
| Unit | `artefact:S05:delivery-contract:387539191232b747` |
| Contract id | `01a223e8-41b7-7774-8e0e-05e152abd1d8` |
| Contract title | Delivery contract — S05 Board (retrospective, 2026-11-24) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d29-796d-967b-1e819a4dd40a` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-28T20:45:56.847541+00:00` |
| Created at | `2026-11-28T20:45:53.461739+00:00` |
| Updated at | `2026-11-28T20:45:56.847541+00:00` |

**Commitments.** S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments.

**Retrospective basis.** `true`

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments.",
      "value": "S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223e8-47ca-7c53-ba64-63066e35306e",
      "approved_at": "2026-11-28T20:45:56.847541+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: project closed 2026-11-21T01:05:43Z (version 7); tranche 4 authorised 2026-11-24T17:04:34Z",
        "approval": "At the 2026-11-24 snapshot S05 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, its compliant Phase-G level is recorded through the rework, and the close gate is decided by an approver other than the requester against acceptance/programme/S05.toml. The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records the out-of-sequence close as a retrospective exception.",
        "commitments": "S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments.",
        "compliance": "S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan \u00a77. The six properties are: (a) replay fidelity \u2014 1,000 cards/10 lists with zero deltas; (b) one winner \u2014 one 200 and one 412 with the current representation, version +1; (c) 1k load \u2014 p95 \u2264 120 ms at 20 rps, five pages \u2264 500 ms; (d) webhook shape \u2014 {event,data,prevData,user} with the register event and *Out payloads; (e) SSE \u2014 card.moved \u2264 200 ms live and on replay; (f) no second store \u2014 one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:45:53.461739+00:00",
      "id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S05 Board (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:45:56.847541+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

Compliance is recorded for contract `01a223e8-41b7-7774-8e0e-05e152abd1d8` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d29-796d-967b-1e819a4dd40a`.

**Compliance.** S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan §7. The six properties are: (a) replay fidelity — 1,000 cards/10 lists with zero deltas; (b) one winner — one 200 and one 412 with the current representation, version +1; (c) 1k load — p95 ≤ 120 ms at 20 rps, five pages ≤ 500 ms; (d) webhook shape — {event,data,prevData,user} with the register event and *Out payloads; (e) SSE — card.moved ≤ 200 ms live and on replay; (f) no second store — one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan §7. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A–D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation.

**Acceptance snapshot.** the live record at the 2026-11-24 rework snapshot: project closed 2026-11-21T01:05:43Z (version 7); tranche 4 authorised 2026-11-24T17:04:34Z

**Manifest.** acceptance/programme/S05.toml

The contract carries the category `delivery-contract` with natural key `artefact:S05:delivery-contract:387539191232b747`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan \u00a77. The six properties are: (a) replay fidelity \u2014 1,000 cards/10 lists with zero deltas; (b) one winner \u2014 one 200 and one 412 with the current representation, version +1; (c) 1k load \u2014 p95 \u2264 120 ms at 20 rps, five pages \u2264 500 ms; (d) webhook shape \u2014 {event,data,prevData,user} with the register event and *Out payloads; (e) SSE \u2014 card.moved \u2264 200 ms live and on replay; (f) no second store \u2014 one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation.",
      "value": "S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan \u00a77. The six properties are: (a) replay fidelity \u2014 1,000 cards/10 lists with zero deltas; (b) one winner \u2014 one 200 and one 412 with the current representation, version +1; (c) 1k load \u2014 p95 \u2264 120 ms at 20 rps, five pages \u2264 500 ms; (d) webhook shape \u2014 {event,data,prevData,user} with the register event and *Out payloads; (e) SSE \u2014 card.moved \u2264 200 ms live and on replay; (f) no second store \u2014 one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223e8-47ca-7c53-ba64-63066e35306e",
      "approved_at": "2026-11-28T20:45:56.847541+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: project closed 2026-11-21T01:05:43Z (version 7); tranche 4 authorised 2026-11-24T17:04:34Z",
        "approval": "At the 2026-11-24 snapshot S05 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, its compliant Phase-G level is recorded through the rework, and the close gate is decided by an approver other than the requester against acceptance/programme/S05.toml. The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records the out-of-sequence close as a retrospective exception.",
        "commitments": "S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments.",
        "compliance": "S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan \u00a77. The six properties are: (a) replay fidelity \u2014 1,000 cards/10 lists with zero deltas; (b) one winner \u2014 one 200 and one 412 with the current representation, version +1; (c) 1k load \u2014 p95 \u2264 120 ms at 20 rps, five pages \u2264 500 ms; (d) webhook shape \u2014 {event,data,prevData,user} with the register event and *Out payloads; (e) SSE \u2014 card.moved \u2264 200 ms live and on replay; (f) no second store \u2014 one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:45:53.461739+00:00",
      "id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S05 Board (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:45:56.847541+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval of contract `01a223e8-41b7-7774-8e0e-05e152abd1d8` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-28T20:45:56.847541+00:00`, `status` `live` and `version` 2.

**Approval.** At the 2026-11-24 snapshot S05 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, its compliant Phase-G level is recorded through the rework, and the close gate is decided by an approver other than the requester against acceptance/programme/S05.toml. The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records the out-of-sequence close as a retrospective exception.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a223e8-47ca-7c53-ba64-63066e35306e` — “approval 01a223e8-47ca-7c53-ba64-63066e35306e — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T20:45:56.847541+00:00`.

The live contract row `01a223e8-41b7-7774-8e0e-05e152abd1d8` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d29-796d-967b-1e819a4dd40a`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T20:45:56.847541+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a223e8-47ca-7c53-ba64-63066e35306e",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a223e8-47ca-7c53-ba64-63066e35306e \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223e8-47ca-7c53-ba64-63066e35306e",
      "approved_at": "2026-11-28T20:45:56.847541+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: project closed 2026-11-21T01:05:43Z (version 7); tranche 4 authorised 2026-11-24T17:04:34Z",
        "approval": "At the 2026-11-24 snapshot S05 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, its compliant Phase-G level is recorded through the rework, and the close gate is decided by an approver other than the requester against acceptance/programme/S05.toml. The accepted P0 issue 01a1fbad-0be3-7557-9402-cfb405a3147c records the out-of-sequence close as a retrospective exception.",
        "commitments": "S05 commits to the board slice - projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE - on one action spine, with replay fidelity at 1,000 cards and 10 lists and zero deltas, one winner under a concurrent If-Match write, the webhook payload shape, SSE delivery live and on replay, and no second store for comments, board memberships or attachments.",
        "compliance": "S05 is assessed clause by clause against the slice gate of `acceptance/programme/S05.toml` and plan \u00a77. The six properties are: (a) replay fidelity \u2014 1,000 cards/10 lists with zero deltas; (b) one winner \u2014 one 200 and one 412 with the current representation, version +1; (c) 1k load \u2014 p95 \u2264 120 ms at 20 rps, five pages \u2264 500 ms; (d) webhook shape \u2014 {event,data,prevData,user} with the register event and *Out payloads; (e) SSE \u2014 card.moved \u2264 200 ms live and on replay; (f) no second store \u2014 one comment, one board_membership, no card_membership, no attachment. Each property is carried by a named test or command in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the closure review, records the level non_conformant, and re-closes on the P0 checks of the acceptance instrument. The closure gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S05.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:45:53.461739+00:00",
      "id": "01a223e8-41b7-7774-8e0e-05e152abd1d8",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S05 Board (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:45:56.847541+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
