---
document_id: "01a275ab-aa58-73f9-9981-a47b7855419e"
version: 1
title: "Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "artefact:S05:project-registers:842e8df363f9247d"
category: "project-registers"
published_at: "2026-12-14T17:52:13.640781+00:00"
---

# Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Risks

The Risks register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S05-R1 is recorded as "The six gate properties have no recorded run, so the built claim is unproven" with status `open` (severity high, probability high, impact 4, version 1). The recorded description states: The Phase-G review, the delivery contract and the evidence Gap all record that at the 2026-11-24 snapshot no review records a run of the six plan section 7 properties: replay fidelity, one winner, 1k load, webhook shape, SSE and no second store. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S05.toml has 17 checks whose closed-on-red state is the reason this rework exists. Until the properties run at a rework head, the re-close rests on the record set and the accepted P0 exception that carries the out-of-sequence close. The recorded response is: Run acceptance/programme/S05.toml and the four gate test binaries plus tests/load/board.js on a live stack, keep one receipt per property, and re-read the closure review on that evidence rather than inferring a pass from the built status. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R1 Property (a) replay fidelity; R2 Property (b) one winner; R3 Property (c) 1k load; R4 Property (d) webhook shape; R5 Property (e) SSE; R6 Property (f) no second store. The row identifier is 01a223e8-5851-7198-a7ad-b7fe2a66761b, created at 2026-11-28T20:45:59.245949+00:00 and updated at 2026-11-28T20:45:59.245949+00:00.

S05-R2 is recorded as "The plan frontmatter says planned while the project meta says built" with status `open` (severity medium, probability medium, impact 3, version 1). The recorded description states: The project brief's Plan section and the evidence Gap both record that the slice plan frontmatter still reads status: planned and the project meta echoes meta.plan_status: planned although meta.measured_status is built. The Phase-G review judges the record set and does not reconcile the two, so a reader can take an unaccepted plan for an accepted one; the re-close rests on the acceptance record, not on the plan. The recorded response is: Reconcile the plan frontmatter with meta.measured_status at the tranche-4 review and record the decision in the plan of record. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: acceptance/programme/S05.toml. The row identifier is 01a223e8-5e27-7d84-b26c-82615f7b9047, created at 2026-11-28T20:46:00.741749+00:00 and updated at 2026-11-28T20:46:00.741749+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The Phase-G review, the delivery contract and the evidence Gap all record that at the 2026-11-24 snapshot no review records a run of the six plan section 7 properties: replay fidelity, one winner, 1k load, webhook shape, SSE and no second store. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S05.toml has 17 checks whose closed-on-red state is the reason this rework exists. Until the properties run at a rework head, the re-close rests on the record set and the accepted P0 exception that carries the out-of-sequence close.",
      "code": "S05-R1",
      "created_at": "2026-11-28T20:45:59.245949+00:00",
      "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R1 Property (a) replay fidelity",
          "R2 Property (b) one winner",
          "R3 Property (c) 1k load",
          "R4 Property (d) webhook shape",
          "R5 Property (e) SSE",
          "R6 Property (f) no second store"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": "Run acceptance/programme/S05.toml and the four gate test binaries plus tests/load/board.js on a live stack, keep one receipt per property, and re-read the closure review on that evidence rather than inferring a pass from the built status.",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The six gate properties have no recorded run, so the built claim is unproven",
      "updated_at": "2026-11-28T20:45:59.245949+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project brief's Plan section and the evidence Gap both record that the slice plan frontmatter still reads status: planned and the project meta echoes meta.plan_status: planned although meta.measured_status is built. The Phase-G review judges the record set and does not reconcile the two, so a reader can take an unaccepted plan for an accepted one; the re-close rests on the acceptance record, not on the plan.",
      "code": "S05-R2",
      "created_at": "2026-11-28T20:46:00.741749+00:00",
      "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "acceptance/programme/S05.toml"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": "Reconcile the plan frontmatter with meta.measured_status at the tranche-4 review and record the decision in the plan of record.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The plan frontmatter says planned while the project meta says built",
      "updated_at": "2026-11-28T20:46:00.741749+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

U3-EXC-S05 is recorded as "Out-of-sequence closure accepted as a retrospective exception (S05)" with status `accepted` (severity P0, version 1). The recorded description states: Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates. The row identifier is 01a1fbad-0be3-7557-9402-cfb405a3147c, created at 2026-11-21T01:16:24.209747+00:00 and updated at 2026-11-21T01:16:24.209747+00:00.

S05-I1 is recorded as "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception" with status `open` (severity high, version 1). The recorded description states: The project closed at 2026-11-21T01:05:43Z (version 7) and tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review; the accepted P0 issue records the close in an unauthorised tranche before the tranche review as a retrospective exception under the standing delegation. The charter, the Statement of Architecture Work and the evidence Gap carry the same order, so this rework's governance acts follow the close rather than precede it. The recorded response is: Have the tranche-4 review ratify the retrospective exception and this re-close in one decision, or return S05 to the board. The row identifier is 01a223e8-6418-7f9e-90e7-daf27133b4d8, created at 2026-11-28T20:46:02.261581+00:00 and updated at 2026-11-28T20:46:02.261581+00:00.

S05-I2 is recorded as "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified" with status `open` (severity medium, version 1). The recorded description states: The Technology Standards Catalog's source-discipline row and the evidence Gap record that the Planka fork is not present and that the per-event data envelope and the List.type transitions stay UNVERIFIED until measured. The plan's trap 1 forbids guessing them, so the board slice's reuse of Planka field shapes rests on the openapi and schema inventory, not on a runnable source. The recorded response is: Measure the per-event envelope and the List.type transitions when the fork is restored, and keep the S14 cutover adapter deferred until then. The row identifier is 01a223e8-6a22-70d2-b80e-575b0733c940, created at 2026-11-28T20:46:03.808118+00:00 and updated at 2026-11-28T20:46:03.808118+00:00.

All 3 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S05",
      "created_at": "2026-11-21T01:16:24.209747+00:00",
      "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S05)",
      "updated_at": "2026-11-21T01:16:24.209747+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project closed at 2026-11-21T01:05:43Z (version 7) and tranche 4 was authorised at 2026-11-24T17:04:34Z by the tranche-3 review; the accepted P0 issue records the close in an unauthorised tranche before the tranche review as a retrospective exception under the standing delegation. The charter, the Statement of Architecture Work and the evidence Gap carry the same order, so this rework's governance acts follow the close rather than precede it.",
      "code": "S05-I1",
      "created_at": "2026-11-28T20:46:02.261581+00:00",
      "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": "Have the tranche-4 review ratify the retrospective exception and this re-close in one decision, or return S05 to the board.",
      "review_at": null,
      "severity": "high",
      "status": "open",
      "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception",
      "updated_at": "2026-11-28T20:46:02.261581+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The Technology Standards Catalog's source-discipline row and the evidence Gap record that the Planka fork is not present and that the per-event data envelope and the List.type transitions stay UNVERIFIED until measured. The plan's trap 1 forbids guessing them, so the board slice's reuse of Planka field shapes rests on the openapi and schema inventory, not on a runnable source.",
      "code": "S05-I2",
      "created_at": "2026-11-28T20:46:03.808118+00:00",
      "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
      "impact": null,
      "kind": "issue",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": "Measure the per-event envelope and the List.type transitions when the fork is restored, and keep the S14 cutover adapter deferred until then.",
      "review_at": null,
      "severity": "medium",
      "status": "open",
      "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified",
      "updated_at": "2026-11-28T20:46:03.808118+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S05-A1 is recorded as "The 2026-11-24 rework snapshot is the authoritative record for S05" with status `held` (version 1). The recorded description states: The delivery contract judges acceptance against the record at the 2026-11-24 rework snapshot, project closed 2026-11-21T01:05:43Z at version 7, and the checker refuses any id that appears nowhere in that snapshot. Every judgement in this pack is read from the snapshot, so if the snapshot is incomplete or stale for S05 the pack's facts and this re-close move with it. The row identifier is 01a223e8-6f93-73df-8d6f-45c1730a41f1, created at 2026-11-28T20:46:05.200106+00:00 and updated at 2026-11-28T20:46:05.200106+00:00.

S05-A2 is recorded as "The live Planka database is test data and never gate evidence" with status `held` (version 1). The recorded description states: The project brief's reuse sources and the evidence Gap record that the live Planka database holds five cards, three webhooks and zero tasks, and plan traps 1 and 8 make it a test-data warning rather than evidence. The gate therefore rests on the two committed fixtures, v1-recording.json and v1-1000.json, so the live database can neither prove nor refute the six properties. The row identifier is 01a223e8-75ab-740b-9311-518ec8c10f06, created at 2026-11-28T20:46:06.754042+00:00 and updated at 2026-11-28T20:46:06.754042+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the record at the 2026-11-24 rework snapshot, project closed 2026-11-21T01:05:43Z at version 7, and the checker refuses any id that appears nowhere in that snapshot. Every judgement in this pack is read from the snapshot, so if the snapshot is incomplete or stale for S05 the pack's facts and this re-close move with it.",
      "code": "S05-A1",
      "created_at": "2026-11-28T20:46:05.200106+00:00",
      "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-24 rework snapshot is the authoritative record for S05",
      "updated_at": "2026-11-28T20:46:05.200106+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project brief's reuse sources and the evidence Gap record that the live Planka database holds five cards, three webhooks and zero tasks, and plan traps 1 and 8 make it a test-data warning rather than evidence. The gate therefore rests on the two committed fixtures, v1-recording.json and v1-1000.json, so the live database can neither prove nor refute the six properties.",
      "code": "S05-A2",
      "created_at": "2026-11-28T20:46:06.754042+00:00",
      "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
      "impact": null,
      "kind": "assumption",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The live Planka database is test data and never gate evidence",
      "updated_at": "2026-11-28T20:46:06.754042+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S05-D1 is recorded as "S05 is blocked by S03, S04 and S02" with status `satisfied` (version 1). The recorded description states: The project brief makes S05 blocked-by S03 (project, board, list, card, card_type, catalogue_entry, may_move and card.version), S04 (the ActionSpec derive, the registry and POST /api/actions/{name}/invocations) and S02 (event, job, audit_event and the /api/events SSE with Last-Event-ID replay). S05 adds no card state column and no second write path, so its build and its gate stand on those three slices. The row identifier is 01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c, created at 2026-11-28T20:46:08.288775+00:00 and updated at 2026-11-28T20:46:08.288775+00:00.

S05-D2 is recorded as "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch" with status `open` (version 1). The recorded description states: The project brief makes S05 block S12's declared board and card-cockpit surface and S06's control-plane writes over the board (claims, assignee and stopwatch), and the charter puts those writes out of scope. The dependency stays open until S12 and S06 deliver against the declared surface; S05's re-close neither supplies nor verifies them. The row identifier is 01a223e8-81dd-7cd3-8bb8-502c89bbc0e4, created at 2026-11-28T20:46:09.883016+00:00 and updated at 2026-11-28T20:46:09.883016+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project brief makes S05 blocked-by S03 (project, board, list, card, card_type, catalogue_entry, may_move and card.version), S04 (the ActionSpec derive, the registry and POST /api/actions/{name}/invocations) and S02 (event, job, audit_event and the /api/events SSE with Last-Event-ID replay). S05 adds no card state column and no second write path, so its build and its gate stand on those three slices.",
      "code": "S05-D1",
      "created_at": "2026-11-28T20:46:08.288775+00:00",
      "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "satisfied",
      "title": "S05 is blocked by S03, S04 and S02",
      "updated_at": "2026-11-28T20:46:08.288775+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The project brief makes S05 block S12's declared board and card-cockpit surface and S06's control-plane writes over the board (claims, assignee and stopwatch), and the charter puts those writes out of scope. The dependency stays open until S12 and S06 deliver against the declared surface; S05's re-close neither supplies nor verifies them.",
      "code": "S05-D2",
      "created_at": "2026-11-28T20:46:09.883016+00:00",
      "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
      "impact": null,
      "kind": "dependency",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch",
      "updated_at": "2026-11-28T20:46:09.883016+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 3 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S05-B1 is recorded as "The 280 board↔project lookup flows become one foreign-key read through the project_type matrix" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 record the benefit: cards.move loads the card, both lists and project.project_type_code, then reads the matrix from catalogue_entry once and caches it per (tenant, project_type_code), instead of duplicating 280 board↔project lookup flows across board surfaces. The benefit is declared in the record and carried by the R1-R6 gate; it is not yet evidenced by a recorded run. The row identifier is 01a223e8-8780-7f0e-9d95-2ba1b7dd818d, created at 2026-11-28T20:46:11.325638+00:00 and updated at 2026-11-28T20:46:11.325638+00:00.

S05-B2 is recorded as "One comment store and one membership model replace the Planka and fr duplication" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D2/G2 record one comment table and one board_membership row (owner, admin, member or viewer with can_comment and watching, and project_manager and board_subscription folded in) as the replacement for the duplicated Planka and fr stores, with gate property f (R6) as its check. As with B1 the benefit is declared in the record and unevidenced until the property runs. The row identifier is 01a223e8-8d1b-7dee-9f5a-14aec268319e, created at 2026-11-28T20:46:12.761348+00:00 and updated at 2026-11-28T20:46:12.761348+00:00.

S05-B3 is recorded as "The re-close is decidable from the acceptance instrument's P0 checks" with status `realized` (version 1). The recorded description states: The closure states that S05 re-closes on the P0 checks of acceptance/programme/S05.toml, 17 checks with only lessons and artefact-standard at P1, so the close decision is repeatable by an independent reader rather than resting on prose. The Phase-G review and the closure review both judge the record set against that manifest. The row identifier is 01a223e8-9355-7ac7-a953-738f572afc46, created at 2026-11-28T20:46:14.354449+00:00 and updated at 2026-11-28T20:46:14.354449+00:00.

All 3 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 3,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 record the benefit: cards.move loads the card, both lists and project.project_type_code, then reads the matrix from catalogue_entry once and caches it per (tenant, project_type_code), instead of duplicating 280 board\u2194project lookup flows across board surfaces. The benefit is declared in the record and carried by the R1-R6 gate; it is not yet evidenced by a recorded run.",
      "code": "S05-B1",
      "created_at": "2026-11-28T20:46:11.325638+00:00",
      "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix",
      "updated_at": "2026-11-28T20:46:11.325638+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D2/G2 record one comment table and one board_membership row (owner, admin, member or viewer with can_comment and watching, and project_manager and board_subscription folded in) as the replacement for the duplicated Planka and fr stores, with gate property f (R6) as its check. As with B1 the benefit is declared in the record and unevidenced until the property runs.",
      "code": "S05-B2",
      "created_at": "2026-11-28T20:46:12.761348+00:00",
      "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One comment store and one membership model replace the Planka and fr duplication",
      "updated_at": "2026-11-28T20:46:12.761348+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The closure states that S05 re-closes on the P0 checks of acceptance/programme/S05.toml, 17 checks with only lessons and artefact-standard at P1, so the close decision is repeatable by an independent reader rather than resting on prose. The Phase-G review and the closure review both judge the record set against that manifest.",
      "code": "S05-B3",
      "created_at": "2026-11-28T20:46:14.354449+00:00",
      "id": "01a223e8-9355-7ac7-a953-738f572afc46",
      "impact": null,
      "kind": "benefit",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {},
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "realized",
      "title": "The re-close is decidable from the acceptance instrument's P0 checks",
      "updated_at": "2026-11-28T20:46:14.354449+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-S05-138ae1 is recorded as "The retrospective rework of S05" with status `approved` (version 2). The recorded description states: The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a223e8-99e6-7865-bb53-d76573b3dc95. The row identifier is 01a223e9-3112-7130-a7c0-350ca5138ae1, created at 2026-11-28T20:46:54.729981+00:00 and updated at 2026-11-28T20:46:58.850023+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S05-138ae1",
      "created_at": "2026-11-28T20:46:54.729981+00:00",
      "id": "01a223e9-3112-7130-a7c0-350ca5138ae1",
      "impact": null,
      "kind": "change",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": []
      },
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "the retrospective rework's record acts"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S05",
      "updated_at": "2026-11-28T20:46:58.850023+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S05-R1 (Risks): requirements: R1 Property (a) replay fidelity; R2 Property (b) one winner; R3 Property (c) 1k load; R4 Property (d) webhook shape; R5 Property (e) SSE; R6 Property (f) no second store.
- S05-R2 (Risks): requirements: acceptance/programme/S05.toml.
