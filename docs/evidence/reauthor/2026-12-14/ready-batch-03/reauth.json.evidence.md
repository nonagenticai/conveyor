# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
mux_client_request_session: session request failed: Session open refused by peer
Connection closed by 100.81.177.99 port 22
FAILED: documents.compose: transport exited 255
```

```
mux_client_request_session: session request failed: Session open refused by peer
kex_exchange_identification: read: Connection reset by peer
Connection reset by 100.81.177.99 port 22
FAILED: documents.compose: transport exited 255
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder Map \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.\n\n## Links\n\nDerives from SPEC_V2 \u00a712's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.\n\n## Document\n\nThe map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.467375Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a523-771b-9b73-1c1e484d3cba",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-345c-7065-97a7-734163512339",
      "document_id": "01a2240e-345c-7065-97a7-734163512339",
      "sha256": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b"
    },
    "sha256": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
    "size_bytes": 1705
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1705,
  "status": "active",
  "title": "Stakeholder Map \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.467375Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-94d6-7e50-9d94-9e94feda14aa; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements. R1\u2013R6 restate SPEC_V2 \u00a712 in testable form and bind each clause to its named test in `crates/actions/tests/coach.rs`. R7 keeps the remedy honest: the effect runs before the row and a failure rolls both back. R8 makes the confidence floor explicit (0.7, ask below it). R9 requires the gate to be an instrument, not a prose claim, and binds its evidence to the checked-out HEAD. R10 protects the audit trail by grant rather than convention.\n\n## Links\n\nDerives from SPEC_V2 \u00a712 and \u00a76.2, the module documentation in `crates/actions/src/coach.rs`, the kata open gate in `crates/actions/src/kata.rs`, and the gate instrument `scripts/check-t4-coach-gate.py`. Realizes the Phase A requirements view for the coach capability.\n\n## Document\n\nThe catalogue states what must hold. It does not state that it held at the snapshot: the executable mapping exists and names twelve tests, but no sha-bound run is present in the inputs, and the project acceptance record is red on governance checks.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:01.279361Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-73fb-7425-98ae-0f900e1fef20",
      "document_id": "01a2240e-73fb-7425-98ae-0f900e1fef20",
      "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470"
    },
    "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
    "size_bytes": 1415
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1415,
  "status": "active",
  "title": "Requirements Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:01.279361Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-94d6-7e50-9d94-9e94feda14aa; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements. R1\u2013R6 restate SPEC_V2 \u00a712 in testable form and bind each clause to its named test in `crates/actions/tests/coach.rs`. R7 keeps the remedy honest: the effect runs before the row and a failure rolls both back. R8 makes the confidence floor explicit (0.7, ask below it). R9 requires the gate to be an instrument, not a prose claim, and binds its evidence to the checked-out HEAD. R10 protects the audit trail by grant rather than convention.\n\n## Links\n\nDerives from SPEC_V2 \u00a712 and \u00a76.2, the module documentation in `crates/actions/src/coach.rs`, the kata open gate in `crates/actions/src/kata.rs`, and the gate instrument `scripts/check-t4-coach-gate.py`. Realizes the Phase A requirements view for the coach capability.\n\n## Document\n\nThe catalogue states what must hold. It does not state that it held at the snapshot: the executable mapping exists and names twelve tests, but no sha-bound run is present in the inputs, and the project acceptance record is red on governance checks.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:01.279361Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-73fb-7425-98ae-0f900e1fef20",
      "document_id": "01a2240e-73fb-7425-98ae-0f900e1fef20",
      "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470"
    },
    "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
    "size_bytes": 1415
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1415,
  "status": "active",
  "title": "Requirements Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:01.279361Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Assignment\n\nAuthor the retrospective Phase-A contract for T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: reconstruct and publish the seven mandatory Phase A\u2013D artefacts, this Statement of Architecture Work, the delivery contract and the single WBS deliverable; record the Phase-G review; publish the `project-brief` and `evidence` outputs; and record the retrospective re-close dated 2026-11-24. The work does not re-run acceptance; the close rests on the snapshot record and on the CLOSED linked issues #605 and #606.\n\n## Scope\n\nThe decision-forums slice of SPEC_V2 \u00a712 and \u00a76.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the artefacts and contracts; the Architecture Board (conveyor-architecture-board) reviews the architecture set and the SoAW; conveyor-approver decides the Phase-G contract reviews and the compliance verdict; the chair of each meeting owns the agenda, the minutes publish gate and each item's close; job bindings and human `app_user` seats record their own positions, conditions and commitments; the owner holds an ordinary seat and may participate live or asynchronously. No role may select agenda items by judgement, infer a position, mark attendance or waive evidence.\n\n## Acceptance criteria\n\nThe gate in `acceptance/programme/T19.toml`: a meeting is a card plus a typed record; an agenda item that decides names exactly one approval; each qualifying seat records one position and `close_item` writes one `approval_decision` per seat with `via='meeting'`; the item outcome derives by arithmetic over those rows under the stricter of the meeting type's rule and the approval's policy, including quorum, required departments, dual control, evidence and the P4 conflict exclusion; an observer never counts; a quorum miss defers with reason `inquorate`; an item with no outcome cannot close; and no transcript or chat is a decision. The eight meetings suites and the web room spec pass at the delivered head. The snapshot records no rework-time execution of this instrument, and this pack records that limit rather than claiming a fresh pass.\n\n## Contract\n\nThe delivery contract for T19 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 202\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111929Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "document_id": "01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97"
    },
    "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
    "size_bytes": 3867
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3867,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.111929Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Assignment\n\nAuthor the retrospective Phase-A contract for T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: reconstruct and publish the seven mandatory Phase A\u2013D artefacts, this Statement of Architecture Work, the delivery contract and the single WBS deliverable; record the Phase-G review; publish the `project-brief` and `evidence` outputs; and record the retrospective re-close dated 2026-11-24. The work does not re-run acceptance; the close rests on the snapshot record and on the CLOSED linked issues #605 and #606.\n\n## Scope\n\nThe decision-forums slice of SPEC_V2 \u00a712 and \u00a76.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the artefacts and contracts; the Architecture Board (conveyor-architecture-board) reviews the architecture set and the SoAW; conveyor-approver decides the Phase-G contract reviews and the compliance verdict; the chair of each meeting owns the agenda, the minutes publish gate and each item's close; job bindings and human `app_user` seats record their own positions, conditions and commitments; the owner holds an ordinary seat and may participate live or asynchronously. No role may select agenda items by judgement, infer a position, mark attendance or waive evidence.\n\n## Acceptance criteria\n\nThe gate in `acceptance/programme/T19.toml`: a meeting is a card plus a typed record; an agenda item that decides names exactly one approval; each qualifying seat records one position and `close_item` writes one `approval_decision` per seat with `via='meeting'`; the item outcome derives by arithmetic over those rows under the stricter of the meeting type's rule and the approval's policy, including quorum, required departments, dual control, evidence and the P4 conflict exclusion; an observer never counts; a quorum miss defers with reason `inquorate`; an item with no outcome cannot close; and no transcript or chat is a decision. The eight meetings suites and the web room spec pass at the delivered head. The snapshot records no rework-time execution of this instrument, and this pack records that limit rather than claiming a fresh pass.\n\n## Contract\n\nThe delivery contract for T19 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 202\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111929Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "document_id": "01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97"
    },
    "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
    "size_bytes": 3867
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3867,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.111929Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business Capability Map \u2014 T4 Kanban coach (Phase B)\n\n## Metadata\n\nType diagram; phase B; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-f584-75ea-90cd-b929dd945aa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight capabilities. The record claims the slice is built and issue #75 is closed, so each capability is recorded as declared built with the code or test that carries it. Nothing is recorded as accepted: the 2026-11-24 project acceptance run is red, and its failures are governance checks rather than a demonstration that the coach clauses pass. The systemic-learning capability stops at kata open by design; observe, analyse, measure and adopt are T5's.\n\n## Links\n\nDerives from the Phase A solution concept and requirements, SPEC_V2 \u00a712 and \u00a79.3\u2013\u00a79.4 for the kata hand-off, and the project row's measured status. Realizes the Phase B capability view for the coach capability.\n\n## Document\n\nThis map is an honest maturity statement, not a promotional one. Where the record says built and no acceptance run supports it, the map says declared built and names the missing evidence instead of upgrading the claim. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111774Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-af7d-7749-9b00-08fbdda20b79",
      "document_id": "01a2240e-af7d-7749-9b00-08fbdda20b79",
      "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add"
    },
    "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
    "size_bytes": 1328
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1328,
  "status": "active",
  "title": "Business Capability Map \u2014 T4 Kanban coach (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.111774Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business Capability Map \u2014 T4 Kanban coach (Phase B)\n\n## Metadata\n\nType diagram; phase B; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-f584-75ea-90cd-b929dd945aa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight capabilities. The record claims the slice is built and issue #75 is closed, so each capability is recorded as declared built with the code or test that carries it. Nothing is recorded as accepted: the 2026-11-24 project acceptance run is red, and its failures are governance checks rather than a demonstration that the coach clauses pass. The systemic-learning capability stops at kata open by design; observe, analyse, measure and adopt are T5's.\n\n## Links\n\nDerives from the Phase A solution concept and requirements, SPEC_V2 \u00a712 and \u00a79.3\u2013\u00a79.4 for the kata hand-off, and the project row's measured status. Realizes the Phase B capability view for the coach capability.\n\n## Document\n\nThis map is an honest maturity statement, not a promotional one. Where the record says built and no acceptance run supports it, the map says declared built and names the missing evidence instead of upgrading the claim. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111774Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-af7d-7749-9b00-08fbdda20b79",
      "document_id": "01a2240e-af7d-7749-9b00-08fbdda20b79",
      "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add"
    },
    "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
    "size_bytes": 1328
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1328,
  "status": "active",
  "title": "Business Capability Map \u2014 T4 Kanban coach (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.111774Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)\n\n## Metadata\n\nType catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-27ab-7464-918c-e0e07c1a43dc; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine entities and components. The pair coach_interruption/coach_remedy is deliberately asymmetric: the interruption must change as triage and state advance, while the remedy is append-only and the runtime's grants forbid editing it. The partial unique index is the structural guarantee behind 'one card per signature'. The policy row is data, not code: operators can widen the window, move the confidence floor or declare additional systemic classes without a deploy. The kata and its measurement are referenced here because the coach opens them; their full lifecycle is T5's.\n\n## Links\n\nDerives from the coach store contract in `crates/store/src/coach.rs`, the policy read in `crates/actions/src/coach.rs`, the kata open path in `crates/actions/src/kata.rs`, and the grants in `scripts/grants-runtime.sql`. Realizes the Phase C data view for the coach capability.\n\n## Document\n\nThe catalog describes the entities as the code and migrations define them. It does not assert that every migration ran in production at the snapshot, nor that the measurement path has been exercised; those claims belong to a green gate run that the inputs do not contain. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.190233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ce19-7000-bd38-82f546f388c3",
      "document_id": "01a2240e-ce19-7000-bd38-82f546f388c3",
      "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e"
    },
    "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
    "size_bytes": 1576
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1576,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.190233Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)\n\n## Metadata\n\nType catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-27ab-7464-918c-e0e07c1a43dc; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine entities and components. The pair coach_interruption/coach_remedy is deliberately asymmetric: the interruption must change as triage and state advance, while the remedy is append-only and the runtime's grants forbid editing it. The partial unique index is the structural guarantee behind 'one card per signature'. The policy row is data, not code: operators can widen the window, move the confidence floor or declare additional systemic classes without a deploy. The kata and its measurement are referenced here because the coach opens them; their full lifecycle is T5's.\n\n## Links\n\nDerives from the coach store contract in `crates/store/src/coach.rs`, the policy read in `crates/actions/src/coach.rs`, the kata open path in `crates/actions/src/kata.rs`, and the grants in `scripts/grants-runtime.sql`. Realizes the Phase C data view for the coach capability.\n\n## Document\n\nThe catalog describes the entities as the code and migrations define them. It does not assert that every migration ran in production at the snapshot, nor that the measurement path has been exercised; those claims belong to a green gate run that the inputs do not contain. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.190233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ce19-7000-bd38-82f546f388c3",
      "document_id": "01a2240e-ce19-7000-bd38-82f546f388c3",
      "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e"
    },
    "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
    "size_bytes": 1576
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1576,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.190233Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Current state\n\nThe slice's capability map is the state of record; the live row is `closed` at version 2. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it; D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record; G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat; G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact; O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item; O2 An item whose required department is absent defers with reason inquorate and cannot be decided; O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version; O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven \u2014 The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.\n- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids \u2014 The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.\n\n## Dependency map\n\nT1, T2, T3, P0 \u2192 T19. T19 supplies: Sponsoring group; Architecture Board; Meeting chair; Job bindings by department; Human app_user seats including the owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T2', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.274138Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45e-75a0-accd-548066463393",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22408-a428-73b7-adbd-48f2677e2e87",
      "document_id": "01a22408-a428-73b7-adbd-48f2677e2e87",
      "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2"
    },
    "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
    "size_bytes": 3287
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3287,
  "status": "active",
  "title": "Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.274138Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Current state\n\nThe slice's capability map is the state of record; the live row is `closed` at version 2. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it; D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record; G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat; G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact; O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item; O2 An item whose required department is absent defers with reason inquorate and cannot be decided; O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version; O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven \u2014 The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.\n- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids \u2014 The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.\n\n## Dependency map\n\nT1, T2, T3, P0 \u2192 T19. T19 supplies: Sponsoring group; Architecture Board; Meeting chair; Job bindings by department; Human app_user seats including the owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T2', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.274138Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45e-75a0-accd-548066463393",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22408-a428-73b7-adbd-48f2677e2e87",
      "document_id": "01a22408-a428-73b7-adbd-48f2677e2e87",
      "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2"
    },
    "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
    "size_bytes": 3287
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3287,
  "status": "active",
  "title": "Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.274138Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T19 record, when `T19-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T19 record, when `T19-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T19 record, when `T19-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T19 record, when `T19-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T19 record, when `T19-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T19 record, when `T19-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T19 record, when `T19-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T19 record, when `T19-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T19 record, when `T19-pi-plan` runs, then the tranche-4 PI plan is published.\nAC10 Given the T19 record, when `T19-pi-objectives` runs, then the tranche-4 PI objectives are published.\nAC11 Given the T19 record, when `T19-wsjf` runs, then every WBS node carries the four WSJF inputs.\nAC12 Given the T19 record, when `T19-demo-credits` runs, then every accepted deliverable has a demo credit.\nAC13 Given the T19 record, when `T19-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T19 record, when `T19-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T19 record, when `T19-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T19 record, when `T19-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T19 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T19 Decision forums (meetings) carries **15 open packages** of the v4 standard: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T19.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 2 with viability `None`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-72cc-73dc-9655-b6d3b6ea7c60.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.273737Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45f-77c8-8d91-73a31841f349",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "document_id": "01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a"
    },
    "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
    "size_bytes": 4096
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4096,
  "status": "active",
  "title": "Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.273737Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T19 record, when `T19-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T19 record, when `T19-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T19 record, when `T19-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T19 record, when `T19-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T19 record, when `T19-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T19 record, when `T19-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T19 record, when `T19-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T19 record, when `T19-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T19 record, when `T19-pi-plan` runs, then the tranche-4 PI plan is published.\nAC10 Given the T19 record, when `T19-pi-objectives` runs, then the tranche-4 PI objectives are published.\nAC11 Given the T19 record, when `T19-wsjf` runs, then every WBS node carries the four WSJF inputs.\nAC12 Given the T19 record, when `T19-demo-credits` runs, then every accepted deliverable has a demo credit.\nAC13 Given the T19 record, when `T19-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T19 record, when `T19-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T19 record, when `T19-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T19 record, when `T19-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T19 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T19 Decision forums (meetings) carries **15 open packages** of the v4 standard: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T19.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 2 with viability `None`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-72cc-73dc-9655-b6d3b6ea7c60.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.273737Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45f-77c8-8d91-73a31841f349",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "document_id": "01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a"
    },
    "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
    "size_bytes": 4096
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4096,
  "status": "active",
  "title": "Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.273737Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T19.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T19` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T19.json` at the rehearsal snapshot; `acceptance/programme/T19.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 15 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T19 Decision forums (meetings)'s own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-91d3-7793-9438-ff1b6de4aaf5.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.338436Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "document_id": "01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e"
    },
    "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
    "size_bytes": 1874
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1874,
  "status": "active",
  "title": "Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.338436Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T19.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T19` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T19.json` at the rehearsal snapshot; `acceptance/programme/T19.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 15 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T19 Decision forums (meetings)'s own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-91d3-7793-9438-ff1b6de4aaf5.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.338436Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "document_id": "01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e"
    },
    "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
    "size_bytes": 1874
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1874,
  "status": "active",
  "title": "Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.338436Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-6415-7dbb-bb08-ef2baa58aaa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nSeven drivers and their goals. D1\u2013D3 are the SPEC_V2 \u00a712 clauses themselves: one card, one remedy; repeat escalation; no recursion. D4 states the depth cap explicitly. D5 hands systemic learning to the kata family. D6 protects the audit trail: the append-only remedy table is enforced by grants, not by convention. D7 is the rework's own driver: the project row is active and viable as rework, its single review is non_conformant, and the packet is authored to make that state legible instead of papering over it.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, the \u00a76.2 closed-set discipline, the coach module in `crates/actions/src/coach.rs` and the kata open gate in `crates/actions/src/kata.rs`. Realizes the Phase A driver view for the coach capability; reuses the board, process and approval primitives from P0 and the provenance from T3.\n\n## Document\n\nThis catalogue records intent, not acceptance. `docs/evidence/rework/T4.json` shows the gate red at 2026-11-24T21:07:28Z: T4-charter, T4-review, T4-artefact-standard and T4-rework fail, and the overall gate follows them. Nothing here asserts a successful run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.328358Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a492-7654-bac5-abf253d97bba",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "document_id": "01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f"
    },
    "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
    "size_bytes": 1532
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1532,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.328358Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-6415-7dbb-bb08-ef2baa58aaa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nSeven drivers and their goals. D1\u2013D3 are the SPEC_V2 \u00a712 clauses themselves: one card, one remedy; repeat escalation; no recursion. D4 states the depth cap explicitly. D5 hands systemic learning to the kata family. D6 protects the audit trail: the append-only remedy table is enforced by grants, not by convention. D7 is the rework's own driver: the project row is active and viable as rework, its single review is non_conformant, and the packet is authored to make that state legible instead of papering over it.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, the \u00a76.2 closed-set discipline, the coach module in `crates/actions/src/coach.rs` and the kata open gate in `crates/actions/src/kata.rs`. Realizes the Phase A driver view for the coach capability; reuses the board, process and approval primitives from P0 and the provenance from T3.\n\n## Document\n\nThis catalogue records intent, not acceptance. `docs/evidence/rework/T4.json` shows the gate red at 2026-11-24T21:07:28Z: T4-charter, T4-review, T4-artefact-standard and T4-rework fail, and the overall gate follows them. Nothing here asserts a successful run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.328358Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a492-7654-bac5-abf253d97bba",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "document_id": "01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f"
    },
    "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
    "size_bytes": 1532
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1532,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:02.328358Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Compliance Review \u2014 Decision forums (meetings)\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22409-e0e5-7b42-971e-935c21c34d47: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.331745Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a495-7273-9f77-f824057ce76e",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a2240b-ef6a-7128-9247-2f320701092b",
      "document_id": "01a2240b-ef6a-7128-9247-2f320701092b",
      "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4"
    },
    "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
    "size_bytes": 35184,
    "unit": "artefact:T19:compliance-review:ce840660d18c97a4"
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 35184,
  "status": "active",
  "title": "Compliance Review \u2014 Decision forums (meetings)",
  "unit": "artefact:T19:compliance-review:ce840660d18c97a4",
  "updated_at": "2026-12-14T17:07:02.331745Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance Review \u2014 Decision forums (meetings)\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22409-e0e5-7b42-971e-935c21c34d47: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.331745Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a495-7273-9f77-f824057ce76e",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a2240b-ef6a-7128-9247-2f320701092b",
      "document_id": "01a2240b-ef6a-7128-9247-2f320701092b",
      "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4"
    },
    "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
    "size_bytes": 35184,
    "unit": "artefact:T19:compliance-review:ce840660d18c97a4"
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 35184,
  "status": "active",
  "title": "Compliance Review \u2014 Decision forums (meetings)",
  "unit": "artefact:T19:compliance-review:ce840660d18c97a4",
  "updated_at": "2026-12-14T17:07:02.331745Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-94d6-7e50-9d94-9e94feda14aa; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements. R1\u2013R6 restate SPEC_V2 \u00a712 in testable form and bind each clause to its named test in `crates/actions/tests/coach.rs`. R7 keeps the remedy honest: the effect runs before the row and a failure rolls both back. R8 makes the confidence floor explicit (0.7, ask below it). R9 requires the gate to be an instrument, not a prose claim, and binds its evidence to the checked-out HEAD. R10 protects the audit trail by grant rather than convention.\n\n## Links\n\nDerives from SPEC_V2 \u00a712 and \u00a76.2, the module documentation in `crates/actions/src/coach.rs`, the kata open gate in `crates/actions/src/kata.rs`, and the gate instrument `scripts/check-t4-coach-gate.py`. Realizes the Phase A requirements view for the coach capability.\n\n## Document\n\nThe catalogue states what must hold. It does not state that it held at the snapshot: the executable mapping exists and names twelve tests, but no sha-bound run is present in the inputs, and the project acceptance record is red on governance checks.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:01.279361Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-73fb-7425-98ae-0f900e1fef20",
      "document_id": "01a2240e-73fb-7425-98ae-0f900e1fef20",
      "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470"
    },
    "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
    "size_bytes": 1415
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:05.821998Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1415,
  "status": "active",
  "title": "Requirements Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:05.821998Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-94d6-7e50-9d94-9e94feda14aa; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements. R1\u2013R6 restate SPEC_V2 \u00a712 in testable form and bind each clause to its named test in `crates/actions/tests/coach.rs`. R7 keeps the remedy honest: the effect runs before the row and a failure rolls both back. R8 makes the confidence floor explicit (0.7, ask below it). R9 requires the gate to be an instrument, not a prose claim, and binds its evidence to the checked-out HEAD. R10 protects the audit trail by grant rather than convention.\n\n## Links\n\nDerives from SPEC_V2 \u00a712 and \u00a76.2, the module documentation in `crates/actions/src/coach.rs`, the kata open gate in `crates/actions/src/kata.rs`, and the gate instrument `scripts/check-t4-coach-gate.py`. Realizes the Phase A requirements view for the coach capability.\n\n## Document\n\nThe catalogue states what must hold. It does not state that it held at the snapshot: the executable mapping exists and names twelve tests, but no sha-bound run is present in the inputs, and the project acceptance record is red on governance checks.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:01.279361Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-73fb-7425-98ae-0f900e1fef20",
      "document_id": "01a2240e-73fb-7425-98ae-0f900e1fef20",
      "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470"
    },
    "sha256": "b9aaf70dd87301300a636321a472fda54d3934ea20ffc04bedcca929f6f6d470",
    "size_bytes": 1415
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:05.821998Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1415,
  "status": "active",
  "title": "Requirements Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:05.821998Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Assignment\n\nAuthor the retrospective Phase-A contract for T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: reconstruct and publish the seven mandatory Phase A\u2013D artefacts, this Statement of Architecture Work, the delivery contract and the single WBS deliverable; record the Phase-G review; publish the `project-brief` and `evidence` outputs; and record the retrospective re-close dated 2026-11-24. The work does not re-run acceptance; the close rests on the snapshot record and on the CLOSED linked issues #605 and #606.\n\n## Scope\n\nThe decision-forums slice of SPEC_V2 \u00a712 and \u00a76.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the artefacts and contracts; the Architecture Board (conveyor-architecture-board) reviews the architecture set and the SoAW; conveyor-approver decides the Phase-G contract reviews and the compliance verdict; the chair of each meeting owns the agenda, the minutes publish gate and each item's close; job bindings and human `app_user` seats record their own positions, conditions and commitments; the owner holds an ordinary seat and may participate live or asynchronously. No role may select agenda items by judgement, infer a position, mark attendance or waive evidence.\n\n## Acceptance criteria\n\nThe gate in `acceptance/programme/T19.toml`: a meeting is a card plus a typed record; an agenda item that decides names exactly one approval; each qualifying seat records one position and `close_item` writes one `approval_decision` per seat with `via='meeting'`; the item outcome derives by arithmetic over those rows under the stricter of the meeting type's rule and the approval's policy, including quorum, required departments, dual control, evidence and the P4 conflict exclusion; an observer never counts; a quorum miss defers with reason `inquorate`; an item with no outcome cannot close; and no transcript or chat is a decision. The eight meetings suites and the web room spec pass at the delivered head. The snapshot records no rework-time execution of this instrument, and this pack records that limit rather than claiming a fresh pass.\n\n## Contract\n\nThe delivery contract for T19 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 202\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111929Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "document_id": "01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97"
    },
    "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
    "size_bytes": 3867
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:06.971504Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3867,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:06.971504Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Assignment\n\nAuthor the retrospective Phase-A contract for T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: reconstruct and publish the seven mandatory Phase A\u2013D artefacts, this Statement of Architecture Work, the delivery contract and the single WBS deliverable; record the Phase-G review; publish the `project-brief` and `evidence` outputs; and record the retrospective re-close dated 2026-11-24. The work does not re-run acceptance; the close rests on the snapshot record and on the CLOSED linked issues #605 and #606.\n\n## Scope\n\nThe decision-forums slice of SPEC_V2 \u00a712 and \u00a76.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the artefacts and contracts; the Architecture Board (conveyor-architecture-board) reviews the architecture set and the SoAW; conveyor-approver decides the Phase-G contract reviews and the compliance verdict; the chair of each meeting owns the agenda, the minutes publish gate and each item's close; job bindings and human `app_user` seats record their own positions, conditions and commitments; the owner holds an ordinary seat and may participate live or asynchronously. No role may select agenda items by judgement, infer a position, mark attendance or waive evidence.\n\n## Acceptance criteria\n\nThe gate in `acceptance/programme/T19.toml`: a meeting is a card plus a typed record; an agenda item that decides names exactly one approval; each qualifying seat records one position and `close_item` writes one `approval_decision` per seat with `via='meeting'`; the item outcome derives by arithmetic over those rows under the stricter of the meeting type's rule and the approval's policy, including quorum, required departments, dual control, evidence and the P4 conflict exclusion; an observer never counts; a quorum miss defers with reason `inquorate`; an item with no outcome cannot close; and no transcript or chat is a decision. The eight meetings suites and the web room spec pass at the delivered head. The snapshot records no rework-time execution of this instrument, and this pack records that limit rather than claiming a fresh pass.\n\n## Contract\n\nThe delivery contract for T19 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 202\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111929Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "document_id": "01a22408-b6a2-73f4-80b6-e5d6946a457d",
      "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97"
    },
    "sha256": "2661051a374cc8d884060e987c2121a7d8b5a7d6c670550ceeac85a710050f97",
    "size_bytes": 3867
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:06.971504Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3867,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:06.971504Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T19.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T19` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T19.json` at the rehearsal snapshot; `acceptance/programme/T19.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 15 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T19 Decision forums (meetings)'s own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-91d3-7793-9438-ff1b6de4aaf5.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.338436Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "document_id": "01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e"
    },
    "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
    "size_bytes": 1874
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:07.280665Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1874,
  "status": "active",
  "title": "Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:07.280665Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T19.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T19` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T19.json` at the rehearsal snapshot; `acceptance/programme/T19.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 15 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T19 Decision forums (meetings)'s own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-91d3-7793-9438-ff1b6de4aaf5.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.338436Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "document_id": "01a22408-91d3-7793-9438-ff1b6de4aaf5",
      "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e"
    },
    "sha256": "71f83dd49d9ba41a295a3c2db8311e32636b7f7e3103c2a22fa7fbdfbb5ca58e",
    "size_bytes": 1874
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:07.280665Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1874,
  "status": "active",
  "title": "Definition of done \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:07.280665Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business Capability Map \u2014 T4 Kanban coach (Phase B)\n\n## Metadata\n\nType diagram; phase B; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-f584-75ea-90cd-b929dd945aa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight capabilities. The record claims the slice is built and issue #75 is closed, so each capability is recorded as declared built with the code or test that carries it. Nothing is recorded as accepted: the 2026-11-24 project acceptance run is red, and its failures are governance checks rather than a demonstration that the coach clauses pass. The systemic-learning capability stops at kata open by design; observe, analyse, measure and adopt are T5's.\n\n## Links\n\nDerives from the Phase A solution concept and requirements, SPEC_V2 \u00a712 and \u00a79.3\u2013\u00a79.4 for the kata hand-off, and the project row's measured status. Realizes the Phase B capability view for the coach capability.\n\n## Document\n\nThis map is an honest maturity statement, not a promotional one. Where the record says built and no acceptance run supports it, the map says declared built and names the missing evidence instead of upgrading the claim. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111774Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-af7d-7749-9b00-08fbdda20b79",
      "document_id": "01a2240e-af7d-7749-9b00-08fbdda20b79",
      "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add"
    },
    "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
    "size_bytes": 1328
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:07.288764Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1328,
  "status": "active",
  "title": "Business Capability Map \u2014 T4 Kanban coach (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:07.288764Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business Capability Map \u2014 T4 Kanban coach (Phase B)\n\n## Metadata\n\nType diagram; phase B; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-f584-75ea-90cd-b929dd945aa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight capabilities. The record claims the slice is built and issue #75 is closed, so each capability is recorded as declared built with the code or test that carries it. Nothing is recorded as accepted: the 2026-11-24 project acceptance run is red, and its failures are governance checks rather than a demonstration that the coach clauses pass. The systemic-learning capability stops at kata open by design; observe, analyse, measure and adopt are T5's.\n\n## Links\n\nDerives from the Phase A solution concept and requirements, SPEC_V2 \u00a712 and \u00a79.3\u2013\u00a79.4 for the kata hand-off, and the project row's measured status. Realizes the Phase B capability view for the coach capability.\n\n## Document\n\nThis map is an honest maturity statement, not a promotional one. Where the record says built and no acceptance run supports it, the map says declared built and names the missing evidence instead of upgrading the claim. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.111774Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-af7d-7749-9b00-08fbdda20b79",
      "document_id": "01a2240e-af7d-7749-9b00-08fbdda20b79",
      "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add"
    },
    "sha256": "f9b7a20cc667c6dcd80fc5ea4cd12ec0277e81ecef03dd22a9da9d2f03fe7add",
    "size_bytes": 1328
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:07.288764Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1328,
  "status": "active",
  "title": "Business Capability Map \u2014 T4 Kanban coach (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:07.288764Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)\n\n## Metadata\n\nType catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-27ab-7464-918c-e0e07c1a43dc; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine entities and components. The pair coach_interruption/coach_remedy is deliberately asymmetric: the interruption must change as triage and state advance, while the remedy is append-only and the runtime's grants forbid editing it. The partial unique index is the structural guarantee behind 'one card per signature'. The policy row is data, not code: operators can widen the window, move the confidence floor or declare additional systemic classes without a deploy. The kata and its measurement are referenced here because the coach opens them; their full lifecycle is T5's.\n\n## Links\n\nDerives from the coach store contract in `crates/store/src/coach.rs`, the policy read in `crates/actions/src/coach.rs`, the kata open path in `crates/actions/src/kata.rs`, and the grants in `scripts/grants-runtime.sql`. Realizes the Phase C data view for the coach capability.\n\n## Document\n\nThe catalog describes the entities as the code and migrations define them. It does not assert that every migration ran in production at the snapshot, nor that the measurement path has been exercised; those claims belong to a green gate run that the inputs do not contain. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.190233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ce19-7000-bd38-82f546f388c3",
      "document_id": "01a2240e-ce19-7000-bd38-82f546f388c3",
      "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e"
    },
    "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
    "size_bytes": 1576
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:08.375228Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1576,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.375228Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)\n\n## Metadata\n\nType catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-27ab-7464-918c-e0e07c1a43dc; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine entities and components. The pair coach_interruption/coach_remedy is deliberately asymmetric: the interruption must change as triage and state advance, while the remedy is append-only and the runtime's grants forbid editing it. The partial unique index is the structural guarantee behind 'one card per signature'. The policy row is data, not code: operators can widen the window, move the confidence floor or declare additional systemic classes without a deploy. The kata and its measurement are referenced here because the coach opens them; their full lifecycle is T5's.\n\n## Links\n\nDerives from the coach store contract in `crates/store/src/coach.rs`, the policy read in `crates/actions/src/coach.rs`, the kata open path in `crates/actions/src/kata.rs`, and the grants in `scripts/grants-runtime.sql`. Realizes the Phase C data view for the coach capability.\n\n## Document\n\nThe catalog describes the entities as the code and migrations define them. It does not assert that every migration ran in production at the snapshot, nor that the measurement path has been exercised; those claims belong to a green gate run that the inputs do not contain. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.190233Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ce19-7000-bd38-82f546f388c3",
      "document_id": "01a2240e-ce19-7000-bd38-82f546f388c3",
      "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e"
    },
    "sha256": "177eb21f893509dfe1a8c9879ccc997b1cada57881bc351827652041b368718e",
    "size_bytes": 1576
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:08.375228Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1576,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.375228Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-6415-7dbb-bb08-ef2baa58aaa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nSeven drivers and their goals. D1\u2013D3 are the SPEC_V2 \u00a712 clauses themselves: one card, one remedy; repeat escalation; no recursion. D4 states the depth cap explicitly. D5 hands systemic learning to the kata family. D6 protects the audit trail: the append-only remedy table is enforced by grants, not by convention. D7 is the rework's own driver: the project row is active and viable as rework, its single review is non_conformant, and the packet is authored to make that state legible instead of papering over it.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, the \u00a76.2 closed-set discipline, the coach module in `crates/actions/src/coach.rs` and the kata open gate in `crates/actions/src/kata.rs`. Realizes the Phase A driver view for the coach capability; reuses the board, process and approval primitives from P0 and the provenance from T3.\n\n## Document\n\nThis catalogue records intent, not acceptance. `docs/evidence/rework/T4.json` shows the gate red at 2026-11-24T21:07:28Z: T4-charter, T4-review, T4-artefact-standard and T4-rework fail, and the overall gate follows them. Nothing here asserts a successful run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.328358Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a492-7654-bac5-abf253d97bba",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "document_id": "01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f"
    },
    "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
    "size_bytes": 1532
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:08.444208Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1532,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.444208Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-6415-7dbb-bb08-ef2baa58aaa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nSeven drivers and their goals. D1\u2013D3 are the SPEC_V2 \u00a712 clauses themselves: one card, one remedy; repeat escalation; no recursion. D4 states the depth cap explicitly. D5 hands systemic learning to the kata family. D6 protects the audit trail: the append-only remedy table is enforced by grants, not by convention. D7 is the rework's own driver: the project row is active and viable as rework, its single review is non_conformant, and the packet is authored to make that state legible instead of papering over it.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, the \u00a76.2 closed-set discipline, the coach module in `crates/actions/src/coach.rs` and the kata open gate in `crates/actions/src/kata.rs`. Realizes the Phase A driver view for the coach capability; reuses the board, process and approval primitives from P0 and the provenance from T3.\n\n## Document\n\nThis catalogue records intent, not acceptance. `docs/evidence/rework/T4.json` shows the gate red at 2026-11-24T21:07:28Z: T4-charter, T4-review, T4-artefact-standard and T4-rework fail, and the overall gate follows them. Nothing here asserts a successful run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.328358Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a492-7654-bac5-abf253d97bba",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "document_id": "01a2240e-5495-71fc-9c48-cb553ecc9a34",
      "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f"
    },
    "sha256": "d30aff63a62e60cc16da790e5aab4e56ccbdd3a7787b77f5aaea126fb0f8333f",
    "size_bytes": 1532
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:07:08.444208Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1532,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.444208Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Compliance Review \u2014 Decision forums (meetings)\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22409-e0e5-7b42-971e-935c21c34d47: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.331745Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a495-7273-9f77-f824057ce76e",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a2240b-ef6a-7128-9247-2f320701092b",
      "document_id": "01a2240b-ef6a-7128-9247-2f320701092b",
      "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4"
    },
    "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
    "size_bytes": 35184,
    "unit": "artefact:T19:compliance-review:ce840660d18c97a4"
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.526319Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 35184,
  "status": "active",
  "title": "Compliance Review \u2014 Decision forums (meetings)",
  "unit": "artefact:T19:compliance-review:ce840660d18c97a4",
  "updated_at": "2026-12-14T17:07:08.526319Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance Review \u2014 Decision forums (meetings)\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22409-e0e5-7b42-971e-935c21c34d47: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n      \"created_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20ce0-5183-776c-84bd-327f2301b19b\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-5316-7ea3-95df-001bd0b15560\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:37:58.210655+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n      \"created_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"evidence\": {\n        \"basis\": \"docs/plans/T19/evidence.md and docs/plans/T19/closure-review.md\",\n        \"contract_id\": \"01a20cea-91bb-77f4-a880-044c90bb5f0e\",\n        \"delegation_ref\": \"01a1fb9f-ac2d-732d-b274-1079be3dd2b3\"\n      },\n      \"findings\": [\n        {\n          \"item\": \"meeting_type authoring route\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"T9 board / T10 cadence binding to meeting types\",\n          \"kind\": \"follow-up\",\n          \"owner\": \"programme-architect\"\n        },\n        {\n          \"item\": \"tranche-4 authorisation is the programme's retrospective chain (#526), not a T19 delivery deviation\",\n          \"kind\": \"note\"\n        }\n      ],\n      \"id\": \"01a20ceb-66b2-75a4-ac9f-6ceae8ab187d\",\n      \"level\": \"conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-24T09:38:03.239657+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a22409-123f-754d-bb53-ba49188449b5\",\n      \"created_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"evidence\": {\n        \"artefacts\": \"seven approved: stakeholder_map 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, driver_goal_objective 01a20cde-0f97-7f74-afd8-7cd74e0990e3, requirements_catalog 01a20cde-371c-7d85-ae2d-780453958bef, solution_concept 01a20cde-5f86-7720-9a16-36a964ef255d, business_capability_map 01a20cde-86d7-7257-a45e-b4731ab423a4, data_entity_catalog 01a20cde-adbf-7626-9b2b-58faf7164755, technology_standards 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7\",\n        \"contracts\": \"SoAW 01a20ce0-5183-776c-84bd-327f2301b19b (approval 01a20ce0-644d-7340-a696-1af10fa8c61e); delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e (approval 01a20cea-a68f-7e08-8d0c-399759ef16e0), both live\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"limit\": \"no acceptance run or suite result is recorded in the snapshot; this is a record-level retrospective\",\n        \"manifest\": \"acceptance/programme/T19.toml\",\n        \"outputs\": \"project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd, inception-analysis 01a20ca7-e839-776b-a940-398db85449a8, architecture-design 01a20ca7-fee3-7296-82dd-142d538fcc35, evidence 01a20ca8-1595-71e2-9398-21bbd70ed089, closure-review 01a20ca8-2a1f-75bb-8dd2-fdde95e78a09, architecture-artifact 01a20ce4-73e4-7009-9ec7-eb2265e9e84e\",\n        \"project_row\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1, key T19, status closed, meta measured_status built, depends_on T1/T2/T3/P0, issues 605 and 606\",\n        \"reviews\": \"01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d, both conformant, 2026-11-24T09:37\\u201309:38Z, conveyor-approver\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"snapshot\": \"/tmp/conv526-w1-snap/data, facts generated 2026-11-24T22:28:59+00:00\",\n        \"tranche\": \"tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce authorised 2026-11-24T17:04:34Z by review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb\"\n      },\n      \"findings\": \"Retrospective Phase-G review of T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The snapshot records the project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 as status closed with meta measured_status built; the seven Phase A\\u2013D artefacts are approved; the SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live; and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are conformant, both decided by conveyor-approver on 2026-11-24. Tranche 4 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb (decision continue), and issues #605 and #606 are CLOSED. The verdict is consistent: this pack reconstructs the record and authors the mandatory artefacts, but the snapshot holds no acceptance run of acceptance/programme/T19.toml or the eight meetings suites at rework time, so compliant or conformant would rest on the closure claim rather than measured evidence. Both linked issues are CLOSED and the project row is status closed, so the pack records the retrospective re-close dated 2026-11-24 with its closure review; the re-close rests on the snapshot record, not on a re-run acceptance. Nothing in the record is non_conformant.\",\n      \"id\": \"01a22409-e0e5-7b42-971e-935c21c34d47\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a20c80-b9b8-7214-abc6-f2c4f75a1fc1\",\n      \"reviewed_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:22:36.894685+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.331745Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a495-7273-9f77-f824057ce76e",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a2240b-ef6a-7128-9247-2f320701092b",
      "document_id": "01a2240b-ef6a-7128-9247-2f320701092b",
      "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4"
    },
    "sha256": "ce840660d18c97a419127ead55437773272505d77a61e1f66e66b1ada2ca85a4",
    "size_bytes": 35184,
    "unit": "artefact:T19:compliance-review:ce840660d18c97a4"
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.526319Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 35184,
  "status": "active",
  "title": "Compliance Review \u2014 Decision forums (meetings)",
  "unit": "artefact:T19:compliance-review:ce840660d18c97a4",
  "updated_at": "2026-12-14T17:07:08.526319Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Current state\n\nThe slice's capability map is the state of record; the live row is `closed` at version 2. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it; D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record; G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat; G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact; O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item; O2 An item whose required department is absent defers with reason inquorate and cannot be decided; O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version; O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven \u2014 The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.\n- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids \u2014 The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.\n\n## Dependency map\n\nT1, T2, T3, P0 \u2192 T19. T19 supplies: Sponsoring group; Architecture Board; Meeting chair; Job bindings by department; Human app_user seats including the owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T2', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.274138Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45e-75a0-accd-548066463393",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22408-a428-73b7-adbd-48f2677e2e87",
      "document_id": "01a22408-a428-73b7-adbd-48f2677e2e87",
      "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2"
    },
    "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
    "size_bytes": 3287
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.422219Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3287,
  "status": "active",
  "title": "Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.422219Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Current state\n\nThe slice's capability map is the state of record; the live row is `closed` at version 2. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it; D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record; G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat; G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact; O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item; O2 An item whose required department is absent defers with reason inquorate and cannot be decided; O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version; O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven \u2014 The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.\n- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids \u2014 The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.\n\n## Dependency map\n\nT1, T2, T3, P0 \u2192 T19. T19 supplies: Sponsoring group; Architecture Board; Meeting chair; Job bindings by department; Human app_user seats including the owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T2', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.274138Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45e-75a0-accd-548066463393",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22408-a428-73b7-adbd-48f2677e2e87",
      "document_id": "01a22408-a428-73b7-adbd-48f2677e2e87",
      "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2"
    },
    "sha256": "274fd9e75c013d6bba0e34caf9f5756fc092a8e499c3a3972606612035a50af2",
    "size_bytes": 3287
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.422219Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3287,
  "status": "active",
  "title": "Architecture Analysis \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.422219Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T19 record, when `T19-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T19 record, when `T19-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T19 record, when `T19-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T19 record, when `T19-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T19 record, when `T19-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T19 record, when `T19-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T19 record, when `T19-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T19 record, when `T19-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T19 record, when `T19-pi-plan` runs, then the tranche-4 PI plan is published.\nAC10 Given the T19 record, when `T19-pi-objectives` runs, then the tranche-4 PI objectives are published.\nAC11 Given the T19 record, when `T19-wsjf` runs, then every WBS node carries the four WSJF inputs.\nAC12 Given the T19 record, when `T19-demo-credits` runs, then every accepted deliverable has a demo credit.\nAC13 Given the T19 record, when `T19-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T19 record, when `T19-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T19 record, when `T19-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T19 record, when `T19-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T19 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T19 Decision forums (meetings) carries **15 open packages** of the v4 standard: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T19.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 2 with viability `None`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-72cc-73dc-9655-b6d3b6ea7c60.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.273737Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45f-77c8-8d91-73a31841f349",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "document_id": "01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a"
    },
    "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
    "size_bytes": 4096
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.470504Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4096,
  "status": "active",
  "title": "Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.470504Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T19 record, when `T19-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T19 record, when `T19-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T19 record, when `T19-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T19 record, when `T19-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T19 record, when `T19-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T19 record, when `T19-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T19 record, when `T19-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T19 record, when `T19-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T19 record, when `T19-pi-plan` runs, then the tranche-4 PI plan is published.\nAC10 Given the T19 record, when `T19-pi-objectives` runs, then the tranche-4 PI objectives are published.\nAC11 Given the T19 record, when `T19-wsjf` runs, then every WBS node carries the four WSJF inputs.\nAC12 Given the T19 record, when `T19-demo-credits` runs, then every accepted deliverable has a demo credit.\nAC13 Given the T19 record, when `T19-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T19 record, when `T19-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T19 record, when `T19-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T19 record, when `T19-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T19 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T19 Decision forums (meetings) carries **15 open packages** of the v4 standard: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T19.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 2 with viability `None`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #605 \u2014 T19-0: plan and programme artefacts for decision forums (meetings)\n  - #606 \u2014 T19: decision forums \u2014 meetings as the decision forum\n  - #650 \u2014 T19 close-out: the live gate, the closure review and the published programme record\n- This document's published page: `docs/design/docs/output-01a22408-72cc-73dc-9655-b6d3b6ea7c60.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:07:02.273737Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27585-a45f-77c8-8d91-73a31841f349",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "document_id": "01a22408-72cc-73dc-9655-b6d3b6ea7c60",
      "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a"
    },
    "sha256": "c475c7d1fbb796d1ec851ec57684d22b1817f5902c541eceb906f04766b8f48a",
    "size_bytes": 4096
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:07:08.470504Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4096,
  "status": "active",
  "title": "Acceptance criteria \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:07:08.470504Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.540543Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-73fb-7425-98ae-0f900e1fef20 as a new version with the same body (sha256 b9aaf70dd873), then publish 01a27585-a0e2-7763-aa2e-d57f20336bfa under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c932-7ce5-818f-16f9a654e87e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.540543Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-73fb-7425-98ae-0f900e1fef20 as a new version with the same body (sha256 b9aaf70dd873), then publish 01a27585-a0e2-7763-aa2e-d57f20336bfa under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-c932-7ce5-818f-16f9a654e87e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a0e2-7763-aa2e-d57f20336bfa",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a0e2-7763-aa2e-d57f20336bfa",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.767587Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a22408-b6a2-73f4-80b6-e5d6946a457d as a new version with the same body (sha256 2661051a374c), then publish 01a27585-a3bc-767f-ac78-67e2c1dead85 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca0c-7568-b895-c8be42d1abb2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a3bc-767f-ac78-67e2c1dead85",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.767587Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a22408-b6a2-73f4-80b6-e5d6946a457d as a new version with the same body (sha256 2661051a374c), then publish 01a27585-a3bc-767f-ac78-67e2c1dead85 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca0c-7568-b895-c8be42d1abb2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a3bc-767f-ac78-67e2c1dead85",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a3bc-767f-ac78-67e2c1dead85",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.939918Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-af7d-7749-9b00-08fbdda20b79 as a new version with the same body (sha256 f9b7a20cc667), then publish 01a27585-a3bd-74cf-8fc3-b1a5ecb65810 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-caae-78bb-91ee-838feb259cb5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.939918Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-af7d-7749-9b00-08fbdda20b79 as a new version with the same body (sha256 f9b7a20cc667), then publish 01a27585-a3bd-74cf-8fc3-b1a5ecb65810 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-caae-78bb-91ee-838feb259cb5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a3bd-74cf-8fc3-b1a5ecb65810",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.862442Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a22408-91d3-7793-9438-ff1b6de4aaf5 as a new version with the same body (sha256 71f83dd49d9b), then publish 01a27585-a49d-7594-b8f2-2a264faeaaf9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca63-7795-9410-8bc861d3ea99",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:11.862442Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a22408-91d3-7793-9438-ff1b6de4aaf5 as a new version with the same body (sha256 71f83dd49d9b), then publish 01a27585-a49d-7594-b8f2-2a264faeaaf9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-ca63-7795-9410-8bc861d3ea99",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a49d-7594-b8f2-2a264faeaaf9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a49d-7594-b8f2-2a264faeaaf9",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.058879Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-ce19-7000-bd38-82f546f388c3 as a new version with the same body (sha256 177eb21f8935), then publish 01a27585-a40a-77c0-b557-0b1d8e0299b9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-cf0b-7e07-8956-080fa50987b1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.058879Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-ce19-7000-bd38-82f546f388c3 as a new version with the same body (sha256 177eb21f8935), then publish 01a27585-a40a-77c0-b557-0b1d8e0299b9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-cf0b-7e07-8956-080fa50987b1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a40a-77c0-b557-0b1d8e0299b9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a40a-77c0-b557-0b1d8e0299b9",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.876050Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-5495-71fc-9c48-cb553ecc9a34 as a new version with the same body (sha256 d30aff63a62e), then publish 01a27585-a492-7654-bac5-abf253d97bba under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d249-7c08-af4d-b310a91b5f05",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a492-7654-bac5-abf253d97bba",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a492-7654-bac5-abf253d97bba",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.876050Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-5495-71fc-9c48-cb553ecc9a34 as a new version with the same body (sha256 d30aff63a62e), then publish 01a27585-a492-7654-bac5-abf253d97bba under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d249-7c08-af4d-b310a91b5f05",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a492-7654-bac5-abf253d97bba",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a492-7654-bac5-abf253d97bba",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.871045Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a2240b-ef6a-7128-9247-2f320701092b as a new version with the same body (sha256 ce840660d18c), then publish 01a27585-a495-7273-9f77-f824057ce76e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d237-7423-84a9-eb8f7552488a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a495-7273-9f77-f824057ce76e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a495-7273-9f77-f824057ce76e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:13.871045Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a2240b-ef6a-7128-9247-2f320701092b as a new version with the same body (sha256 ce840660d18c), then publish 01a27585-a495-7273-9f77-f824057ce76e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d237-7423-84a9-eb8f7552488a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a495-7273-9f77-f824057ce76e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a495-7273-9f77-f824057ce76e",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:14.127134Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a22408-a428-73b7-adbd-48f2677e2e87 as a new version with the same body (sha256 274fd9e75c01), then publish 01a27585-a45e-75a0-accd-548066463393 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d33d-7db6-83a8-bc54fb121161",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a45e-75a0-accd-548066463393",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a45e-75a0-accd-548066463393",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:14.127134Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a22408-a428-73b7-adbd-48f2677e2e87 as a new version with the same body (sha256 274fd9e75c01), then publish 01a27585-a45e-75a0-accd-548066463393 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d33d-7db6-83a8-bc54fb121161",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a45e-75a0-accd-548066463393",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a45e-75a0-accd-548066463393",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:14.787841Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a22408-72cc-73dc-9655-b6d3b6ea7c60 as a new version with the same body (sha256 c475c7d1fbb7), then publish 01a27585-a45f-77c8-8d91-73a31841f349 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d5c6-772c-8d27-412a8d42dca5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a45f-77c8-8d91-73a31841f349",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a45f-77c8-8d91-73a31841f349",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:07:14.787841Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a22408-72cc-73dc-9655-b6d3b6ea7c60 as a new version with the same body (sha256 c475c7d1fbb7), then publish 01a27585-a45f-77c8-8d91-73a31841f349 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27585-d5c6-772c-8d27-412a8d42dca5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27585-a45f-77c8-8d91-73a31841f349",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27585-a45f-77c8-8d91-73a31841f349",
  "version": 1
}
```
