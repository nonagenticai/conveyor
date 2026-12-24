---
document_id: "01a275b4-5a15-77a4-ae6c-ac3ffcc3f022"
version: 1
title: "Statement Of Intent — Decision forums (meetings)"
project: "T19"
unit: "artefact:T19:statement-of-intent:374e2cadf884b330"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:35.886448+00:00"
---

# Statement Of Intent — Decision forums (meetings)

## Intended use

T19 makes the meeting the decision forum: `meeting_type` policy, `meeting`, agenda items resolving approvals, attendance and typed positions, quorum and the three decision rules, the closed outcome set, commitments as dependencies or cards, minutes as a governed asset, and human seats with live or asynchronous participation. A meeting is a card over the existing four units, never a fifth record that decides by itself.

This statement is recorded on the live `statement_of_intent` contract `01a23f96-41b6-712d-a367-7f5503e57718` titled "Statement of Intent — T19" at phase `a`, version 2, for project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:45:45.810246+00:00; the record was created at 2026-12-04T05:45:41.424213+00:00 and last updated at 2026-12-04T05:45:45.810246+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-f70a-7f7f-9789-92df8ac0bf9a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-f70a-7f7f-9789-92df8ac0bf9a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:45.810246+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19 makes the meeting the decision forum: `meeting_type` policy, `meeting`, agenda items resolving approvals, attendance and typed positions, quorum and the three decision rules, the closed outcome set, commitments as dependencies or cards, minutes as a governed asset, and human seats with live or asynchronous participation. A meeting is a card over the existing four units, never a fifth record that decides by itself.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T19 gate: a three-department board meeting decides its agenda items by recorded majority with a recorded dissent; an item missing a required department is deferred `inquorate` and cannot be decided; a meeting cannot lower a linked approval's dual control or waive its evidence; the owner decides one item in the web meeting room and another asynchronously from the agent front end over MCP, both recorded `via='meeting'`; minutes publish behind the chair's gate and every action becomes a card; a forum with no decision over a cycle is flagged.",
        "Ownership": "T19 is the owning V2 delivery project; the chair adopts the agenda and publishes the minutes behind the chair's gate, each qualifying seat writes one `approval_decision` row (`via='meeting'`), and the LLM drafts agendas, pre-reads and minutes but never selects, decides, infers a position or marks attendance."
      },
      "created_at": "2026-12-04T05:45:41.424213+00:00",
      "enacting_actions": [],
      "id": "01a23f96-41b6-712d-a367-7f5503e57718",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19",
      "updated_at": "2026-12-04T05:45:45.810246+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

T19 is the owning V2 delivery project; the chair adopts the agenda and publishes the minutes behind the chair's gate, each qualifying seat writes one `approval_decision` row (`via='meeting'`), and the LLM drafts agendas, pre-reads and minutes but never selects, decides, infers a position or marks attendance.

Ownership of this intent is recorded against contract `01a23f96-41b6-712d-a367-7f5503e57718` ("Statement of Intent — T19", status `live`, phase `a`, version 2, project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:45:45.810246+00:00; the record was created at 2026-12-04T05:45:41.424213+00:00 and updated at 2026-12-04T05:45:45.810246+00:00. The live meta gate for this record is `01a26900-f70a-7f7f-9789-92df8ac0bf9a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:45.810246+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19 makes the meeting the decision forum: `meeting_type` policy, `meeting`, agenda items resolving approvals, attendance and typed positions, quorum and the three decision rules, the closed outcome set, commitments as dependencies or cards, minutes as a governed asset, and human seats with live or asynchronous participation. A meeting is a card over the existing four units, never a fifth record that decides by itself.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T19 gate: a three-department board meeting decides its agenda items by recorded majority with a recorded dissent; an item missing a required department is deferred `inquorate` and cannot be decided; a meeting cannot lower a linked approval's dual control or waive its evidence; the owner decides one item in the web meeting room and another asynchronously from the agent front end over MCP, both recorded `via='meeting'`; minutes publish behind the chair's gate and every action becomes a card; a forum with no decision over a cycle is flagged.",
        "Ownership": "T19 is the owning V2 delivery project; the chair adopts the agenda and publishes the minutes behind the chair's gate, each qualifying seat writes one `approval_decision` row (`via='meeting'`), and the LLM drafts agendas, pre-reads and minutes but never selects, decides, infers a position or marks attendance."
      },
      "created_at": "2026-12-04T05:45:41.424213+00:00",
      "enacting_actions": [],
      "id": "01a23f96-41b6-712d-a367-7f5503e57718",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19",
      "updated_at": "2026-12-04T05:45:45.810246+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/SPEC_V2.md` §12 T19 gate: a three-department board meeting decides its agenda items by recorded majority with a recorded dissent; an item missing a required department is deferred `inquorate` and cannot be decided; a meeting cannot lower a linked approval's dual control or waive its evidence; the owner decides one item in the web meeting room and another asynchronously from the agent front end over MCP, both recorded `via='meeting'`; minutes publish behind the chair's gate and every action becomes a card; a forum with no decision over a cycle is flagged.

These measures are attached to the same contract `01a23f96-41b6-712d-a367-7f5503e57718` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-f70a-7f7f-9789-92df8ac0bf9a`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:45.810246+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T19 makes the meeting the decision forum: `meeting_type` policy, `meeting`, agenda items resolving approvals, attendance and typed positions, quorum and the three decision rules, the closed outcome set, commitments as dependencies or cards, minutes as a governed asset, and human seats with live or asynchronous participation. A meeting is a card over the existing four units, never a fifth record that decides by itself.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T19 gate: a three-department board meeting decides its agenda items by recorded majority with a recorded dissent; an item missing a required department is deferred `inquorate` and cannot be decided; a meeting cannot lower a linked approval's dual control or waive its evidence; the owner decides one item in the web meeting room and another asynchronously from the agent front end over MCP, both recorded `via='meeting'`; minutes publish behind the chair's gate and every action becomes a card; a forum with no decision over a cycle is flagged.",
        "Ownership": "T19 is the owning V2 delivery project; the chair adopts the agenda and publishes the minutes behind the chair's gate, each qualifying seat writes one `approval_decision` row (`via='meeting'`), and the LLM drafts agendas, pre-reads and minutes but never selects, decides, infers a position or marks attendance."
      },
      "created_at": "2026-12-04T05:45:41.424213+00:00",
      "enacting_actions": [],
      "id": "01a23f96-41b6-712d-a367-7f5503e57718",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T19",
      "updated_at": "2026-12-04T05:45:45.810246+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
