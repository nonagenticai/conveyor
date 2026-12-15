# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-c575-749c-a0c8-82c44effa477; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: eight components and six edges. The schema holds the immutable remedy and the mutable interruption; the store supplies the closed vocabularies and the transaction helpers; the actions module supplies the four coach verbs and the policy read; the kata module receives only systemic classes with a pinned instrument. The human gates are approval rows, not side channels. The tests and the gate instrument are drawn as components because the slice's acceptance is executable, not narrative.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, \u00a76.2 and \u00a76.3, the coach and kata modules, and the gate instrument. Realizes the Phase A solution concept for the coach capability; reuses the board card, the process run and the approval primitive from P0 and the failed-run provenance from T3.\n\n## Document\n\nThe diagram records the intended wiring. It makes no claim that the wiring passed at the snapshot: the gate is red in `docs/evidence/rework/T4.json`, and the test `a_duplicate_remedy_is_refused` carries the typed duplicate-remedy refusal with no recorded run of the twelve tests in the inputs.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:12.901047Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "document_id": "01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3"
    },
    "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
    "size_bytes": 1510
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1510,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:12.901047Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-c575-749c-a0c8-82c44effa477; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: eight components and six edges. The schema holds the immutable remedy and the mutable interruption; the store supplies the closed vocabularies and the transaction helpers; the actions module supplies the four coach verbs and the policy read; the kata module receives only systemic classes with a pinned instrument. The human gates are approval rows, not side channels. The tests and the gate instrument are drawn as components because the slice's acceptance is executable, not narrative.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, \u00a76.2 and \u00a76.3, the coach and kata modules, and the gate instrument. Realizes the Phase A solution concept for the coach capability; reuses the board card, the process run and the approval primitive from P0 and the failed-run provenance from T3.\n\n## Document\n\nThe diagram records the intended wiring. It makes no claim that the wiring passed at the snapshot: the gate is red in `docs/evidence/rework/T4.json`, and the test `a_duplicate_remedy_is_refused` carries the typed duplicate-remedy refusal with no recorded run of the twelve tests in the inputs.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:12.901047Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "document_id": "01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3"
    },
    "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
    "size_bytes": 1510
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1510,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:12.901047Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Closure review \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)\n\n## Outcome vs acceptance\n\nT19's acceptance gate in acceptance/programme/T19.toml is the meeting-as-card-plus-typed-record contract: one approval per deciding item, one typed position per qualifying seat, per-seat approval_decision rows with via='meeting', the stricter-wins arithmetic including quorum, required departments, dual control, evidence and the P4 conflict exclusion, inquorate deferral, no close without an outcome, and no transcript or chat treated as a decision. The snapshot records the project as built and closed, both linked issues CLOSED, the seven Phase A\u2013D artefacts approved, two live contracts and two conformant contract reviews; it holds no rework-time execution of the gate, so this review records acceptance as delivered on the record's evidence and does not claim a fresh pass.\n\n## Evidence\n\nThe evidence at the snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 status closed with measured_status built; issues #605 and #606 CLOSED; artefacts 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, 01a20cde-0f97-7f74-afd8-7cd74e0990e3, 01a20cde-371c-7d85-ae2d-780453958bef, 01a20cde-5f86-7720-9a16-36a964ef255d, 01a20cde-86d7-7257-a45e-b4731ab423a4, 01a20cde-adbf-7626-9b2b-58faf7164755 and 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7 approved; contracts 01a20ce0-5183-776c-84bd-327f2301b19b and 01a20cea-91bb-77f4-a880-044c90bb5f0e live, with reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d conformant; tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; outputs published, including project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd and evidence 01a20ca8-1595-71e2-9398-21bbd70ed089.\n\n## Open items\n\nNo open P0 or P1 item is visible in the captured issue list: #605 and #606 are both CLOSED and the facts carry no unresolved rework package for T19. The eight meetings suites and meetings.spec.ts must still be run at a future rework head if a verdict above consistent is wanted, and the /meetings console, the T18 UI shell and the T9 governance_body and T10 programme_cadence bindings remain follow-up integration units owned by the programme, not conditions of this close.\n\n## Decision\n\nClose T19. The retrospective re-close is dated 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: the project row already reads status closed, both linked issues are CLOSED, and the governance record \u2014 charter, Statement of Architecture Work, seven A\u2013D artefacts, delivery contract, WBS deliverable and this review \u2014 is authored and consistent with the snapshot. The verdict is consistent rather than compliant because no acceptance run is recorded at rework time; that limit is stated, not waived, and it does not block the close.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.225372Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d67-754d-89bb-2135889585a5",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "document_id": "01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400"
    },
    "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
    "size_bytes": 2797
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2797,
  "status": "active",
  "title": "Closure review \u2014 T19 (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.225372Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure review \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)\n\n## Outcome vs acceptance\n\nT19's acceptance gate in acceptance/programme/T19.toml is the meeting-as-card-plus-typed-record contract: one approval per deciding item, one typed position per qualifying seat, per-seat approval_decision rows with via='meeting', the stricter-wins arithmetic including quorum, required departments, dual control, evidence and the P4 conflict exclusion, inquorate deferral, no close without an outcome, and no transcript or chat treated as a decision. The snapshot records the project as built and closed, both linked issues CLOSED, the seven Phase A\u2013D artefacts approved, two live contracts and two conformant contract reviews; it holds no rework-time execution of the gate, so this review records acceptance as delivered on the record's evidence and does not claim a fresh pass.\n\n## Evidence\n\nThe evidence at the snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 status closed with measured_status built; issues #605 and #606 CLOSED; artefacts 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, 01a20cde-0f97-7f74-afd8-7cd74e0990e3, 01a20cde-371c-7d85-ae2d-780453958bef, 01a20cde-5f86-7720-9a16-36a964ef255d, 01a20cde-86d7-7257-a45e-b4731ab423a4, 01a20cde-adbf-7626-9b2b-58faf7164755 and 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7 approved; contracts 01a20ce0-5183-776c-84bd-327f2301b19b and 01a20cea-91bb-77f4-a880-044c90bb5f0e live, with reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d conformant; tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; outputs published, including project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd and evidence 01a20ca8-1595-71e2-9398-21bbd70ed089.\n\n## Open items\n\nNo open P0 or P1 item is visible in the captured issue list: #605 and #606 are both CLOSED and the facts carry no unresolved rework package for T19. The eight meetings suites and meetings.spec.ts must still be run at a future rework head if a verdict above consistent is wanted, and the /meetings console, the T18 UI shell and the T9 governance_body and T10 programme_cadence bindings remain follow-up integration units owned by the programme, not conditions of this close.\n\n## Decision\n\nClose T19. The retrospective re-close is dated 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: the project row already reads status closed, both linked issues are CLOSED, and the governance record \u2014 charter, Statement of Architecture Work, seven A\u2013D artefacts, delivery contract, WBS deliverable and this review \u2014 is authored and consistent with the snapshot. The verdict is consistent rather than compliant because no acceptance run is recorded at rework time; that limit is stated, not waived, and it does not block the close.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.225372Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d67-754d-89bb-2135889585a5",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "document_id": "01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400"
    },
    "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
    "size_bytes": 2797
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2797,
  "status": "active",
  "title": "Closure review \u2014 T19 (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.225372Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T19's content pack, `acceptance/programme/T19.toml` and T19's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T19.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 15 live v4 packages that name T19 Decision forums (meetings): std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T19.toml`; the work is the 15 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T19`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT19 depends on T1, T2 and T3 for the typed primitives the meeting references \u2014 the approval and its decision rows, the card, the governed asset and the dependency edge \u2014 and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.247145Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "document_id": "01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756"
    },
    "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
    "size_bytes": 3050
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3050,
  "status": "active",
  "title": "Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.247145Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T19's content pack, `acceptance/programme/T19.toml` and T19's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T19.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 15 live v4 packages that name T19 Decision forums (meetings): std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T19.toml`; the work is the 15 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T19`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT19 depends on T1, T2 and T3 for the typed primitives the meeting references \u2014 the approval and its decision rows, the card, the governed asset and the dependency edge \u2014 and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.247145Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "document_id": "01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756"
    },
    "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
    "size_bytes": 3050
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3050,
  "status": "active",
  "title": "Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.247145Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T4's content pack, `acceptance/programme/T4.toml` and T4's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T4.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 13 live v4 packages that name T4 Kanban coach: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T4.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 9, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 18 checks of `verify-project.py --project T4`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254196Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a2240f-72a2-77a9-9525-b4ada94127bc",
      "document_id": "01a2240f-72a2-77a9-9525-b4ada94127bc",
      "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3"
    },
    "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
    "size_bytes": 2892
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2892,
  "status": "active",
  "title": "Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.254196Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T4's content pack, `acceptance/programme/T4.toml` and T4's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T4.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 13 live v4 packages that name T4 Kanban coach: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T4.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 9, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 18 checks of `verify-project.py --project T4`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254196Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a2240f-72a2-77a9-9525-b4ada94127bc",
      "document_id": "01a2240f-72a2-77a9-9525-b4ada94127bc",
      "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3"
    },
    "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
    "size_bytes": 2892
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2892,
  "status": "active",
  "title": "Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.254196Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation and the exit criteria that name T4 (engagement: decide); SRO \u2014 accountable for the coach capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) \u2014 owns the coach slice, the Phase A\u2013D set and this retrospective pack (engagement: responsible); Architecture Board (conveyor-architecture-board) \u2014 approves the seven artefacts and the delivery contract (engagement: approve); conveyor-approver \u2014 recorded the live Phase-G review 01a2028e-a1be-779d-a762-8d118fc2ec0b at level non_conformant (engagement: review). The live row is `closed` at version 12; the instrument each story is proved through is `acceptance/programme/T4.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one coach card per interruption carrying one triage, removing the driver: an interruption is opaque to the board.\n- As the SRO, I want a closed remedy set selected by the computed step, removing the driver: a model that chooses remedies is unbound.\n- As the Programme architect (conveyor-e2e), I want a per-signature window with escalation, removing the driver: repeating faults flood the board.\n- As the Architecture Board (conveyor-architecture-board), I want a depth cap that settles at one card, removing the driver: coach runs can recurse.\n- As the conveyor-approver, I want one measured kata per systemic class, removing the driver: systemic faults recur without learning.\n- As the Board users, I want an append-only remedy record, removing the driver: remedy history is editable.\n- As the Runtime operators, I want a retrospective that records rather than hides, removing the driver: the governance record is red at the snapshot.\n\n## Scenarios\n\nS1 R1 one interruption produces exactly one coach card, one triage and at most one remedy \u2014 acceptance: an_interruption_yields_one_coach_card_one_triage_and_one_remedy; the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy.\nS2 R2 both class vocabularies are closed and a foreign term is refused before any write \u2014 acceptance: a_duplicate_remedy_is_refused; the closed-set validation in crates/actions/src/coach.rs.\nS3 R3 a repeat signature inside its window escalates instead of opening a second card \u2014 acceptance: a_repeat_signature_escalates_instead_of_a_second_card.\nS4 R4 an escalated signature is never retried \u2014 acceptance: an_escalated_signature_is_not_retried.\nS5 R5 no coach card about a coach card (the depth cap) \u2014 acceptance: a_failed_coach_run_never_opens_a_coach_card; a_nested_coach_run_is_refused; a_coach_card_cannot_be_created_through_the_public_path; the_coach_chain_settles_at_one_card.\nS6 R6 a systemic class opens one measured kata; without a pinned instrument it escalates; a transient class opens none \u2014 acceptance: a_systemic_class_opens_one_measured_kata; a_systemic_class_without_a_pinned_instrument_escalates; a_transient_class_opens_no_kata.\nS7 R7 the remedy is applied before it is recorded, in one transaction \u2014 acceptance: the remedy path in crates/actions/src/coach.rs; a_duplicate_remedy_is_refused.\nS8 R8 below the confidence floor the coach asks instead of acting \u2014 acceptance: policy_tx and remedy_for in crates/actions/src/coach.rs; DEFAULT_CONFIDENCE_FLOOR.\nS9 R9 the gate is executable and its evidence is sha-bound \u2014 acceptance: --self-test asserts every clause and test is mapped; --run writes the evidence; --check validates it against HEAD.\nS10 R10 remedy history cannot be edited by the runtime \u2014 acceptance: the grants in scripts/grants-runtime.sql and the store contract in crates/store/src/coach.rs.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T4 --snapshot <snap>/data` runs the 18 gate checks; `docs/evidence/rework/T4.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T4`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-541c-7552-a127-8749f4b53b19.html`.\n\n## Notes\n\n- Scope: the stories of T4 \u2014 Kanban coach; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.354408Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a2240f-541c-7552-a127-8749f4b53b19",
      "document_id": "01a2240f-541c-7552-a127-8749f4b53b19",
      "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83"
    },
    "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
    "size_bytes": 5135
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5135,
  "status": "active",
  "title": "User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.354408Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation and the exit criteria that name T4 (engagement: decide); SRO \u2014 accountable for the coach capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) \u2014 owns the coach slice, the Phase A\u2013D set and this retrospective pack (engagement: responsible); Architecture Board (conveyor-architecture-board) \u2014 approves the seven artefacts and the delivery contract (engagement: approve); conveyor-approver \u2014 recorded the live Phase-G review 01a2028e-a1be-779d-a762-8d118fc2ec0b at level non_conformant (engagement: review). The live row is `closed` at version 12; the instrument each story is proved through is `acceptance/programme/T4.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one coach card per interruption carrying one triage, removing the driver: an interruption is opaque to the board.\n- As the SRO, I want a closed remedy set selected by the computed step, removing the driver: a model that chooses remedies is unbound.\n- As the Programme architect (conveyor-e2e), I want a per-signature window with escalation, removing the driver: repeating faults flood the board.\n- As the Architecture Board (conveyor-architecture-board), I want a depth cap that settles at one card, removing the driver: coach runs can recurse.\n- As the conveyor-approver, I want one measured kata per systemic class, removing the driver: systemic faults recur without learning.\n- As the Board users, I want an append-only remedy record, removing the driver: remedy history is editable.\n- As the Runtime operators, I want a retrospective that records rather than hides, removing the driver: the governance record is red at the snapshot.\n\n## Scenarios\n\nS1 R1 one interruption produces exactly one coach card, one triage and at most one remedy \u2014 acceptance: an_interruption_yields_one_coach_card_one_triage_and_one_remedy; the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy.\nS2 R2 both class vocabularies are closed and a foreign term is refused before any write \u2014 acceptance: a_duplicate_remedy_is_refused; the closed-set validation in crates/actions/src/coach.rs.\nS3 R3 a repeat signature inside its window escalates instead of opening a second card \u2014 acceptance: a_repeat_signature_escalates_instead_of_a_second_card.\nS4 R4 an escalated signature is never retried \u2014 acceptance: an_escalated_signature_is_not_retried.\nS5 R5 no coach card about a coach card (the depth cap) \u2014 acceptance: a_failed_coach_run_never_opens_a_coach_card; a_nested_coach_run_is_refused; a_coach_card_cannot_be_created_through_the_public_path; the_coach_chain_settles_at_one_card.\nS6 R6 a systemic class opens one measured kata; without a pinned instrument it escalates; a transient class opens none \u2014 acceptance: a_systemic_class_opens_one_measured_kata; a_systemic_class_without_a_pinned_instrument_escalates; a_transient_class_opens_no_kata.\nS7 R7 the remedy is applied before it is recorded, in one transaction \u2014 acceptance: the remedy path in crates/actions/src/coach.rs; a_duplicate_remedy_is_refused.\nS8 R8 below the confidence floor the coach asks instead of acting \u2014 acceptance: policy_tx and remedy_for in crates/actions/src/coach.rs; DEFAULT_CONFIDENCE_FLOOR.\nS9 R9 the gate is executable and its evidence is sha-bound \u2014 acceptance: --self-test asserts every clause and test is mapped; --run writes the evidence; --check validates it against HEAD.\nS10 R10 remedy history cannot be edited by the runtime \u2014 acceptance: the grants in scripts/grants-runtime.sql and the store contract in crates/store/src/coach.rs.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T4 --snapshot <snap>/data` runs the 18 gate checks; `docs/evidence/rework/T4.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T4`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-541c-7552-a127-8749f4b53b19.html`.\n\n## Notes\n\n- Scope: the stories of T4 \u2014 Kanban coach; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.354408Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a2240f-541c-7552-a127-8749f4b53b19",
      "document_id": "01a2240f-541c-7552-a127-8749f4b53b19",
      "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83"
    },
    "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
    "size_bytes": 5135
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5135,
  "status": "active",
  "title": "User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.354408Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T4 record, when `T4-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T4 record, when `T4-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T4 record, when `T4-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T4 record, when `T4-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T4 record, when `T4-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T4 record, when `T4-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T4 record, when `T4-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T4 record, when `T4-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T4 record, when `T4-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T4 record, when `T4-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T4 record, when `T4-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T4 record, when `T4-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T4 record, when `T4-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T4 record, when `T4-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T4 record, when `T4-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T4 record, when `T4-rework` runs, then no unresolved P0/P1 rework package remains for the project.\nAC17 Given the T4 record, when `T4-coach-gate` runs, then the named coach tests exercise the gate: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates instead of a second card; no coach card about a coach card; a systemic class opens a kata; a duplicate remedy is refused.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T4 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T4 --content docs/evidence/rework/tranche-4/rework-content-T4.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T4 Kanban coach carries **13 open packages** of the v4 standard: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T4.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 12 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-637c-72d5-bab1-36b93aeb2695.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.352065Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a2240f-637c-72d5-bab1-36b93aeb2695",
      "document_id": "01a2240f-637c-72d5-bab1-36b93aeb2695",
      "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71"
    },
    "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
    "size_bytes": 4520
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4520,
  "status": "active",
  "title": "Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.352065Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T4 record, when `T4-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T4 record, when `T4-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T4 record, when `T4-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T4 record, when `T4-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T4 record, when `T4-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T4 record, when `T4-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T4 record, when `T4-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T4 record, when `T4-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T4 record, when `T4-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T4 record, when `T4-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T4 record, when `T4-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T4 record, when `T4-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T4 record, when `T4-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T4 record, when `T4-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T4 record, when `T4-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T4 record, when `T4-rework` runs, then no unresolved P0/P1 rework package remains for the project.\nAC17 Given the T4 record, when `T4-coach-gate` runs, then the named coach tests exercise the gate: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates instead of a second card; no coach card about a coach card; a systemic class opens a kata; a duplicate remedy is refused.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T4 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T4 --content docs/evidence/rework/tranche-4/rework-content-T4.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T4 Kanban coach carries **13 open packages** of the v4 standard: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T4.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 12 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-637c-72d5-bab1-36b93aeb2695.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.352065Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a2240f-637c-72d5-bab1-36b93aeb2695",
      "document_id": "01a2240f-637c-72d5-bab1-36b93aeb2695",
      "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71"
    },
    "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
    "size_bytes": 4520
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4520,
  "status": "active",
  "title": "Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.352065Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder Map \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.\n\n## Links\n\nDerives from SPEC_V2 \u00a712's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.\n\n## Document\n\nThe map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.463855Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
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
  "updated_at": "2026-12-14T17:13:13.463855Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.\n\n## Links\n\nDerives from SPEC_V2 \u00a712's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.\n\n## Document\n\nThe map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.463855Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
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
  "updated_at": "2026-12-14T17:13:13.463855Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for T4 is the seven mandatory Phase A\u2013D artefacts on the delivery track: Stakeholder Map \u2014 T4 Kanban coach (Phase A), Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A), Requirements Catalog \u2014 T4 Kanban coach (Phase A), Solution Concept Diagram \u2014 T4 Kanban coach (Phase A) at phase a, plateau psa; Business Capability Map \u2014 T4 Kanban coach (Phase B) at phase b; Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C) at phase c; and Technology Standards Catalog \u2014 T4 Kanban coach (Phase D) at phase d. Each carries an authored body dated 2026-11-26; the owner is the programme architect under the #526 rework delegation, the reviewer is the Architecture Board, and the subject is this project's record.\n\n## Entries\n\nThe set is seven rows in the order the standard seeds them: a/matrix \u2014 Stakeholder Map \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Requirements Catalog \u2014 T4 Kanban coach (Phase A); a/diagram \u2014 Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); b/diagram \u2014 Business Capability Map \u2014 T4 Kanban coach (Phase B); c/catalog \u2014 Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); d/catalog \u2014 Technology Standards Catalog \u2014 T4 Kanban coach (Phase D). Each row carries the entries recorded in the pack's own artefact, from the stakeholder matrix through the requirement and technology catalogues; the factory re-versions the rows this index names and binds each to its instance document.\n\n## Links\n\nThe artefacts link in lifecycle order \u2014 stakeholder map to driver/goal/objective, drivers to requirements, requirements to the solution concept, solution to capability, capability to data, data to technology standards, and technology standards back to the stakeholder map as a reuse edge. Every artefact carries at least one link, so the standard's orphan rule finds no orphan in the set.\n\n## Document\n\nEach artefact's published document is its category-`architecture-artifact-instance` instance document, titled with the artefact's own title (Stakeholder Map \u2014 T4 Kanban coach (Phase A); Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); Requirements Catalog \u2014 T4 Kanban coach (Phase A); Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); Business Capability Map \u2014 T4 Kanban coach (Phase B); Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)). The factory publishes each body before binding the row, so `document_id` pins a real document from version one and the mandatory-artefact standard resolves the Document heading against them. ",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a2240f-43e7-72ac-9734-84c69149e948",
      "document_id": "01a2240f-43e7-72ac-9734-84c69149e948",
      "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74"
    },
    "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
    "size_bytes": 2779
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2779,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.254735Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for T4 is the seven mandatory Phase A\u2013D artefacts on the delivery track: Stakeholder Map \u2014 T4 Kanban coach (Phase A), Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A), Requirements Catalog \u2014 T4 Kanban coach (Phase A), Solution Concept Diagram \u2014 T4 Kanban coach (Phase A) at phase a, plateau psa; Business Capability Map \u2014 T4 Kanban coach (Phase B) at phase b; Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C) at phase c; and Technology Standards Catalog \u2014 T4 Kanban coach (Phase D) at phase d. Each carries an authored body dated 2026-11-26; the owner is the programme architect under the #526 rework delegation, the reviewer is the Architecture Board, and the subject is this project's record.\n\n## Entries\n\nThe set is seven rows in the order the standard seeds them: a/matrix \u2014 Stakeholder Map \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Requirements Catalog \u2014 T4 Kanban coach (Phase A); a/diagram \u2014 Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); b/diagram \u2014 Business Capability Map \u2014 T4 Kanban coach (Phase B); c/catalog \u2014 Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); d/catalog \u2014 Technology Standards Catalog \u2014 T4 Kanban coach (Phase D). Each row carries the entries recorded in the pack's own artefact, from the stakeholder matrix through the requirement and technology catalogues; the factory re-versions the rows this index names and binds each to its instance document.\n\n## Links\n\nThe artefacts link in lifecycle order \u2014 stakeholder map to driver/goal/objective, drivers to requirements, requirements to the solution concept, solution to capability, capability to data, data to technology standards, and technology standards back to the stakeholder map as a reuse edge. Every artefact carries at least one link, so the standard's orphan rule finds no orphan in the set.\n\n## Document\n\nEach artefact's published document is its category-`architecture-artifact-instance` instance document, titled with the artefact's own title (Stakeholder Map \u2014 T4 Kanban coach (Phase A); Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); Requirements Catalog \u2014 T4 Kanban coach (Phase A); Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); Business Capability Map \u2014 T4 Kanban coach (Phase B); Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)). The factory publishes each body before binding the row, so `document_id` pins a real document from version one and the mandatory-artefact standard resolves the Document heading against them. ",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a2240f-43e7-72ac-9734-84c69149e948",
      "document_id": "01a2240f-43e7-72ac-9734-84c69149e948",
      "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74"
    },
    "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
    "size_bytes": 2779
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2779,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.254735Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 17 criteria in the acceptance-criteria document (AC1\u2013AC17), each carried by its named gate check in `acceptance/programme/T4.toml`; the 18 `gate_checks` are the executable set, and `verify-project.py --project T4` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T4.json` at the rehearsal snapshot; `acceptance/programme/T4.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T4 Kanban coach's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-818f-7126-8e2d-1e9af30feef4.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.451760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e6d-7139-ad52-77561b882490",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a2240f-818f-7126-8e2d-1e9af30feef4",
      "document_id": "01a2240f-818f-7126-8e2d-1e9af30feef4",
      "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5"
    },
    "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
    "size_bytes": 1997
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1997,
  "status": "active",
  "title": "Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.451760Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 17 criteria in the acceptance-criteria document (AC1\u2013AC17), each carried by its named gate check in `acceptance/programme/T4.toml`; the 18 `gate_checks` are the executable set, and `verify-project.py --project T4` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T4.json` at the rehearsal snapshot; `acceptance/programme/T4.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T4 Kanban coach's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-818f-7126-8e2d-1e9af30feef4.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.451760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e6d-7139-ad52-77561b882490",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a2240f-818f-7126-8e2d-1e9af30feef4",
      "document_id": "01a2240f-818f-7126-8e2d-1e9af30feef4",
      "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5"
    },
    "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
    "size_bytes": 1997
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1997,
  "status": "active",
  "title": "Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.451760Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)\n\n## Metadata\n\nType catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-57ed-7267-ab06-1a3585f3acd8; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine standards. The database is deliberately simple: two coach tables, one partial unique index, closed text columns with CHECK backstops. The interesting guarantees are in process, not schema: the runtime cannot edit a remedy, the model cannot choose one, the effect precedes the row, and the policy row rather than a deploy controls the window, the floor and the systemic set. The gate instrument is a standard in its own right: a clause that no named test proves is a gate failure, and evidence that does not hash to the current HEAD is stale by construction.\n\n## Links\n\nDerives from SPEC_V2 \u00a76.2, \u00a76.3, \u00a79.3\u2013\u00a79.4 and \u00a712, the coach and kata modules, the store contract and grants, and the gate instrument. Realizes the Phase D standards view for the coach capability; reuses the repository's action-registry and RLS conventions.\n\n## Document\n\nThe catalog records the standards the code embodies. It does not record a successful enforcement run: the compile and test verdict belongs to CI, and at this snapshot the project acceptance record is red on the governance checks enumerated in the evidence output. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.349586Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "document_id": "01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884"
    },
    "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
    "size_bytes": 1537
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1537,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.349586Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)\n\n## Metadata\n\nType catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-57ed-7267-ab06-1a3585f3acd8; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine standards. The database is deliberately simple: two coach tables, one partial unique index, closed text columns with CHECK backstops. The interesting guarantees are in process, not schema: the runtime cannot edit a remedy, the model cannot choose one, the effect precedes the row, and the policy row rather than a deploy controls the window, the floor and the systemic set. The gate instrument is a standard in its own right: a clause that no named test proves is a gate failure, and evidence that does not hash to the current HEAD is stale by construction.\n\n## Links\n\nDerives from SPEC_V2 \u00a76.2, \u00a76.3, \u00a79.3\u2013\u00a79.4 and \u00a712, the coach and kata modules, the store contract and grants, and the gate instrument. Realizes the Phase D standards view for the coach capability; reuses the repository's action-registry and RLS conventions.\n\n## Document\n\nThe catalog records the standards the code embodies. It does not record a successful enforcement run: the compile and test verdict belongs to CI, and at this snapshot the project acceptance record is red on the governance checks enumerated in the evidence output. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.349586Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "document_id": "01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884"
    },
    "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
    "size_bytes": 1537
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1537,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:13.349586Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-c575-749c-a0c8-82c44effa477; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: eight components and six edges. The schema holds the immutable remedy and the mutable interruption; the store supplies the closed vocabularies and the transaction helpers; the actions module supplies the four coach verbs and the policy read; the kata module receives only systemic classes with a pinned instrument. The human gates are approval rows, not side channels. The tests and the gate instrument are drawn as components because the slice's acceptance is executable, not narrative.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, \u00a76.2 and \u00a76.3, the coach and kata modules, and the gate instrument. Realizes the Phase A solution concept for the coach capability; reuses the board card, the process run and the approval primitive from P0 and the failed-run provenance from T3.\n\n## Document\n\nThe diagram records the intended wiring. It makes no claim that the wiring passed at the snapshot: the gate is red in `docs/evidence/rework/T4.json`, and the test `a_duplicate_remedy_is_refused` carries the typed duplicate-remedy refusal with no recorded run of the twelve tests in the inputs.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:12.901047Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "document_id": "01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3"
    },
    "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
    "size_bytes": 1510
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:17.933120Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1510,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:17.933120Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-c575-749c-a0c8-82c44effa477; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: eight components and six edges. The schema holds the immutable remedy and the mutable interruption; the store supplies the closed vocabularies and the transaction helpers; the actions module supplies the four coach verbs and the policy read; the kata module receives only systemic classes with a pinned instrument. The human gates are approval rows, not side channels. The tests and the gate instrument are drawn as components because the slice's acceptance is executable, not narrative.\n\n## Links\n\nDerives from SPEC_V2 \u00a712, \u00a76.2 and \u00a76.3, the coach and kata modules, and the gate instrument. Realizes the Phase A solution concept for the coach capability; reuses the board card, the process run and the approval primitive from P0 and the failed-run provenance from T3.\n\n## Document\n\nThe diagram records the intended wiring. It makes no claim that the wiring passed at the snapshot: the gate is red in `docs/evidence/rework/T4.json`, and the test `a_duplicate_remedy_is_refused` carries the typed duplicate-remedy refusal with no recorded run of the twelve tests in the inputs.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:12.901047Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "document_id": "01a2240e-8ff4-72cc-a062-7e2a52eeb04e",
      "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3"
    },
    "sha256": "0f3335b723221d4d0c6b6768ebdbba0ba51a8a257c563d7daf2d9c6c2ca60ee3",
    "size_bytes": 1510
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:17.933120Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1510,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:17.933120Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Closure review \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)\n\n## Outcome vs acceptance\n\nT19's acceptance gate in acceptance/programme/T19.toml is the meeting-as-card-plus-typed-record contract: one approval per deciding item, one typed position per qualifying seat, per-seat approval_decision rows with via='meeting', the stricter-wins arithmetic including quorum, required departments, dual control, evidence and the P4 conflict exclusion, inquorate deferral, no close without an outcome, and no transcript or chat treated as a decision. The snapshot records the project as built and closed, both linked issues CLOSED, the seven Phase A\u2013D artefacts approved, two live contracts and two conformant contract reviews; it holds no rework-time execution of the gate, so this review records acceptance as delivered on the record's evidence and does not claim a fresh pass.\n\n## Evidence\n\nThe evidence at the snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 status closed with measured_status built; issues #605 and #606 CLOSED; artefacts 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, 01a20cde-0f97-7f74-afd8-7cd74e0990e3, 01a20cde-371c-7d85-ae2d-780453958bef, 01a20cde-5f86-7720-9a16-36a964ef255d, 01a20cde-86d7-7257-a45e-b4731ab423a4, 01a20cde-adbf-7626-9b2b-58faf7164755 and 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7 approved; contracts 01a20ce0-5183-776c-84bd-327f2301b19b and 01a20cea-91bb-77f4-a880-044c90bb5f0e live, with reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d conformant; tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; outputs published, including project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd and evidence 01a20ca8-1595-71e2-9398-21bbd70ed089.\n\n## Open items\n\nNo open P0 or P1 item is visible in the captured issue list: #605 and #606 are both CLOSED and the facts carry no unresolved rework package for T19. The eight meetings suites and meetings.spec.ts must still be run at a future rework head if a verdict above consistent is wanted, and the /meetings console, the T18 UI shell and the T9 governance_body and T10 programme_cadence bindings remain follow-up integration units owned by the programme, not conditions of this close.\n\n## Decision\n\nClose T19. The retrospective re-close is dated 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: the project row already reads status closed, both linked issues are CLOSED, and the governance record \u2014 charter, Statement of Architecture Work, seven A\u2013D artefacts, delivery contract, WBS deliverable and this review \u2014 is authored and consistent with the snapshot. The verdict is consistent rather than compliant because no acceptance run is recorded at rework time; that limit is stated, not waived, and it does not block the close.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.225372Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d67-754d-89bb-2135889585a5",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "document_id": "01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400"
    },
    "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
    "size_bytes": 2797
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:13:18.386133Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2797,
  "status": "active",
  "title": "Closure review \u2014 T19 (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.386133Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Closure review \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-24)\n\n## Outcome vs acceptance\n\nT19's acceptance gate in acceptance/programme/T19.toml is the meeting-as-card-plus-typed-record contract: one approval per deciding item, one typed position per qualifying seat, per-seat approval_decision rows with via='meeting', the stricter-wins arithmetic including quorum, required departments, dual control, evidence and the P4 conflict exclusion, inquorate deferral, no close without an outcome, and no transcript or chat treated as a decision. The snapshot records the project as built and closed, both linked issues CLOSED, the seven Phase A\u2013D artefacts approved, two live contracts and two conformant contract reviews; it holds no rework-time execution of the gate, so this review records acceptance as delivered on the record's evidence and does not claim a fresh pass.\n\n## Evidence\n\nThe evidence at the snapshot: project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 status closed with measured_status built; issues #605 and #606 CLOSED; artefacts 01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, 01a20cde-0f97-7f74-afd8-7cd74e0990e3, 01a20cde-371c-7d85-ae2d-780453958bef, 01a20cde-5f86-7720-9a16-36a964ef255d, 01a20cde-86d7-7257-a45e-b4731ab423a4, 01a20cde-adbf-7626-9b2b-58faf7164755 and 01a20cde-d6bd-7cfe-88ad-42a1e6db30a7 approved; contracts 01a20ce0-5183-776c-84bd-327f2301b19b and 01a20cea-91bb-77f4-a880-044c90bb5f0e live, with reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d conformant; tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb; outputs published, including project-brief 01a20ca7-d162-7674-a022-cf2dff7b6cbd and evidence 01a20ca8-1595-71e2-9398-21bbd70ed089.\n\n## Open items\n\nNo open P0 or P1 item is visible in the captured issue list: #605 and #606 are both CLOSED and the facts carry no unresolved rework package for T19. The eight meetings suites and meetings.spec.ts must still be run at a future rework head if a verdict above consistent is wanted, and the /meetings console, the T18 UI shell and the T9 governance_body and T10 programme_cadence bindings remain follow-up integration units owned by the programme, not conditions of this close.\n\n## Decision\n\nClose T19. The retrospective re-close is dated 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: the project row already reads status closed, both linked issues are CLOSED, and the governance record \u2014 charter, Statement of Architecture Work, seven A\u2013D artefacts, delivery contract, WBS deliverable and this review \u2014 is authored and consistent with the snapshot. The verdict is consistent rather than compliant because no acceptance run is recorded at rework time; that limit is stated, not waived, and it does not block the close.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.225372Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d67-754d-89bb-2135889585a5",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "document_id": "01a22409-8ae3-71c5-be18-b041a4bea6e5",
      "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400"
    },
    "sha256": "b7eb638e3d435af98a06c14b993f99d9cec685557fe7b8cfb10567bbcd7a8400",
    "size_bytes": 2797
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:13:18.386133Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2797,
  "status": "active",
  "title": "Closure review \u2014 T19 (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.386133Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T4's content pack, `acceptance/programme/T4.toml` and T4's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T4.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 13 live v4 packages that name T4 Kanban coach: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T4.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 9, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 18 checks of `verify-project.py --project T4`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254196Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a2240f-72a2-77a9-9525-b4ada94127bc",
      "document_id": "01a2240f-72a2-77a9-9525-b4ada94127bc",
      "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3"
    },
    "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
    "size_bytes": 2892
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.596840Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2892,
  "status": "active",
  "title": "Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.596840Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T4's content pack, `acceptance/programme/T4.toml` and T4's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T4.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 13 live v4 packages that name T4 Kanban coach: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T4.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 9, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 18 checks of `verify-project.py --project T4`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254196Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a2240f-72a2-77a9-9525-b4ada94127bc",
      "document_id": "01a2240f-72a2-77a9-9525-b4ada94127bc",
      "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3"
    },
    "sha256": "148dd55a0b4ce3f0beff98d26f4a94cc01e836480b5c6ae52ba87ed726c12eb3",
    "size_bytes": 2892
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.596840Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2892,
  "status": "active",
  "title": "Definition of ready \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.596840Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 17 criteria in the acceptance-criteria document (AC1\u2013AC17), each carried by its named gate check in `acceptance/programme/T4.toml`; the 18 `gate_checks` are the executable set, and `verify-project.py --project T4` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T4.json` at the rehearsal snapshot; `acceptance/programme/T4.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T4 Kanban coach's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-818f-7126-8e2d-1e9af30feef4.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.451760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e6d-7139-ad52-77561b882490",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a2240f-818f-7126-8e2d-1e9af30feef4",
      "document_id": "01a2240f-818f-7126-8e2d-1e9af30feef4",
      "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5"
    },
    "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
    "size_bytes": 1997
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.596836Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1997,
  "status": "active",
  "title": "Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.596836Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 17 criteria in the acceptance-criteria document (AC1\u2013AC17), each carried by its named gate check in `acceptance/programme/T4.toml`; the 18 `gate_checks` are the executable set, and `verify-project.py --project T4` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T4.json` at the rehearsal snapshot; `acceptance/programme/T4.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T4 Kanban coach's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-818f-7126-8e2d-1e9af30feef4.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.451760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e6d-7139-ad52-77561b882490",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a2240f-818f-7126-8e2d-1e9af30feef4",
      "document_id": "01a2240f-818f-7126-8e2d-1e9af30feef4",
      "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5"
    },
    "sha256": "c8f964c35994916720091c083a9e8e5ad88aa2a7ceb1fbb4359752b4202d04c5",
    "size_bytes": 1997
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.596836Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1997,
  "status": "active",
  "title": "Definition of done \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.596836Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for T4 is the seven mandatory Phase A\u2013D artefacts on the delivery track: Stakeholder Map \u2014 T4 Kanban coach (Phase A), Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A), Requirements Catalog \u2014 T4 Kanban coach (Phase A), Solution Concept Diagram \u2014 T4 Kanban coach (Phase A) at phase a, plateau psa; Business Capability Map \u2014 T4 Kanban coach (Phase B) at phase b; Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C) at phase c; and Technology Standards Catalog \u2014 T4 Kanban coach (Phase D) at phase d. Each carries an authored body dated 2026-11-26; the owner is the programme architect under the #526 rework delegation, the reviewer is the Architecture Board, and the subject is this project's record.\n\n## Entries\n\nThe set is seven rows in the order the standard seeds them: a/matrix \u2014 Stakeholder Map \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Requirements Catalog \u2014 T4 Kanban coach (Phase A); a/diagram \u2014 Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); b/diagram \u2014 Business Capability Map \u2014 T4 Kanban coach (Phase B); c/catalog \u2014 Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); d/catalog \u2014 Technology Standards Catalog \u2014 T4 Kanban coach (Phase D). Each row carries the entries recorded in the pack's own artefact, from the stakeholder matrix through the requirement and technology catalogues; the factory re-versions the rows this index names and binds each to its instance document.\n\n## Links\n\nThe artefacts link in lifecycle order \u2014 stakeholder map to driver/goal/objective, drivers to requirements, requirements to the solution concept, solution to capability, capability to data, data to technology standards, and technology standards back to the stakeholder map as a reuse edge. Every artefact carries at least one link, so the standard's orphan rule finds no orphan in the set.\n\n## Document\n\nEach artefact's published document is its category-`architecture-artifact-instance` instance document, titled with the artefact's own title (Stakeholder Map \u2014 T4 Kanban coach (Phase A); Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); Requirements Catalog \u2014 T4 Kanban coach (Phase A); Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); Business Capability Map \u2014 T4 Kanban coach (Phase B); Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)). The factory publishes each body before binding the row, so `document_id` pins a real document from version one and the mandatory-artefact standard resolves the Document heading against them. ",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a2240f-43e7-72ac-9734-84c69149e948",
      "document_id": "01a2240f-43e7-72ac-9734-84c69149e948",
      "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74"
    },
    "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
    "size_bytes": 2779
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.584776Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2779,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.584776Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for T4 is the seven mandatory Phase A\u2013D artefacts on the delivery track: Stakeholder Map \u2014 T4 Kanban coach (Phase A), Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A), Requirements Catalog \u2014 T4 Kanban coach (Phase A), Solution Concept Diagram \u2014 T4 Kanban coach (Phase A) at phase a, plateau psa; Business Capability Map \u2014 T4 Kanban coach (Phase B) at phase b; Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C) at phase c; and Technology Standards Catalog \u2014 T4 Kanban coach (Phase D) at phase d. Each carries an authored body dated 2026-11-26; the owner is the programme architect under the #526 rework delegation, the reviewer is the Architecture Board, and the subject is this project's record.\n\n## Entries\n\nThe set is seven rows in the order the standard seeds them: a/matrix \u2014 Stakeholder Map \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); a/catalog \u2014 Requirements Catalog \u2014 T4 Kanban coach (Phase A); a/diagram \u2014 Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); b/diagram \u2014 Business Capability Map \u2014 T4 Kanban coach (Phase B); c/catalog \u2014 Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); d/catalog \u2014 Technology Standards Catalog \u2014 T4 Kanban coach (Phase D). Each row carries the entries recorded in the pack's own artefact, from the stakeholder matrix through the requirement and technology catalogues; the factory re-versions the rows this index names and binds each to its instance document.\n\n## Links\n\nThe artefacts link in lifecycle order \u2014 stakeholder map to driver/goal/objective, drivers to requirements, requirements to the solution concept, solution to capability, capability to data, data to technology standards, and technology standards back to the stakeholder map as a reuse edge. Every artefact carries at least one link, so the standard's orphan rule finds no orphan in the set.\n\n## Document\n\nEach artefact's published document is its category-`architecture-artifact-instance` instance document, titled with the artefact's own title (Stakeholder Map \u2014 T4 Kanban coach (Phase A); Driver/Goal/Objective Catalog \u2014 T4 Kanban coach (Phase A); Requirements Catalog \u2014 T4 Kanban coach (Phase A); Solution Concept Diagram \u2014 T4 Kanban coach (Phase A); Business Capability Map \u2014 T4 Kanban coach (Phase B); Data Entity/Data Component Catalog \u2014 T4 Kanban coach (Phase C); Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)). The factory publishes each body before binding the row, so `document_id` pins a real document from version one and the mandatory-artefact standard resolves the Document heading against them. ",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.254735Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a2240f-43e7-72ac-9734-84c69149e948",
      "document_id": "01a2240f-43e7-72ac-9734-84c69149e948",
      "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74"
    },
    "sha256": "659bf68da777bda946407dc83cf2a8b19f3bca4edd707ef07c4f99338b9f7a74",
    "size_bytes": 2779
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.584776Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2779,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 T4 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.584776Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation and the exit criteria that name T4 (engagement: decide); SRO \u2014 accountable for the coach capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) \u2014 owns the coach slice, the Phase A\u2013D set and this retrospective pack (engagement: responsible); Architecture Board (conveyor-architecture-board) \u2014 approves the seven artefacts and the delivery contract (engagement: approve); conveyor-approver \u2014 recorded the live Phase-G review 01a2028e-a1be-779d-a762-8d118fc2ec0b at level non_conformant (engagement: review). The live row is `closed` at version 12; the instrument each story is proved through is `acceptance/programme/T4.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one coach card per interruption carrying one triage, removing the driver: an interruption is opaque to the board.\n- As the SRO, I want a closed remedy set selected by the computed step, removing the driver: a model that chooses remedies is unbound.\n- As the Programme architect (conveyor-e2e), I want a per-signature window with escalation, removing the driver: repeating faults flood the board.\n- As the Architecture Board (conveyor-architecture-board), I want a depth cap that settles at one card, removing the driver: coach runs can recurse.\n- As the conveyor-approver, I want one measured kata per systemic class, removing the driver: systemic faults recur without learning.\n- As the Board users, I want an append-only remedy record, removing the driver: remedy history is editable.\n- As the Runtime operators, I want a retrospective that records rather than hides, removing the driver: the governance record is red at the snapshot.\n\n## Scenarios\n\nS1 R1 one interruption produces exactly one coach card, one triage and at most one remedy \u2014 acceptance: an_interruption_yields_one_coach_card_one_triage_and_one_remedy; the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy.\nS2 R2 both class vocabularies are closed and a foreign term is refused before any write \u2014 acceptance: a_duplicate_remedy_is_refused; the closed-set validation in crates/actions/src/coach.rs.\nS3 R3 a repeat signature inside its window escalates instead of opening a second card \u2014 acceptance: a_repeat_signature_escalates_instead_of_a_second_card.\nS4 R4 an escalated signature is never retried \u2014 acceptance: an_escalated_signature_is_not_retried.\nS5 R5 no coach card about a coach card (the depth cap) \u2014 acceptance: a_failed_coach_run_never_opens_a_coach_card; a_nested_coach_run_is_refused; a_coach_card_cannot_be_created_through_the_public_path; the_coach_chain_settles_at_one_card.\nS6 R6 a systemic class opens one measured kata; without a pinned instrument it escalates; a transient class opens none \u2014 acceptance: a_systemic_class_opens_one_measured_kata; a_systemic_class_without_a_pinned_instrument_escalates; a_transient_class_opens_no_kata.\nS7 R7 the remedy is applied before it is recorded, in one transaction \u2014 acceptance: the remedy path in crates/actions/src/coach.rs; a_duplicate_remedy_is_refused.\nS8 R8 below the confidence floor the coach asks instead of acting \u2014 acceptance: policy_tx and remedy_for in crates/actions/src/coach.rs; DEFAULT_CONFIDENCE_FLOOR.\nS9 R9 the gate is executable and its evidence is sha-bound \u2014 acceptance: --self-test asserts every clause and test is mapped; --run writes the evidence; --check validates it against HEAD.\nS10 R10 remedy history cannot be edited by the runtime \u2014 acceptance: the grants in scripts/grants-runtime.sql and the store contract in crates/store/src/coach.rs.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T4 --snapshot <snap>/data` runs the 18 gate checks; `docs/evidence/rework/T4.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T4`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-541c-7552-a127-8749f4b53b19.html`.\n\n## Notes\n\n- Scope: the stories of T4 \u2014 Kanban coach; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.354408Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a2240f-541c-7552-a127-8749f4b53b19",
      "document_id": "01a2240f-541c-7552-a127-8749f4b53b19",
      "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83"
    },
    "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
    "size_bytes": 5135
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.673901Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5135,
  "status": "active",
  "title": "User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.673901Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation and the exit criteria that name T4 (engagement: decide); SRO \u2014 accountable for the coach capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) \u2014 owns the coach slice, the Phase A\u2013D set and this retrospective pack (engagement: responsible); Architecture Board (conveyor-architecture-board) \u2014 approves the seven artefacts and the delivery contract (engagement: approve); conveyor-approver \u2014 recorded the live Phase-G review 01a2028e-a1be-779d-a762-8d118fc2ec0b at level non_conformant (engagement: review). The live row is `closed` at version 12; the instrument each story is proved through is `acceptance/programme/T4.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one coach card per interruption carrying one triage, removing the driver: an interruption is opaque to the board.\n- As the SRO, I want a closed remedy set selected by the computed step, removing the driver: a model that chooses remedies is unbound.\n- As the Programme architect (conveyor-e2e), I want a per-signature window with escalation, removing the driver: repeating faults flood the board.\n- As the Architecture Board (conveyor-architecture-board), I want a depth cap that settles at one card, removing the driver: coach runs can recurse.\n- As the conveyor-approver, I want one measured kata per systemic class, removing the driver: systemic faults recur without learning.\n- As the Board users, I want an append-only remedy record, removing the driver: remedy history is editable.\n- As the Runtime operators, I want a retrospective that records rather than hides, removing the driver: the governance record is red at the snapshot.\n\n## Scenarios\n\nS1 R1 one interruption produces exactly one coach card, one triage and at most one remedy \u2014 acceptance: an_interruption_yields_one_coach_card_one_triage_and_one_remedy; the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy.\nS2 R2 both class vocabularies are closed and a foreign term is refused before any write \u2014 acceptance: a_duplicate_remedy_is_refused; the closed-set validation in crates/actions/src/coach.rs.\nS3 R3 a repeat signature inside its window escalates instead of opening a second card \u2014 acceptance: a_repeat_signature_escalates_instead_of_a_second_card.\nS4 R4 an escalated signature is never retried \u2014 acceptance: an_escalated_signature_is_not_retried.\nS5 R5 no coach card about a coach card (the depth cap) \u2014 acceptance: a_failed_coach_run_never_opens_a_coach_card; a_nested_coach_run_is_refused; a_coach_card_cannot_be_created_through_the_public_path; the_coach_chain_settles_at_one_card.\nS6 R6 a systemic class opens one measured kata; without a pinned instrument it escalates; a transient class opens none \u2014 acceptance: a_systemic_class_opens_one_measured_kata; a_systemic_class_without_a_pinned_instrument_escalates; a_transient_class_opens_no_kata.\nS7 R7 the remedy is applied before it is recorded, in one transaction \u2014 acceptance: the remedy path in crates/actions/src/coach.rs; a_duplicate_remedy_is_refused.\nS8 R8 below the confidence floor the coach asks instead of acting \u2014 acceptance: policy_tx and remedy_for in crates/actions/src/coach.rs; DEFAULT_CONFIDENCE_FLOOR.\nS9 R9 the gate is executable and its evidence is sha-bound \u2014 acceptance: --self-test asserts every clause and test is mapped; --run writes the evidence; --check validates it against HEAD.\nS10 R10 remedy history cannot be edited by the runtime \u2014 acceptance: the grants in scripts/grants-runtime.sql and the store contract in crates/store/src/coach.rs.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T4 --snapshot <snap>/data` runs the 18 gate checks; `docs/evidence/rework/T4.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T4`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-541c-7552-a127-8749f4b53b19.html`.\n\n## Notes\n\n- Scope: the stories of T4 \u2014 Kanban coach; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.354408Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a2240f-541c-7552-a127-8749f4b53b19",
      "document_id": "01a2240f-541c-7552-a127-8749f4b53b19",
      "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83"
    },
    "sha256": "31768463827795b778247291dc879f661aa3f2911089c41d61ef84b3b86d9f83",
    "size_bytes": 5135
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.673901Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5135,
  "status": "active",
  "title": "User stories \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.673901Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T4 record, when `T4-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T4 record, when `T4-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T4 record, when `T4-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T4 record, when `T4-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T4 record, when `T4-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T4 record, when `T4-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T4 record, when `T4-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T4 record, when `T4-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T4 record, when `T4-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T4 record, when `T4-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T4 record, when `T4-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T4 record, when `T4-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T4 record, when `T4-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T4 record, when `T4-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T4 record, when `T4-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T4 record, when `T4-rework` runs, then no unresolved P0/P1 rework package remains for the project.\nAC17 Given the T4 record, when `T4-coach-gate` runs, then the named coach tests exercise the gate: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates instead of a second card; no coach card about a coach card; a systemic class opens a kata; a duplicate remedy is refused.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T4 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T4 --content docs/evidence/rework/tranche-4/rework-content-T4.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T4 Kanban coach carries **13 open packages** of the v4 standard: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T4.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 12 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-637c-72d5-bab1-36b93aeb2695.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.352065Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a2240f-637c-72d5-bab1-36b93aeb2695",
      "document_id": "01a2240f-637c-72d5-bab1-36b93aeb2695",
      "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71"
    },
    "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
    "size_bytes": 4520
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.738815Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4520,
  "status": "active",
  "title": "Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.738815Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T4 record, when `T4-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T4 record, when `T4-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T4 record, when `T4-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T4 record, when `T4-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T4 record, when `T4-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T4 record, when `T4-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T4 record, when `T4-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T4 record, when `T4-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T4 record, when `T4-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T4 record, when `T4-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T4 record, when `T4-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T4 record, when `T4-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T4 record, when `T4-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T4 record, when `T4-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T4 record, when `T4-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T4 record, when `T4-rework` runs, then no unresolved P0/P1 rework package remains for the project.\nAC17 Given the T4 record, when `T4-coach-gate` runs, then the named coach tests exercise the gate: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates instead of a second card; no coach card about a coach card; a systemic class opens a kata; a duplicate remedy is refused.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T4 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T4 --content docs/evidence/rework/tranche-4/rework-content-T4.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T4 Kanban coach carries **13 open packages** of the v4 standard: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T4.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 12 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #75 \u2014 T4 \u2014 Kanban coach\n  - #179 \u2014 engine: err.card must not coach a coach \u2014 cap the recursion and skip closed projects\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1339 \u2014 record: S05 \u2014 the 2 open rework packages as one project work package\n  - #1343 \u2014 record: T18 \u2014 the 2 open rework packages as one project work package\n- This document's published page: `docs/design/docs/output-01a2240f-637c-72d5-bab1-36b93aeb2695.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.352065Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a2240f-637c-72d5-bab1-36b93aeb2695",
      "document_id": "01a2240f-637c-72d5-bab1-36b93aeb2695",
      "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71"
    },
    "sha256": "eb133d4a5b20e3c142dbb863279e8839d693b440cacae056da5dda2ed18d0a71",
    "size_bytes": 4520
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.738815Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4520,
  "status": "active",
  "title": "Acceptance criteria \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.738815Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)\n\n## Metadata\n\nType catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-57ed-7267-ab06-1a3585f3acd8; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine standards. The database is deliberately simple: two coach tables, one partial unique index, closed text columns with CHECK backstops. The interesting guarantees are in process, not schema: the runtime cannot edit a remedy, the model cannot choose one, the effect precedes the row, and the policy row rather than a deploy controls the window, the floor and the systemic set. The gate instrument is a standard in its own right: a clause that no named test proves is a gate failure, and evidence that does not hash to the current HEAD is stale by construction.\n\n## Links\n\nDerives from SPEC_V2 \u00a76.2, \u00a76.3, \u00a79.3\u2013\u00a79.4 and \u00a712, the coach and kata modules, the store contract and grants, and the gate instrument. Realizes the Phase D standards view for the coach capability; reuses the repository's action-registry and RLS conventions.\n\n## Document\n\nThe catalog records the standards the code embodies. It does not record a successful enforcement run: the compile and test verdict belongs to CI, and at this snapshot the project acceptance record is red on the governance checks enumerated in the evidence output. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.349586Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "document_id": "01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884"
    },
    "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
    "size_bytes": 1537
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.615944Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1537,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.615944Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)\n\n## Metadata\n\nType catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-57ed-7267-ab06-1a3585f3acd8; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine standards. The database is deliberately simple: two coach tables, one partial unique index, closed text columns with CHECK backstops. The interesting guarantees are in process, not schema: the runtime cannot edit a remedy, the model cannot choose one, the effect precedes the row, and the policy row rather than a deploy controls the window, the floor and the systemic set. The gate instrument is a standard in its own right: a clause that no named test proves is a gate failure, and evidence that does not hash to the current HEAD is stale by construction.\n\n## Links\n\nDerives from SPEC_V2 \u00a76.2, \u00a76.3, \u00a79.3\u2013\u00a79.4 and \u00a712, the coach and kata modules, the store contract and grants, and the gate instrument. Realizes the Phase D standards view for the coach capability; reuses the repository's action-registry and RLS conventions.\n\n## Document\n\nThe catalog records the standards the code embodies. It does not record a successful enforcement run: the compile and test verdict belongs to CI, and at this snapshot the project acceptance record is red on the governance checks enumerated in the evidence output. ",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.349586Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "document_id": "01a2240e-ecc9-75e4-bd39-cac99994b76b",
      "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884"
    },
    "sha256": "64969ef3de8d0d07e8a2f3e307ad6fe00c23366c63de185fdcd58deb35f7b884",
    "size_bytes": 1537
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:18.615944Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1537,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T4 Kanban coach (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.615944Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder Map \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.\n\n## Links\n\nDerives from SPEC_V2 \u00a712's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.\n\n## Document\n\nThe map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.463855Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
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
  "publish_requested_at": "2026-12-14T17:13:18.750589Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1705,
  "status": "active",
  "title": "Stakeholder Map \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.750589Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T4 Kanban coach (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.\n\n## Links\n\nDerives from SPEC_V2 \u00a712's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.\n\n## Document\n\nThe map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "228c6166cb8fac1222d8d4e06bdd594fa94bd26892fd983f682252aab7c5fb1b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.463855Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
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
  "publish_requested_at": "2026-12-14T17:13:18.750589Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1705,
  "status": "active",
  "title": "Stakeholder Map \u2014 T4 Kanban coach (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.750589Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T19's content pack, `acceptance/programme/T19.toml` and T19's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T19.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 15 live v4 packages that name T19 Decision forums (meetings): std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T19.toml`; the work is the 15 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T19`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT19 depends on T1, T2 and T3 for the typed primitives the meeting references \u2014 the approval and its decision rows, the card, the governed asset and the dependency edge \u2014 and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.247145Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "document_id": "01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756"
    },
    "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
    "size_bytes": 3050
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:13:18.763596Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3050,
  "status": "active",
  "title": "Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.763596Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T19's content pack, `acceptance/programme/T19.toml` and T19's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T19.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 15 live v4 packages that name T19 Decision forums (meetings): std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T19.toml`; the work is the 15 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 13, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T19`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\nT19 depends on T1, T2 and T3 for the typed primitives the meeting references \u2014 the approval and its decision rows, the card, the governed asset and the dependency edge \u2014 and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:13.247145Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "document_id": "01a22408-824e-70b3-ba32-93b2d6ff3b66",
      "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756"
    },
    "sha256": "556605130336c8fc396369ce19140328076094dbc82625e372105354010cd756",
    "size_bytes": 3050
  },
  "parent_document_id": null,
  "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
  "publish_requested_at": "2026-12-14T17:13:18.763596Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3050,
  "status": "active",
  "title": "Definition of ready \u2014 T19 Decision forums (meetings) (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:18.763596Z",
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
  "created_at": "2026-12-14T17:13:23.246343Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-8ff4-72cc-a062-7e2a52eeb04e as a new version with the same body (sha256 0f3335b72322), then publish 01a2758b-4c1e-7084-901f-ebd97177aa2d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7514-7f46-ad6e-3760909ad800",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.246343Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-8ff4-72cc-a062-7e2a52eeb04e as a new version with the same body (sha256 0f3335b72322), then publish 01a2758b-4c1e-7084-901f-ebd97177aa2d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7514-7f46-ad6e-3760909ad800",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4c1e-7084-901f-ebd97177aa2d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4c1e-7084-901f-ebd97177aa2d",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.379787Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a2240f-72a2-77a9-9525-b4ada94127bc as a new version with the same body (sha256 148dd55a0b4c), then publish 01a2758b-4d9f-7128-9993-7d74a7d5fc62 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-759e-7359-a561-5227727e7bd3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.379787Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a2240f-72a2-77a9-9525-b4ada94127bc as a new version with the same body (sha256 148dd55a0b4c), then publish 01a2758b-4d9f-7128-9993-7d74a7d5fc62 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-759e-7359-a561-5227727e7bd3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d9f-7128-9993-7d74a7d5fc62",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d9f-7128-9993-7d74a7d5fc62",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.374793Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a22409-8ae3-71c5-be18-b041a4bea6e5 as a new version with the same body (sha256 b7eb638e3d43), then publish 01a2758b-4d67-754d-89bb-2135889585a5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-759c-73d0-b538-9795802a9cff",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d67-754d-89bb-2135889585a5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d67-754d-89bb-2135889585a5",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.374793Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a22409-8ae3-71c5-be18-b041a4bea6e5 as a new version with the same body (sha256 b7eb638e3d43), then publish 01a2758b-4d67-754d-89bb-2135889585a5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-759c-73d0-b538-9795802a9cff",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d67-754d-89bb-2135889585a5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d67-754d-89bb-2135889585a5",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.598210Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a2240f-818f-7126-8e2d-1e9af30feef4 as a new version with the same body (sha256 c8f964c35994), then publish 01a2758b-4e6d-7139-ad52-77561b882490 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-767a-78ea-a683-48ab8cfde59b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4e6d-7139-ad52-77561b882490",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4e6d-7139-ad52-77561b882490",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.598210Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a2240f-818f-7126-8e2d-1e9af30feef4 as a new version with the same body (sha256 c8f964c35994), then publish 01a2758b-4e6d-7139-ad52-77561b882490 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-767a-78ea-a683-48ab8cfde59b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4e6d-7139-ad52-77561b882490",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4e6d-7139-ad52-77561b882490",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.922181Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a2240f-43e7-72ac-9734-84c69149e948 as a new version with the same body (sha256 659bf68da777), then publish 01a2758b-4da0-76bc-b671-ceb879069fb2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7810-79c8-8d23-f7d7e366ba4b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4da0-76bc-b671-ceb879069fb2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.922181Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a2240f-43e7-72ac-9734-84c69149e948 as a new version with the same body (sha256 659bf68da777), then publish 01a2758b-4da0-76bc-b671-ceb879069fb2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7810-79c8-8d23-f7d7e366ba4b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4da0-76bc-b671-ceb879069fb2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4da0-76bc-b671-ceb879069fb2",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.939714Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-345c-7065-97a7-734163512339 as a new version with the same body (sha256 228c6166cb8f), then publish 01a2758b-4e8e-77e4-a210-f7d0923aa038 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7827-7735-bf32-f33ab1e40fa4",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4e8e-77e4-a210-f7d0923aa038",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.939714Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-345c-7065-97a7-734163512339 as a new version with the same body (sha256 228c6166cb8f), then publish 01a2758b-4e8e-77e4-a210-f7d0923aa038 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7827-7735-bf32-f33ab1e40fa4",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4e8e-77e4-a210-f7d0923aa038",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4e8e-77e4-a210-f7d0923aa038",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.834756Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a2240f-541c-7552-a127-8749f4b53b19 as a new version with the same body (sha256 317684638277), then publish 01a2758b-4deb-70df-9dee-e9249d35af78 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-77b9-7280-8bfa-d1dc23d45367",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4deb-70df-9dee-e9249d35af78",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.834756Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a2240f-541c-7552-a127-8749f4b53b19 as a new version with the same body (sha256 317684638277), then publish 01a2758b-4deb-70df-9dee-e9249d35af78 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-77b9-7280-8bfa-d1dc23d45367",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4deb-70df-9dee-e9249d35af78",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4deb-70df-9dee-e9249d35af78",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.967426Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a2240f-637c-72d5-bab1-36b93aeb2695 as a new version with the same body (sha256 eb133d4a5b20), then publish 01a2758b-4dec-735f-a60a-86aee9d344e4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7826-7fff-af95-f957022baa07",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4dec-735f-a60a-86aee9d344e4",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.967426Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a2240f-637c-72d5-bab1-36b93aeb2695 as a new version with the same body (sha256 eb133d4a5b20), then publish 01a2758b-4dec-735f-a60a-86aee9d344e4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7826-7fff-af95-f957022baa07",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4dec-735f-a60a-86aee9d344e4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4dec-735f-a60a-86aee9d344e4",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.939244Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a22408-824e-70b3-ba32-93b2d6ff3b66 as a new version with the same body (sha256 556605130336), then publish 01a2758b-4d9f-707d-a47f-493112b740e2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7828-7b49-a8a9-ec3f6699e31a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d9f-707d-a47f-493112b740e2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.939244Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a22408-824e-70b3-ba32-93b2d6ff3b66 as a new version with the same body (sha256 556605130336), then publish 01a2758b-4d9f-707d-a47f-493112b740e2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-7828-7b49-a8a9-ec3f6699e31a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4d9f-707d-a47f-493112b740e2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4d9f-707d-a47f-493112b740e2",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.864191Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-ecc9-75e4-bd39-cac99994b76b as a new version with the same body (sha256 64969ef3de8d), then publish 01a2758b-4dec-75ff-9f00-5725a546a4b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-77a2-7e1a-913b-abbfbaa9d8d7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:23.864191Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2240e-ecc9-75e4-bd39-cac99994b76b as a new version with the same body (sha256 64969ef3de8d), then publish 01a2758b-4dec-75ff-9f00-5725a546a4b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-77a2-7e1a-913b-abbfbaa9d8d7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-4dec-75ff-9f00-5725a546a4b5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-4dec-75ff-9f00-5725a546a4b5",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Assignment\n\nRework T4 by the reconstituted TOGAF/MSP lifecycle: author the charter, this Statement of Architecture Work, the seven mandatory Phase A\u2013D artefacts, the delivery contract, the WBS deliverable and the Phase-G review, and publish the project-brief and evidence outputs that SPEC_V2 \u00a712's kanban coach owes. The work records the non-conformant review inherited from the facts, leaves the project active, and claims no closure.\n\n## Scope\n\nThe coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the pack; the Architecture Board (conveyor-architecture-board) approves the Phase A\u2013D set; conveyor-approver records the Phase-G review. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`, approves the contracts and took the scope baseline `01a2028d-e17b-793d-9ea2-fe4f7f8e2b72` on 2026-11-22T09:19:40Z.\n\n## Acceptance criteria\n\nSPEC_V2 \u00a712's four clauses, each bound to named tests by `scripts/check-t4-coach-gate.py`: (1) an injected failure yields exactly one coach card and one remedy \u2014 `an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`, `a_duplicate_remedy_is_refused`; (2) a repeat signature escalates \u2014 `a_repeat_signature_escalates_instead_of_a_second_card`, `an_escalated_signature_is_not_retried`; (3) no coach card about a coach card \u2014 `a_failed_coach_run_never_opens_a_coach_card`, `a_nested_coach_run_is_refused`, `a_coach_card_cannot_be_created_through_the_public_path`, `the_coach_chain_settles_at_one_card`; (4) a systemic class opens a kata \u2014 `a_systemic_class_opens_one_measured_kata`, `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`. The acceptance instrument is `acceptance/programme/T4.toml`; the snapshot records no green run of these clauses, so this statement does not record acceptance.\n\n## Contract\n\nThe delivery contract for T4 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level o\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.359896Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2240f-bfe2-72d8-b508-0062a31711c6",
      "document_id": "01a2240f-bfe2-72d8-b508-0062a31711c6",
      "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b"
    },
    "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
    "size_bytes": 3268
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3268,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.359896Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Assignment\n\nRework T4 by the reconstituted TOGAF/MSP lifecycle: author the charter, this Statement of Architecture Work, the seven mandatory Phase A\u2013D artefacts, the delivery contract, the WBS deliverable and the Phase-G review, and publish the project-brief and evidence outputs that SPEC_V2 \u00a712's kanban coach owes. The work records the non-conformant review inherited from the facts, leaves the project active, and claims no closure.\n\n## Scope\n\nThe coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the pack; the Architecture Board (conveyor-architecture-board) approves the Phase A\u2013D set; conveyor-approver records the Phase-G review. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`, approves the contracts and took the scope baseline `01a2028d-e17b-793d-9ea2-fe4f7f8e2b72` on 2026-11-22T09:19:40Z.\n\n## Acceptance criteria\n\nSPEC_V2 \u00a712's four clauses, each bound to named tests by `scripts/check-t4-coach-gate.py`: (1) an injected failure yields exactly one coach card and one remedy \u2014 `an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`, `a_duplicate_remedy_is_refused`; (2) a repeat signature escalates \u2014 `a_repeat_signature_escalates_instead_of_a_second_card`, `an_escalated_signature_is_not_retried`; (3) no coach card about a coach card \u2014 `a_failed_coach_run_never_opens_a_coach_card`, `a_nested_coach_run_is_refused`, `a_coach_card_cannot_be_created_through_the_public_path`, `the_coach_chain_settles_at_one_card`; (4) a systemic class opens a kata \u2014 `a_systemic_class_opens_one_measured_kata`, `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`. The acceptance instrument is `acceptance/programme/T4.toml`; the snapshot records no green run of these clauses, so this statement does not record acceptance.\n\n## Contract\n\nThe delivery contract for T4 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level o\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.359896Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2240f-bfe2-72d8-b508-0062a31711c6",
      "document_id": "01a2240f-bfe2-72d8-b508-0062a31711c6",
      "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b"
    },
    "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
    "size_bytes": 3268
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3268,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.359896Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Current state\n\nInterruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The data the design owns is catalogued in the Data Entity/Data Component Catalog: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One coach card per interruption carrying one triage; D2 A closed remedy set selected by the computed step; D3 A per-signature window with escalation; D4 A depth cap that settles at one card; D5 One measured kata per systemic class; D6 An append-only remedy record; D7 A retrospective that records rather than hides. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven \u2014 The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 \u00a712 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.\n- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check \u2014 docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.\n\n## Dependency map\n\nT3, P0 \u2192 T4. T4 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board (conveyor-architecture-board); conveyor-approver. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.153387Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "document_id": "01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea"
    },
    "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
    "size_bytes": 2370
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2370,
  "status": "active",
  "title": "Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.153387Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Current state\n\nInterruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The data the design owns is catalogued in the Data Entity/Data Component Catalog: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One coach card per interruption carrying one triage; D2 A closed remedy set selected by the computed step; D3 A per-signature window with escalation; D4 A depth cap that settles at one card; D5 One measured kata per systemic class; D6 An append-only remedy record; D7 A retrospective that records rather than hides. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven \u2014 The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 \u00a712 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.\n- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check \u2014 docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.\n\n## Dependency map\n\nT3, P0 \u2192 T4. T4 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board (conveyor-architecture-board); conveyor-approver. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.153387Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "document_id": "01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea"
    },
    "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
    "size_bytes": 2370
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2370,
  "status": "active",
  "title": "Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.153387Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType matrix; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the record's disposition, the Architecture Board and the programme approver approve the artefacts and contracts, the programme architect is responsible, the tranche-4 delivery teams and the seed maintainers are consulted, and the senior responsible owner, tenants and later reviewers are accountable or informed. The delivery-team row names the eight tranche-4 projects the exit criteria bind: S05, S07, S09, T10, T14, T16, T4 and T9.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the architecture row of the SPEC_V2 capability table (`/design/adm`, `adm.spec.ts`); realizes the Phase A stakeholder view for the ADM capability; reuses the programme roles already recorded in the conveyor buildout programme and the tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the published pages it depends on are the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.360694Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9825-7563-a7e8-76437849a042",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "document_id": "01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac"
    },
    "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
    "size_bytes": 1598
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1598,
  "status": "active",
  "title": "Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.360694Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType matrix; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the record's disposition, the Architecture Board and the programme approver approve the artefacts and contracts, the programme architect is responsible, the tranche-4 delivery teams and the seed maintainers are consulted, and the senior responsible owner, tenants and later reviewers are accountable or informed. The delivery-team row names the eight tranche-4 projects the exit criteria bind: S05, S07, S09, T10, T14, T16, T4 and T9.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the architecture row of the SPEC_V2 capability table (`/design/adm`, `adm.spec.ts`); realizes the Phase A stakeholder view for the ADM capability; reuses the programme roles already recorded in the conveyor buildout programme and the tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the published pages it depends on are the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.360694Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9825-7563-a7e8-76437849a042",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "document_id": "01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac"
    },
    "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
    "size_bytes": 1598
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1598,
  "status": "active",
  "title": "Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:32.360694Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Compliance Review \u2014 Kanban coach\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22410-962d-7019-a4d6-748e9823763b: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.383414Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-983c-77a2-b323-420a98758539",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "document_id": "01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04"
    },
    "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
    "size_bytes": 46635,
    "unit": "artefact:T4:compliance-review:5fe810e37a6a901c"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 46635,
  "status": "active",
  "title": "Compliance Review \u2014 Kanban coach",
  "unit": "artefact:T4:compliance-review:5fe810e37a6a901c",
  "updated_at": "2026-12-14T17:13:32.383414Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance Review \u2014 Kanban coach\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22410-962d-7019-a4d6-748e9823763b: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.383414Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-983c-77a2-b323-420a98758539",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "document_id": "01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04"
    },
    "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
    "size_bytes": 46635,
    "unit": "artefact:T4:compliance-review:5fe810e37a6a901c"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 46635,
  "status": "active",
  "title": "Compliance Review \u2014 Kanban coach",
  "unit": "artefact:T4:compliance-review:5fe810e37a6a901c",
  "updated_at": "2026-12-14T17:13:32.383414Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)\n\n## Metadata\n\nType catalog; phase c; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: the project, its tranche, the seven artefact records, the three contract rows, the three review rows, the scope baseline, the published output set and the gate. Each row names the record set that owns it and the invariant a reader can verify without re-deriving it.\n\n## Links\n\nDerives from the Phase A requirements and the Phase B capability map and from the facts snapshot generated from the record; realizes the Phase C data view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; the record tables are the entity record and the facts snapshot is the verification surface, with scripts/rework-content-check.py refusing a pack whose ids are not in that snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.425190Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-1430-71f3-8109-b29cc2c2879a",
      "document_id": "01a22416-1430-71f3-8109-b29cc2c2879a",
      "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09"
    },
    "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
    "size_bytes": 1217
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1217,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.425190Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)\n\n## Metadata\n\nType catalog; phase c; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: the project, its tranche, the seven artefact records, the three contract rows, the three review rows, the scope baseline, the published output set and the gate. Each row names the record set that owns it and the invariant a reader can verify without re-deriving it.\n\n## Links\n\nDerives from the Phase A requirements and the Phase B capability map and from the facts snapshot generated from the record; realizes the Phase C data view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; the record tables are the entity record and the facts snapshot is the verification surface, with scripts/rework-content-check.py refusing a pack whose ids are not in that snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.425190Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-1430-71f3-8109-b29cc2c2879a",
      "document_id": "01a22416-1430-71f3-8109-b29cc2c2879a",
      "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09"
    },
    "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
    "size_bytes": 1217
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1217,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.425190Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType diagram; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nThirteen rows: eight components (the seed standard, the checker, the publisher, the architecture record, the `/design/adm` surface, the published pages, this artefact set and the tranche row) and five edges (phase to artefacts, contract to phase, review to contract, baseline to project, output to category). The diagram is deliberately split between the record that exists and the runtime surface that this pack does not exercise.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the capability table's architecture row; realizes the Phase A solution concept; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the project-row gate.\n\n## Document\n\nThe artefact sits under the project's architecture set; the named scripts and the facts snapshot are its executable counterpart, and the published pages are its documentary counterpart.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.599997Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "document_id": "01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7"
    },
    "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.599997Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType diagram; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nThirteen rows: eight components (the seed standard, the checker, the publisher, the architecture record, the `/design/adm` surface, the published pages, this artefact set and the tranche row) and five edges (phase to artefacts, contract to phase, review to contract, baseline to project, output to category). The diagram is deliberately split between the record that exists and the runtime surface that this pack does not exercise.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the capability table's architecture row; realizes the Phase A solution concept; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the project-row gate.\n\n## Document\n\nThe artefact sits under the project's architecture set; the named scripts and the facts snapshot are its executable counterpart, and the published pages are its documentary counterpart.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.599997Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "document_id": "01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7"
    },
    "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.599997Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)\n\n## Metadata\n\nType catalog; phase d; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen standards: artefact typing, required document sections, contract states, the six review levels, refusal before write, snapshot traceability, status precedence, publication categories, the WBS WSJF inputs and the route convention. Each standard names the file, the record id or the check that enforces it.\n\n## Links\n\nDerives from the Phase C data catalog, the gate in the project meta and the repository's current delivery rules; realizes the Phase D standards view; reuses seed/output-standard.json, the artefact standard page and the review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the standards are exercised by scripts/rework-content-check.py and the published pages, and the runtime `/design/adm` surface remains the named but unexercised system under test.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.628220Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "document_id": "01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae"
    },
    "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
    "size_bytes": 1183
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1183,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.628220Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)\n\n## Metadata\n\nType catalog; phase d; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen standards: artefact typing, required document sections, contract states, the six review levels, refusal before write, snapshot traceability, status precedence, publication categories, the WBS WSJF inputs and the route convention. Each standard names the file, the record id or the check that enforces it.\n\n## Links\n\nDerives from the Phase C data catalog, the gate in the project meta and the repository's current delivery rules; realizes the Phase D standards view; reuses seed/output-standard.json, the artefact standard page and the review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the standards are exercised by scripts/rework-content-check.py and the published pages, and the runtime `/design/adm` surface remains the named but unexercised system under test.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.628220Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "document_id": "01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae"
    },
    "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
    "size_bytes": 1183
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1183,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.628220Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)\n\n## Metadata\n\nType diagram; phase b; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen capabilities. The record is strong on approved artefacts, live contracts, the baseline and the review levels; it is weaker on board minutes and on any measured run of the phase gates or the `/design/adm` surface. Each row states the maturity the snapshot supports rather than the maturity the project name suggests.\n\n## Links\n\nDerives from the Phase A requirements and solution concept and from the SPEC_V2 \u00a712 T9 row; realizes the Phase B capability view; reuses the artefact standard, the tailored ADM profile and the published maturity and skills pages.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the maturity column is the state at the 2026-11-24 rework snapshot, not a claim that the runtime acceptance passed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.711290Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-f8c5-7309-a6ec-37e91b581139",
      "document_id": "01a22415-f8c5-7309-a6ec-37e91b581139",
      "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e"
    },
    "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
    "size_bytes": 1156
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1156,
  "status": "active",
  "title": "Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.711290Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)\n\n## Metadata\n\nType diagram; phase b; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen capabilities. The record is strong on approved artefacts, live contracts, the baseline and the review levels; it is weaker on board minutes and on any measured run of the phase gates or the `/design/adm` surface. Each row states the maturity the snapshot supports rather than the maturity the project name suggests.\n\n## Links\n\nDerives from the Phase A requirements and solution concept and from the SPEC_V2 \u00a712 T9 row; realizes the Phase B capability view; reuses the artefact standard, the tailored ADM profile and the published maturity and skills pages.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the maturity column is the state at the 2026-11-24 rework snapshot, not a claim that the runtime acceptance passed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.711290Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-f8c5-7309-a6ec-37e91b581139",
      "document_id": "01a22415-f8c5-7309-a6ec-37e91b581139",
      "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e"
    },
    "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
    "size_bytes": 1156
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1156,
  "status": "active",
  "title": "Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.711290Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the Preliminary outputs, the four approved Phase A artefacts, the live Phase A contract, the three B\u2013D artefacts, the single compliance level, the governed waiver, the bounded Phase H outcome, the scope baseline, the expected output set and the status source. Each requirement names the record id or the gate clause that satisfies or judges it.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate in the project meta and the tranche-4 exit criteria; realizes the Phase A requirements view; reuses the artefact standard and the tailored ADM profile, and the three review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the requirements are checked against the facts snapshot by scripts/rework-content-check.py and published alongside the project brief and evidence pages.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.672300Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-be4e-73e4-b09c-794f404c6b62",
      "document_id": "01a22415-be4e-73e4-b09c-794f404c6b62",
      "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc"
    },
    "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
    "size_bytes": 1199
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1199,
  "status": "active",
  "title": "Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.672300Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the Preliminary outputs, the four approved Phase A artefacts, the live Phase A contract, the three B\u2013D artefacts, the single compliance level, the governed waiver, the bounded Phase H outcome, the scope baseline, the expected output set and the status source. Each requirement names the record id or the gate clause that satisfies or judges it.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate in the project meta and the tranche-4 exit criteria; realizes the Phase A requirements view; reuses the artefact standard and the tailored ADM profile, and the three review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the requirements are checked against the facts snapshot by scripts/rework-content-check.py and published alongside the project brief and evidence pages.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.672300Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-be4e-73e4-b09c-794f404c6b62",
      "document_id": "01a22415-be4e-73e4-b09c-794f404c6b62",
      "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc"
    },
    "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
    "size_bytes": 1199
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1199,
  "status": "active",
  "title": "Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.672300Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver/goal/objective rows: typed artefacts and a repository, an executable gate refusal, the contract state machine, one compliance level, the waiver's owner and date, the Phase H stopping rule, the status precedence and the dated maturity and skills baselines. Each objective names a record id or a repository path that makes it checkable rather than aspirational.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate recorded in the project meta and the capability table's architecture row; realizes the Phase A driver view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; its objectives are exercised by the seven-artefact pack, the contract rows and the three review records, and they are checked mechanically by scripts/rework-content-check.py before publication.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.680270Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "document_id": "01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044"
    },
    "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.680270Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver/goal/objective rows: typed artefacts and a repository, an executable gate refusal, the contract state machine, one compliance level, the waiver's owner and date, the Phase H stopping rule, the status precedence and the dated maturity and skills baselines. Each objective names a record id or a repository path that makes it checkable rather than aspirational.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate recorded in the project meta and the capability table's architecture row; realizes the Phase A driver view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; its objectives are exercised by the seven-artefact pack, the contract rows and the three review records, and they are checked mechanically by scripts/rework-content-check.py before publication.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.680270Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "document_id": "01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044"
    },
    "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:33.680270Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Current state\n\nInterruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The data the design owns is catalogued in the Data Entity/Data Component Catalog: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One coach card per interruption carrying one triage; D2 A closed remedy set selected by the computed step; D3 A per-signature window with escalation; D4 A depth cap that settles at one card; D5 One measured kata per systemic class; D6 An append-only remedy record; D7 A retrospective that records rather than hides. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven \u2014 The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 \u00a712 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.\n- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check \u2014 docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.\n\n## Dependency map\n\nT3, P0 \u2192 T4. T4 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board (conveyor-architecture-board); conveyor-approver. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.153387Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "document_id": "01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea"
    },
    "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
    "size_bytes": 2370
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.490857Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2370,
  "status": "active",
  "title": "Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.490857Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Current state\n\nInterruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The data the design owns is catalogued in the Data Entity/Data Component Catalog: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One coach card per interruption carrying one triage; D2 A closed remedy set selected by the computed step; D3 A per-signature window with escalation; D4 A depth cap that settles at one card; D5 One measured kata per systemic class; D6 An append-only remedy record; D7 A retrospective that records rather than hides. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven \u2014 The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 \u00a712 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.\n- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check \u2014 docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.\n\n## Dependency map\n\nT3, P0 \u2192 T4. T4 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board (conveyor-architecture-board); conveyor-approver. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.153387Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "document_id": "01a2240f-a0ff-757d-ba48-7afdfaac9d41",
      "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea"
    },
    "sha256": "c982367334c2045d8ed7ed615d2339eaf0d76a2ea9dce9c058af5f1c745923ea",
    "size_bytes": 2370
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.490857Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2370,
  "status": "active",
  "title": "Architecture Analysis \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.490857Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType matrix; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the record's disposition, the Architecture Board and the programme approver approve the artefacts and contracts, the programme architect is responsible, the tranche-4 delivery teams and the seed maintainers are consulted, and the senior responsible owner, tenants and later reviewers are accountable or informed. The delivery-team row names the eight tranche-4 projects the exit criteria bind: S05, S07, S09, T10, T14, T16, T4 and T9.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the architecture row of the SPEC_V2 capability table (`/design/adm`, `adm.spec.ts`); realizes the Phase A stakeholder view for the ADM capability; reuses the programme roles already recorded in the conveyor buildout programme and the tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the published pages it depends on are the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.360694Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9825-7563-a7e8-76437849a042",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "document_id": "01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac"
    },
    "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
    "size_bytes": 1598
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:37.515206Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1598,
  "status": "active",
  "title": "Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.515206Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType matrix; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nNine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the record's disposition, the Architecture Board and the programme approver approve the artefacts and contracts, the programme architect is responsible, the tranche-4 delivery teams and the seed maintainers are consulted, and the senior responsible owner, tenants and later reviewers are accountable or informed. The delivery-team row names the eight tranche-4 projects the exit criteria bind: S05, S07, S09, T10, T14, T16, T4 and T9.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the architecture row of the SPEC_V2 capability table (`/design/adm`, `adm.spec.ts`); realizes the Phase A stakeholder view for the ADM capability; reuses the programme roles already recorded in the conveyor buildout programme and the tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the published pages it depends on are the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.360694Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9825-7563-a7e8-76437849a042",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "document_id": "01a22415-8354-71d8-931e-ae89d3dd1fe3",
      "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac"
    },
    "sha256": "7b5859adfe17aec5dfc1116fa70434ece53d83aca69a5b8d5694b5df04c39eac",
    "size_bytes": 1598
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:37.515206Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1598,
  "status": "active",
  "title": "Stakeholder Map \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.515206Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Compliance Review \u2014 Kanban coach\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22410-962d-7019-a4d6-748e9823763b: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.383414Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-983c-77a2-b323-420a98758539",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "document_id": "01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04"
    },
    "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
    "size_bytes": 46635,
    "unit": "artefact:T4:compliance-review:5fe810e37a6a901c"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.489974Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 46635,
  "status": "active",
  "title": "Compliance Review \u2014 Kanban coach",
  "unit": "artefact:T4:compliance-review:5fe810e37a6a901c",
  "updated_at": "2026-12-14T17:13:37.489974Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Compliance Review \u2014 Kanban coach\n\n## Relationship\n\nExactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Findings\n\nThe evidence for each finding, against the contract.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n\n## Waivers\n\nEach accepted deviation with its owner, reason, cost, risk and reassessment date.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"kind\": \"waiver_status\",\n      \"title\": \"None recorded \\u2014 0 waivers for this project\",\n      \"waivers\": 0\n    }\n  ],\n  \"source\": \"computed:waiver_status\"\n}\n```\n\n## Decision\n\nThe outcome and the conditions that attach to it.\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 1,\n  \"rows\": [\n    {\n      \"conditions\": \"none recorded\",\n      \"decision\": \"consistent\",\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"kind\": \"governing_review\",\n      \"level\": \"consistent\",\n      \"phase_h_outcome\": null,\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"title\": \"governing review 01a22410-962d-7019-a4d6-748e9823763b: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)\"\n    }\n  ],\n  \"source\": \"computed:governing_review\"\n}\n```\n\n```json\n{\n  \"category\": \"compliance-review\",\n  \"count\": 3,\n  \"rows\": [\n    {\n      \"contract_id\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n      \"created_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"sha\": \"fc4ed551b7ad1a1c062781d6b820d0d700633c86\"\n      },\n      \"findings\": \"This retrospective Phase-G review records the compliance level non_conformant for T4 under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. It names the four findings this batch admitted, each by id and by what is missing. v1-p6-2 (P1) \\u2014 the systemic path terminates at a process-run id: `coach.rs:994-999` starts `KATA_PROCESS` with `{interruption_id}` and stores the run id as `kata_candidate_id`; there is no kata record naming an instrument and success threshold, no tenant-kata scoping, no measurement and no adoption gate, so a systemic finding never changes production. v1-p6-4 (P1) \\u2014 interruptions are silently dropped: the cap counts every interruption on a card regardless of signature (`count_interruptions_for_card_tx`, line 603), refuses the fourth failed run at `COACH_INTERRUPTION_MAX` (line 608) with no coach card and no escalation, and `board/pull.rs:359` suppresses coaching whenever any live root run exists on the card. v1-p6-5 (P1) \\u2014 the coach is wired only to failed runs: `coach.interrupt` has one caller, `err.card` (`board/pull.rs:424`); WIP breaches, stale leases, gate timeouts and board events, all section 6.2 inputs, have no producer. v1-p6-6 (P2) \\u2014 orphan coach cards can be created by the public create path: `board/cards.rs:104` accepts any catalogue card type, including coach, and validates neither an interruption row nor `meta.interrupted_card_id`. Clause dispositions. Clause 2 is proved by `coach.rs::a_repeat_signature_escalates_instead_of_a_second_card` (line 683) and clause 3 by `::a_failed_coach_run_never_opens_a_coach_card` (line 745) with `::a_nested_coach_run_is_refused` (line 1343). Clause 1 has a named passing test for a first interruption (`::an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, line 577) but is refuted as a universal by v1-p6-4, so it is not proved at HEAD. Clause 4 has a named passing test (`::a_systemic_class_opens_one_kata`, line 816, with `::a_transient_class_opens_no_kata`, line 864) but proves only a process start; v1-p6-2 shows the kata record, instrument and threshold that the clause intends are absent, so the clause is proved only in the weaker sense. The close also carried a mandatory_artefacts gap: at the 2026-11-22 rework snapshot the seven Phase A\\u2013D artefacts, the Statement of Architecture Work and the delivery contract were absent; this rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. No original Phase-G review existed; this one is retrospective and does not attest contemporaneous intent. The register's `closed` status is retained because no open finding is P0 and the manifest's product gate is P0-only; v1-p6-2, v1-p6-4 and v1-p6-5 are carried as P1 packages and v1-p6-6 as P2, none waived.\",\n      \"id\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n      \"level\": \"non_conformant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-22T09:20:30.699998+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a21d2c-88df-7544-8271-da1ba078edf4\",\n      \"created_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"evidence\": {\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"ref\": \"conveyor#831 / PR #843, merged on main at 80f34818; tests crates/actions/tests/coach.rs::{a_block_remedy_stops_the_next_dispatch,a_retry_remedy_lets_the_next_dispatch_run,a_move_remedy_places_the_card}; v1 ledger receipt 26b47b61cfe735b5b891afb4dd0d5ea6e63434e0\"\n      },\n      \"findings\": [\n        {\n          \"finding\": \"v1-p6-2 (P1, open): the systemic finding terminates at a process-run id; no development project, measurement or adoption gate\"\n        },\n        {\n          \"finding\": \"v1-p6-3 (P1, open): the rework rate is not computed anywhere\"\n        },\n        {\n          \"finding\": \"v1-p6-4 (P1, open): the per-card interruption cap and the live-run skip drop interruptions silently\"\n        },\n        {\n          \"finding\": \"v1-p6-5 (P1, open): the coach is wired only to failed runs\"\n        },\n        {\n          \"finding\": \"v1-p6-6 (P2, open): orphan coach cards can be created by the public create path\"\n        }\n      ],\n      \"id\": \"01a21d2c-c669-79fa-9fe8-4721bbca9f45\",\n      \"level\": \"compliant\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-27T13:23:23.353577+00:00\",\n      \"version\": 1\n    },\n    {\n      \"contract_id\": \"01a2240f-ef84-7519-8ff8-7c74f8b90289\",\n      \"created_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"evidence\": {\n        \"acceptance_manifest\": \"acceptance/programme/T4.toml\",\n        \"acceptance_record\": \"docs/evidence/rework/T4.json\",\n        \"coach_gate_instrument\": \"scripts/check-t4-coach-gate.py\",\n        \"delegation_ref\": \"01a1ff1f-e4ba-72dc-9c1a-13049933cf14\",\n        \"delivery_contract\": \"01a2028d-942b-759a-ad59-ab9c38629977\",\n        \"live_review\": \"01a2028e-a1be-779d-a762-8d118fc2ec0b\",\n        \"manifest\": \"acceptance/programme/T4.toml\",\n        \"scope_baseline\": \"01a2028d-e17b-793d-9ea2-fe4f7f8e2b72\",\n        \"sha\": \"74d8925966045cbefe2d6e7fa8c3cb062f1092f3\",\n        \"statement_of_architecture_work\": \"01a2028b-dde6-7ed4-9e47-6e582f2341d8\"\n      },\n      \"findings\": \"This retrospective Phase-G review carries the level non_conformant recorded by the facts: the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 was reviewed on 2026-11-22T09:20:30Z by conveyor-approver as review 01a2028e-a1be-779d-a762-8d118fc2ec0b, and no active waiver exists (the acceptance run reports zero waivers). The project acceptance record docs/evidence/rework/T4.json, generated 2026-11-24T21:07:28Z, is red: T4-charter fails because the charter check cannot reach the transport (CONVEYOR_SSH_KEY is not set in the run environment) rather than because the project lacks a charter asset; T4-review fails because the live contract's review has no published delegation_ref or sits at non_conformant without a waiver; T4-artefact-standard lists fifteen mandatory artefact packages open; T4-rework names the unresolved P1 package std-togaf-phase-g-t4-g:T4; and the manifest gate aggregates those four failures. What passes is real and worth stating: the scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 is approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545; the live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634; the closure gate was decided by an approver distinct from its requester; PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095, PI plan and PI objectives are published; the WSJF inputs and the demo credit are present; the tranche-4 lesson carries evidence; and no P0 product finding is open. The coach gate itself is not a blocker at this level: scripts/check-t4-coach-gate.py binds each SPEC_V2 \\u00a712 clause to named tests in crates/actions/tests/coach.rs and can sha-bind a run, but the snapshot contains no such run, so the review neither asserts nor assumes a pass. The tranche 4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the reopen decision 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 are recorded, and the project remains active. This review does not close T4 and does not issue a closure review.\",\n      \"id\": \"01a22410-962d-7019-a4d6-748e9823763b\",\n      \"level\": \"consistent\",\n      \"outcome\": null,\n      \"project_id\": \"01a1d039-0d33-7e7e-890e-b437b0c78db9\",\n      \"reviewed_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"reviewed_by\": \"01a1e8a7-8b23-76a9-9114-aafb95f7a545\",\n      \"reviewed_by_name\": \"conveyor-approver\",\n      \"updated_at\": \"2026-11-28T21:29:56.516366+00:00\",\n      \"version\": 1\n    }\n  ],\n  \"source\": \"architecture.json#/compliance_reviews\"\n}\n```\n",
  "card_id": null,
  "category": "compliance-review",
  "content_hash": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.383414Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-983c-77a2-b323-420a98758539",
  "kind": "document",
  "meta": {
    "category": "compliance-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "compliance-review",
      "claim_id": "output:01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "document_id": "01a22413-74c0-77d9-a8c5-6de05eb9b36e",
      "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04"
    },
    "sha256": "5fe810e37a6a901c509ea85621d0c105bff04cb04f34aac9c54f859db241cd04",
    "size_bytes": 46635,
    "unit": "artefact:T4:compliance-review:5fe810e37a6a901c"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.489974Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 46635,
  "status": "active",
  "title": "Compliance Review \u2014 Kanban coach",
  "unit": "artefact:T4:compliance-review:5fe810e37a6a901c",
  "updated_at": "2026-12-14T17:13:37.489974Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Assignment\n\nRework T4 by the reconstituted TOGAF/MSP lifecycle: author the charter, this Statement of Architecture Work, the seven mandatory Phase A\u2013D artefacts, the delivery contract, the WBS deliverable and the Phase-G review, and publish the project-brief and evidence outputs that SPEC_V2 \u00a712's kanban coach owes. The work records the non-conformant review inherited from the facts, leaves the project active, and claims no closure.\n\n## Scope\n\nThe coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the pack; the Architecture Board (conveyor-architecture-board) approves the Phase A\u2013D set; conveyor-approver records the Phase-G review. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`, approves the contracts and took the scope baseline `01a2028d-e17b-793d-9ea2-fe4f7f8e2b72` on 2026-11-22T09:19:40Z.\n\n## Acceptance criteria\n\nSPEC_V2 \u00a712's four clauses, each bound to named tests by `scripts/check-t4-coach-gate.py`: (1) an injected failure yields exactly one coach card and one remedy \u2014 `an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`, `a_duplicate_remedy_is_refused`; (2) a repeat signature escalates \u2014 `a_repeat_signature_escalates_instead_of_a_second_card`, `an_escalated_signature_is_not_retried`; (3) no coach card about a coach card \u2014 `a_failed_coach_run_never_opens_a_coach_card`, `a_nested_coach_run_is_refused`, `a_coach_card_cannot_be_created_through_the_public_path`, `the_coach_chain_settles_at_one_card`; (4) a systemic class opens a kata \u2014 `a_systemic_class_opens_one_measured_kata`, `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`. The acceptance instrument is `acceptance/programme/T4.toml`; the snapshot records no green run of these clauses, so this statement does not record acceptance.\n\n## Contract\n\nThe delivery contract for T4 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level o\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.359896Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2240f-bfe2-72d8-b508-0062a31711c6",
      "document_id": "01a2240f-bfe2-72d8-b508-0062a31711c6",
      "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b"
    },
    "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
    "size_bytes": 3268
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.510671Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3268,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.510671Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)\n\n## Assignment\n\nRework T4 by the reconstituted TOGAF/MSP lifecycle: author the charter, this Statement of Architecture Work, the seven mandatory Phase A\u2013D artefacts, the delivery contract, the WBS deliverable and the Phase-G review, and publish the project-brief and evidence outputs that SPEC_V2 \u00a712's kanban coach owes. The work records the non-conformant review inherited from the facts, leaves the project active, and claims no closure.\n\n## Scope\n\nThe coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.\n\n## Responsibilities\n\nThe programme architect (conveyor-e2e) authors the pack; the Architecture Board (conveyor-architecture-board) approves the Phase A\u2013D set; conveyor-approver records the Phase-G review. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`, approves the contracts and took the scope baseline `01a2028d-e17b-793d-9ea2-fe4f7f8e2b72` on 2026-11-22T09:19:40Z.\n\n## Acceptance criteria\n\nSPEC_V2 \u00a712's four clauses, each bound to named tests by `scripts/check-t4-coach-gate.py`: (1) an injected failure yields exactly one coach card and one remedy \u2014 `an_interruption_yields_one_coach_card_one_triage_and_one_remedy`, `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`, `a_duplicate_remedy_is_refused`; (2) a repeat signature escalates \u2014 `a_repeat_signature_escalates_instead_of_a_second_card`, `an_escalated_signature_is_not_retried`; (3) no coach card about a coach card \u2014 `a_failed_coach_run_never_opens_a_coach_card`, `a_nested_coach_run_is_refused`, `a_coach_card_cannot_be_created_through_the_public_path`, `the_coach_chain_settles_at_one_card`; (4) a systemic class opens a kata \u2014 `a_systemic_class_opens_one_measured_kata`, `a_systemic_class_without_a_pinned_instrument_escalates`, `a_transient_class_opens_no_kata`. The acceptance instrument is `acceptance/programme/T4.toml`; the snapshot records no green run of these clauses, so this statement does not record acceptance.\n\n## Contract\n\nThe delivery contract for T4 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The live delivery contract is board-approved by 01a2028d-abf9-78fb-a9c6-eb06c4bdd634, and the contract review 01a2028e-a1be-779d-a762-8d118fc2ec0b was decided by conveyor-approver under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The review records non_conformant with no active waiver, and this retrospective contract records the approval route without claiming a compliant level o\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:32.359896Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2240f-bfe2-72d8-b508-0062a31711c6",
      "document_id": "01a2240f-bfe2-72d8-b508-0062a31711c6",
      "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b"
    },
    "sha256": "b30392534394c12514c0f952500969becbb227c21c0ab4d8606e253e6a4e840b",
    "size_bytes": 3268
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
  "publish_requested_at": "2026-12-14T17:13:37.510671Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3268,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 T4 Kanban coach (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:37.510671Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)\n\n## Metadata\n\nType catalog; phase c; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: the project, its tranche, the seven artefact records, the three contract rows, the three review rows, the scope baseline, the published output set and the gate. Each row names the record set that owns it and the invariant a reader can verify without re-deriving it.\n\n## Links\n\nDerives from the Phase A requirements and the Phase B capability map and from the facts snapshot generated from the record; realizes the Phase C data view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; the record tables are the entity record and the facts snapshot is the verification surface, with scripts/rework-content-check.py refusing a pack whose ids are not in that snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.425190Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-1430-71f3-8109-b29cc2c2879a",
      "document_id": "01a22416-1430-71f3-8109-b29cc2c2879a",
      "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09"
    },
    "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
    "size_bytes": 1217
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.120312Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1217,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.120312Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)\n\n## Metadata\n\nType catalog; phase c; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: the project, its tranche, the seven artefact records, the three contract rows, the three review rows, the scope baseline, the published output set and the gate. Each row names the record set that owns it and the invariant a reader can verify without re-deriving it.\n\n## Links\n\nDerives from the Phase A requirements and the Phase B capability map and from the facts snapshot generated from the record; realizes the Phase C data view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; the record tables are the entity record and the facts snapshot is the verification surface, with scripts/rework-content-check.py refusing a pack whose ids are not in that snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.425190Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-1430-71f3-8109-b29cc2c2879a",
      "document_id": "01a22416-1430-71f3-8109-b29cc2c2879a",
      "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09"
    },
    "sha256": "ff831776445dce0b5e281f341c9b3dfb82911e22eed701ca4a770b9ed1b02b09",
    "size_bytes": 1217
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.120312Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1217,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 T9 TOGAF ADM capability (Phase C)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.120312Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType diagram; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nThirteen rows: eight components (the seed standard, the checker, the publisher, the architecture record, the `/design/adm` surface, the published pages, this artefact set and the tranche row) and five edges (phase to artefacts, contract to phase, review to contract, baseline to project, output to category). The diagram is deliberately split between the record that exists and the runtime surface that this pack does not exercise.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the capability table's architecture row; realizes the Phase A solution concept; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the project-row gate.\n\n## Document\n\nThe artefact sits under the project's architecture set; the named scripts and the facts snapshot are its executable counterpart, and the published pages are its documentary counterpart.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.599997Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "document_id": "01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7"
    },
    "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.212668Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.212668Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType diagram; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nThirteen rows: eight components (the seed standard, the checker, the publisher, the architecture record, the `/design/adm` surface, the published pages, this artefact set and the tranche row) and five edges (phase to artefacts, contract to phase, review to contract, baseline to project, output to category). The diagram is deliberately split between the record that exists and the runtime surface that this pack does not exercise.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row and the capability table's architecture row; realizes the Phase A solution concept; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the project-row gate.\n\n## Document\n\nThe artefact sits under the project's architecture set; the named scripts and the facts snapshot are its executable counterpart, and the published pages are its documentary counterpart.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.599997Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "document_id": "01a22415-dbbd-766c-92d6-fc4a27c1ad53",
      "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7"
    },
    "sha256": "b4306b9b4d62c970af603e2c28375be9197c1c60d4e3bced6438c277ea45acd7",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.212668Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.212668Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver/goal/objective rows: typed artefacts and a repository, an executable gate refusal, the contract state machine, one compliance level, the waiver's owner and date, the Phase H stopping rule, the status precedence and the dated maturity and skills baselines. Each objective names a record id or a repository path that makes it checkable rather than aspirational.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate recorded in the project meta and the capability table's architecture row; realizes the Phase A driver view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; its objectives are exercised by the seven-artefact pack, the contract rows and the three review records, and they are checked mechanically by scripts/rework-content-check.py before publication.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.680270Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "document_id": "01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044"
    },
    "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.706092Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.706092Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver/goal/objective rows: typed artefacts and a repository, an executable gate refusal, the contract state machine, one compliance level, the waiver's owner and date, the Phase H stopping rule, the status precedence and the dated maturity and skills baselines. Each objective names a record id or a repository path that makes it checkable rather than aspirational.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate recorded in the project meta and the capability table's architecture row; realizes the Phase A driver view; reuses the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a.\n\n## Document\n\nThe artefact sits under the project's architecture set; its objectives are exercised by the seven-artefact pack, the contract rows and the three review records, and they are checked mechanically by scripts/rework-content-check.py before publication.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.680270Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "document_id": "01a22415-9f90-74ca-b0ee-79bed33a42f0",
      "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044"
    },
    "sha256": "4943fc116d8ef24ede47e7664213f12c4aed5a5232be46add3ec86f7a9519044",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.706092Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.706092Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the Preliminary outputs, the four approved Phase A artefacts, the live Phase A contract, the three B\u2013D artefacts, the single compliance level, the governed waiver, the bounded Phase H outcome, the scope baseline, the expected output set and the status source. Each requirement names the record id or the gate clause that satisfies or judges it.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate in the project meta and the tranche-4 exit criteria; realizes the Phase A requirements view; reuses the artefact standard and the tailored ADM profile, and the three review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the requirements are checked against the facts snapshot by scripts/rework-content-check.py and published alongside the project brief and evidence pages.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.672300Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-be4e-73e4-b09c-794f404c6b62",
      "document_id": "01a22415-be4e-73e4-b09c-794f404c6b62",
      "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc"
    },
    "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
    "size_bytes": 1199
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.928338Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1199,
  "status": "active",
  "title": "Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.928338Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)\n\n## Metadata\n\nType catalog; phase a; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the Preliminary outputs, the four approved Phase A artefacts, the live Phase A contract, the three B\u2013D artefacts, the single compliance level, the governed waiver, the bounded Phase H outcome, the scope baseline, the expected output set and the status source. Each requirement names the record id or the gate clause that satisfies or judges it.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T9 row, the gate in the project meta and the tranche-4 exit criteria; realizes the Phase A requirements view; reuses the artefact standard and the tailored ADM profile, and the three review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the requirements are checked against the facts snapshot by scripts/rework-content-check.py and published alongside the project brief and evidence pages.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.672300Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-be4e-73e4-b09c-794f404c6b62",
      "document_id": "01a22415-be4e-73e4-b09c-794f404c6b62",
      "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc"
    },
    "sha256": "5cd0c42f56f425668a692732690001470d8c140278c788a486b3b1e0ce4472fc",
    "size_bytes": 1199
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.928338Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1199,
  "status": "active",
  "title": "Requirements Catalog \u2014 T9 TOGAF ADM capability (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.928338Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)\n\n## Metadata\n\nType diagram; phase b; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen capabilities. The record is strong on approved artefacts, live contracts, the baseline and the review levels; it is weaker on board minutes and on any measured run of the phase gates or the `/design/adm` surface. Each row states the maturity the snapshot supports rather than the maturity the project name suggests.\n\n## Links\n\nDerives from the Phase A requirements and solution concept and from the SPEC_V2 \u00a712 T9 row; realizes the Phase B capability view; reuses the artefact standard, the tailored ADM profile and the published maturity and skills pages.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the maturity column is the state at the 2026-11-24 rework snapshot, not a claim that the runtime acceptance passed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.711290Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-f8c5-7309-a6ec-37e91b581139",
      "document_id": "01a22415-f8c5-7309-a6ec-37e91b581139",
      "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e"
    },
    "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
    "size_bytes": 1156
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.618438Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1156,
  "status": "active",
  "title": "Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.618438Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)\n\n## Metadata\n\nType diagram; phase b; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen capabilities. The record is strong on approved artefacts, live contracts, the baseline and the review levels; it is weaker on board minutes and on any measured run of the phase gates or the `/design/adm` surface. Each row states the maturity the snapshot supports rather than the maturity the project name suggests.\n\n## Links\n\nDerives from the Phase A requirements and solution concept and from the SPEC_V2 \u00a712 T9 row; realizes the Phase B capability view; reuses the artefact standard, the tailored ADM profile and the published maturity and skills pages.\n\n## Document\n\nThe artefact sits under the project's architecture set and the tranche-4 evidence folder; the maturity column is the state at the 2026-11-24 rework snapshot, not a claim that the runtime acceptance passed.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.711290Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22415-f8c5-7309-a6ec-37e91b581139",
      "document_id": "01a22415-f8c5-7309-a6ec-37e91b581139",
      "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e"
    },
    "sha256": "c9bfd203a2e6aeb2d22f7fef3abed8d6b5998cdbdd35e8c25fec18d6e3debe1e",
    "size_bytes": 1156
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.618438Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1156,
  "status": "active",
  "title": "Business Capability Map \u2014 T9 TOGAF ADM capability (Phase B)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.618438Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)\n\n## Metadata\n\nType catalog; phase d; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen standards: artefact typing, required document sections, contract states, the six review levels, refusal before write, snapshot traceability, status precedence, publication categories, the WBS WSJF inputs and the route convention. Each standard names the file, the record id or the check that enforces it.\n\n## Links\n\nDerives from the Phase C data catalog, the gate in the project meta and the repository's current delivery rules; realizes the Phase D standards view; reuses seed/output-standard.json, the artefact standard page and the review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the standards are exercised by scripts/rework-content-check.py and the published pages, and the runtime `/design/adm` surface remains the named but unexercised system under test.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.628220Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "document_id": "01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae"
    },
    "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
    "size_bytes": 1183
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.638132Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1183,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.638132Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)\n\n## Metadata\n\nType catalog; phase d; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen standards: artefact typing, required document sections, contract states, the six review levels, refusal before write, snapshot traceability, status precedence, publication categories, the WBS WSJF inputs and the route convention. Each standard names the file, the record id or the check that enforces it.\n\n## Links\n\nDerives from the Phase C data catalog, the gate in the project meta and the repository's current delivery rules; realizes the Phase D standards view; reuses seed/output-standard.json, the artefact standard page and the review records.\n\n## Document\n\nThe artefact sits under the project's architecture set; the standards are exercised by scripts/rework-content-check.py and the published pages, and the runtime `/design/adm` surface remains the named but unexercised system under test.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:33.628220Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "document_id": "01a22416-2fb6-73e9-9a0c-472cb7aebdb5",
      "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae"
    },
    "sha256": "31e0bc9ef884af2668fadb71d5d310fe65e60a144135c3db6c50a53b28b059ae",
    "size_bytes": 1183
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:38.638132Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1183,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 T9 TOGAF ADM capability (Phase D)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:38.638132Z",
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
  "created_at": "2026-12-14T17:13:42.517780Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a2240f-a0ff-757d-ba48-7afdfaac9d41 as a new version with the same body (sha256 c982367334c2), then publish 01a2758b-9753-73fc-bf69-b1432a5ce352 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c069-796e-98b9-efe18b5ebd0a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9753-73fc-bf69-b1432a5ce352",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.517780Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a2240f-a0ff-757d-ba48-7afdfaac9d41 as a new version with the same body (sha256 c982367334c2), then publish 01a2758b-9753-73fc-bf69-b1432a5ce352 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c069-796e-98b9-efe18b5ebd0a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9753-73fc-bf69-b1432a5ce352",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9753-73fc-bf69-b1432a5ce352",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.644494Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a22413-74c0-77d9-a8c5-6de05eb9b36e as a new version with the same body (sha256 5fe810e37a6a), then publish 01a2758b-983c-77a2-b323-420a98758539 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c0f0-7e34-bb58-4f87fe71a62c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-983c-77a2-b323-420a98758539",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-983c-77a2-b323-420a98758539",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.644494Z",
  "decisions": [],
  "description": "Re-author the compliance-review output 01a22413-74c0-77d9-a8c5-6de05eb9b36e as a new version with the same body (sha256 5fe810e37a6a), then publish 01a2758b-983c-77a2-b323-420a98758539 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c0f0-7e34-bb58-4f87fe71a62c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-983c-77a2-b323-420a98758539",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-983c-77a2-b323-420a98758539",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.735319Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2240f-bfe2-72d8-b508-0062a31711c6 as a new version with the same body (sha256 b30392534394), then publish 01a2758b-9823-74c0-8f21-ea8890b63b65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c142-7a5a-977e-ccd00fba951a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9823-74c0-8f21-ea8890b63b65",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.735319Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2240f-bfe2-72d8-b508-0062a31711c6 as a new version with the same body (sha256 b30392534394), then publish 01a2758b-9823-74c0-8f21-ea8890b63b65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c142-7a5a-977e-ccd00fba951a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9823-74c0-8f21-ea8890b63b65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9823-74c0-8f21-ea8890b63b65",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.697766Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-8354-71d8-931e-ae89d3dd1fe3 as a new version with the same body (sha256 7b5859adfe17), then publish 01a2758b-9825-7563-a7e8-76437849a042 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c127-7134-abcf-43d9974a407c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9825-7563-a7e8-76437849a042",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9825-7563-a7e8-76437849a042",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:42.697766Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-8354-71d8-931e-ae89d3dd1fe3 as a new version with the same body (sha256 7b5859adfe17), then publish 01a2758b-9825-7563-a7e8-76437849a042 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c127-7134-abcf-43d9974a407c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9825-7563-a7e8-76437849a042",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9825-7563-a7e8-76437849a042",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:43.403638Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22416-1430-71f3-8109-b29cc2c2879a as a new version with the same body (sha256 ff831776445d), then publish 01a2758b-9c4a-70db-8fc2-0f6120aff428 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c3d8-717b-b77f-2f0c927df30e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:43.403638Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22416-1430-71f3-8109-b29cc2c2879a as a new version with the same body (sha256 ff831776445d), then publish 01a2758b-9c4a-70db-8fc2-0f6120aff428 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c3d8-717b-b77f-2f0c927df30e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9c4a-70db-8fc2-0f6120aff428",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9c4a-70db-8fc2-0f6120aff428",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:43.914533Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-dbbd-766c-92d6-fc4a27c1ad53 as a new version with the same body (sha256 b4306b9b4d62), then publish 01a2758b-9cf9-705d-8500-c58a1732978a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c5dc-77a5-810e-671101a6642d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9cf9-705d-8500-c58a1732978a",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:43.914533Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-dbbd-766c-92d6-fc4a27c1ad53 as a new version with the same body (sha256 b4306b9b4d62), then publish 01a2758b-9cf9-705d-8500-c58a1732978a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c5dc-77a5-810e-671101a6642d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9cf9-705d-8500-c58a1732978a",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9cf9-705d-8500-c58a1732978a",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:44.251398Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-9f90-74ca-b0ee-79bed33a42f0 as a new version with the same body (sha256 4943fc116d8e), then publish 01a2758b-9d4d-740f-b66a-ec3d00afa63c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c777-727c-bddf-2673199bb321",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:44.251398Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-9f90-74ca-b0ee-79bed33a42f0 as a new version with the same body (sha256 4943fc116d8e), then publish 01a2758b-9d4d-740f-b66a-ec3d00afa63c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c777-727c-bddf-2673199bb321",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d4d-740f-b66a-ec3d00afa63c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d4d-740f-b66a-ec3d00afa63c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:44.462918Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-be4e-73e4-b09c-794f404c6b62 as a new version with the same body (sha256 5cd0c42f56f4), then publish 01a2758b-9d43-765b-9b1f-52ef7e4509ad under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c91b-7676-a908-8450ee5b510e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:44.462918Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-be4e-73e4-b09c-794f404c6b62 as a new version with the same body (sha256 5cd0c42f56f4), then publish 01a2758b-9d43-765b-9b1f-52ef7e4509ad under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-c91b-7676-a908-8450ee5b510e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d43-765b-9b1f-52ef7e4509ad",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d43-765b-9b1f-52ef7e4509ad",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:45.041744Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-f8c5-7309-a6ec-37e91b581139 as a new version with the same body (sha256 c9bfd203a2e6), then publish 01a2758b-9d69-700b-ad2f-6f923bde03d2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-ca64-7bd8-a3c0-d6577c2c1579",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:45.041744Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22415-f8c5-7309-a6ec-37e91b581139 as a new version with the same body (sha256 c9bfd203a2e6), then publish 01a2758b-9d69-700b-ad2f-6f923bde03d2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-ca64-7bd8-a3c0-d6577c2c1579",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d69-700b-ad2f-6f923bde03d2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d69-700b-ad2f-6f923bde03d2",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:45.880788Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22416-2fb6-73e9-9a0c-472cb7aebdb5 as a new version with the same body (sha256 31e0bc9ef884), then publish 01a2758b-9d16-7670-836d-b7aa091b6492 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-cd8d-7762-ac4d-73f82e9c9333",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d16-7670-836d-b7aa091b6492",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:13:45.880788Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22416-2fb6-73e9-9a0c-472cb7aebdb5 as a new version with the same body (sha256 31e0bc9ef884), then publish 01a2758b-9d16-7670-836d-b7aa091b6492 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758b-cd8d-7762-ac4d-73f82e9c9333",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-9d16-7670-836d-b7aa091b6492",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-9d16-7670-836d-b7aa091b6492",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation, the T9 gate and the decision to keep the record open under this rework (engagement: decide); Architecture Board (conveyor-architecture-board) \u2014 approves the phase artefact set and each phase contract; the board is named in the T9 capability row of SPEC_V2 \u00a712 (engagement: approve); Programme architect (conveyor-e2e) \u2014 owns the capability, the tailored ADM profile and this seven-artefact A\u2013D set (engagement: responsible); Programme approver (conveyor-approver) \u2014 records the compliance level against the live contracts; the 2026-11-22 and 2026-11-24 reviews are recorded under this reviewer name (engagement: approve); Tranche-4 delivery teams \u2014 S05, S07, S09, T10, T14, T16 and T4 are held by the tranche exit criteria to live contracts and compliance reviews that T9 supplies (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T9.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one typed artefact standard and repository, removing the driver: architecture was carried in free-form documents with no typed artefact record.\n- As the Architecture Board (conveyor-architecture-board), I want an executable refusal at the gate, removing the driver: a phase gate expressed only as prose cannot refuse anything.\n- As the Programme architect (conveyor-e2e), I want contracts carry a live or superseded state and an approval, removing the driver: a contract with no state cannot govern a phase.\n- As the Programme approver (conveyor-approver), I want one level per review, removing the driver: compliance was asserted rather than recorded at one level.\n- As the Tranche-4 delivery teams, I want every waiver names an owner and a review date, removing the driver: a waiver without an owner and a review date is permanent.\n- As the Senior responsible owner, I want exactly one change or kata, removing the driver: a Phase H review that returns a list of changes has no stopping point.\n- As the Seed and record maintainers, I want one stated precedence for status, removing the driver: project status drifted from plan status.\n- As the Tenants and downstream readers, I want dated assessments with named dimensions, removing the driver: maturity and skills claims without a dated baseline cannot be compared.\n\n## Scenarios\n\nS1 R1 Three published pages, each under its own category \u2014 acceptance: the architecture principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa are published on 2026-11-22 under the categories architecture-principles, adm-profile and artifact-standard.\nS2 R2 Stakeholder map, driver/goal/objective catalog, requirements catalog and solution concept \u2014 acceptance: 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and 01a2027f-4e4b-72dc-88de-d3ae876995c3 all carry status approved at phase a and plateau psa.\nS3 R3 The Statement of Architecture Work is live and approved \u2014 acceptance: 01a2023e-4e59-75ad-b2ab-fd7d014511d2 is status live, re-issued 2026-11-22, under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2; the superseded predecessor 01a1f2c2-0e1a-787f-9011-46b424d1ec71 is retained, not deleted.\nS4 R4 Capability map, data entity catalog and technology standards catalog \u2014 acceptance: 01a2027f-835a-7682-922b-a5ed89a1c39e (phase b, plateau hld, diagram), 01a2027f-b71a-753f-adec-3d7c8185de80 (phase c, hld, catalog) and 01a2027f-e9b2-7af9-9758-acc4947a9122 (phase d, hld, catalog) all carry status approved.\nS5 R5 The level is one of the six allowed values \u2014 acceptance: the three reviews 01a1f357-69eb-7716-811e-ce22ea93d496, 01a20284-debf-7149-ba0d-d59c876255f7 and each record the single level compliant; the checker refuses any level outside irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant.\nS6 R6 The register waiver is a governed record, not a note \u2014 acceptance: the published waiver 'Architecture waiver \u2014 the register at 2026-11-19' (01a1f2e0-d72c-776e-b137-a48ad1560663) is under the waiver category, and the gate requires the accepting owner and the reassessment date.\nS7 R7 The H outcome is bounded \u2014 acceptance: the clause is part of the gate recorded in the project meta; an H review returning several changes would fail the gate and no such review is recorded for T9 in the facts.\nS8 R8 One baseline of kind scope \u2014 acceptance: 01a20280-71de-7b06-9086-ae0158bfd36f is the single baseline, kind scope, taken 2026-11-22T09:05:00Z against the project.\nS9 R9 The twelve expected categories and the two closure categories \u2014 acceptance: meta.expected_outputs names project-brief, inception-analysis, architecture-design, architecture-principles, adm-profile, artifact-standard, architecture-artifact, statement-of-architecture-work, compliance-review, waiver, maturity-assessment and skills-assessment, and meta.closure_outputs names evidence and closure-review; the facts list twenty-four published outputs covering them, including the project brief 01a20280-9490-7278-88dc-af487c379f55 and the evidence page 01a1f35f-1032-72bf-a2ee-4ee1a9375550.\nS10 R10 Issues and the stated status precedence \u2014 acceptance: the project meta names issues #81 'T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance' and #503 'programme: the seed records tranche 1 as authorised after the continue review', both CLOSED, and meta.status_source orders GitHub issue state before measured coverage and plan frontmatter.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an architecture project passes Preliminary and A\u2013F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T9 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T9.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T9`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-8186-77bb-9220-fde3e2e8e8ff.html`.\n\n## Notes\n\n- Scope: the stories of T9 \u2014 TOGAF ADM capability; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:49.889828Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "document_id": "01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab"
    },
    "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
    "size_bytes": 7486
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7486,
  "status": "active",
  "title": "User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:49.889828Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation, the T9 gate and the decision to keep the record open under this rework (engagement: decide); Architecture Board (conveyor-architecture-board) \u2014 approves the phase artefact set and each phase contract; the board is named in the T9 capability row of SPEC_V2 \u00a712 (engagement: approve); Programme architect (conveyor-e2e) \u2014 owns the capability, the tailored ADM profile and this seven-artefact A\u2013D set (engagement: responsible); Programme approver (conveyor-approver) \u2014 records the compliance level against the live contracts; the 2026-11-22 and 2026-11-24 reviews are recorded under this reviewer name (engagement: approve); Tranche-4 delivery teams \u2014 S05, S07, S09, T10, T14, T16 and T4 are held by the tranche exit criteria to live contracts and compliance reviews that T9 supplies (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T9.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one typed artefact standard and repository, removing the driver: architecture was carried in free-form documents with no typed artefact record.\n- As the Architecture Board (conveyor-architecture-board), I want an executable refusal at the gate, removing the driver: a phase gate expressed only as prose cannot refuse anything.\n- As the Programme architect (conveyor-e2e), I want contracts carry a live or superseded state and an approval, removing the driver: a contract with no state cannot govern a phase.\n- As the Programme approver (conveyor-approver), I want one level per review, removing the driver: compliance was asserted rather than recorded at one level.\n- As the Tranche-4 delivery teams, I want every waiver names an owner and a review date, removing the driver: a waiver without an owner and a review date is permanent.\n- As the Senior responsible owner, I want exactly one change or kata, removing the driver: a Phase H review that returns a list of changes has no stopping point.\n- As the Seed and record maintainers, I want one stated precedence for status, removing the driver: project status drifted from plan status.\n- As the Tenants and downstream readers, I want dated assessments with named dimensions, removing the driver: maturity and skills claims without a dated baseline cannot be compared.\n\n## Scenarios\n\nS1 R1 Three published pages, each under its own category \u2014 acceptance: the architecture principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa are published on 2026-11-22 under the categories architecture-principles, adm-profile and artifact-standard.\nS2 R2 Stakeholder map, driver/goal/objective catalog, requirements catalog and solution concept \u2014 acceptance: 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and 01a2027f-4e4b-72dc-88de-d3ae876995c3 all carry status approved at phase a and plateau psa.\nS3 R3 The Statement of Architecture Work is live and approved \u2014 acceptance: 01a2023e-4e59-75ad-b2ab-fd7d014511d2 is status live, re-issued 2026-11-22, under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2; the superseded predecessor 01a1f2c2-0e1a-787f-9011-46b424d1ec71 is retained, not deleted.\nS4 R4 Capability map, data entity catalog and technology standards catalog \u2014 acceptance: 01a2027f-835a-7682-922b-a5ed89a1c39e (phase b, plateau hld, diagram), 01a2027f-b71a-753f-adec-3d7c8185de80 (phase c, hld, catalog) and 01a2027f-e9b2-7af9-9758-acc4947a9122 (phase d, hld, catalog) all carry status approved.\nS5 R5 The level is one of the six allowed values \u2014 acceptance: the three reviews 01a1f357-69eb-7716-811e-ce22ea93d496, 01a20284-debf-7149-ba0d-d59c876255f7 and each record the single level compliant; the checker refuses any level outside irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant.\nS6 R6 The register waiver is a governed record, not a note \u2014 acceptance: the published waiver 'Architecture waiver \u2014 the register at 2026-11-19' (01a1f2e0-d72c-776e-b137-a48ad1560663) is under the waiver category, and the gate requires the accepting owner and the reassessment date.\nS7 R7 The H outcome is bounded \u2014 acceptance: the clause is part of the gate recorded in the project meta; an H review returning several changes would fail the gate and no such review is recorded for T9 in the facts.\nS8 R8 One baseline of kind scope \u2014 acceptance: 01a20280-71de-7b06-9086-ae0158bfd36f is the single baseline, kind scope, taken 2026-11-22T09:05:00Z against the project.\nS9 R9 The twelve expected categories and the two closure categories \u2014 acceptance: meta.expected_outputs names project-brief, inception-analysis, architecture-design, architecture-principles, adm-profile, artifact-standard, architecture-artifact, statement-of-architecture-work, compliance-review, waiver, maturity-assessment and skills-assessment, and meta.closure_outputs names evidence and closure-review; the facts list twenty-four published outputs covering them, including the project brief 01a20280-9490-7278-88dc-af487c379f55 and the evidence page 01a1f35f-1032-72bf-a2ee-4ee1a9375550.\nS10 R10 Issues and the stated status precedence \u2014 acceptance: the project meta names issues #81 'T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance' and #503 'programme: the seed records tranche 1 as authorised after the continue review', both CLOSED, and meta.status_source orders GitHub issue state before measured coverage and plan frontmatter.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an architecture project passes Preliminary and A\u2013F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T9 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T9.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T9`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-8186-77bb-9220-fde3e2e8e8ff.html`.\n\n## Notes\n\n- Scope: the stories of T9 \u2014 TOGAF ADM capability; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:49.889828Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "document_id": "01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab"
    },
    "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
    "size_bytes": 7486
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7486,
  "status": "active",
  "title": "User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:49.889828Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Current state\n\nThe typed artefact repository, the phase-gated lifecycle, contracts, compliance and waivers, board and governance, maturity and skills, the architecture project type and the retrospective assembly. The data the design owns is catalogued in the Data Entity/Data Component Catalog: artefact, baseline, compliance review, contract, gate, output, project, tranche.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One typed artefact standard and repository; D2 An executable refusal at the gate; D3 Contracts carry a live or superseded state and an approval; D4 One level per review; D5 Every waiver names an owner and a review date; D6 Exactly one change or kata; D7 One stated precedence for status; D8 Dated assessments with named dimensions. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T9-R1: The plan fragment and the measured status are never reconciled \u2014 The row records meta.plan_status: draft against meta.measured_status: built, and the plan path docs/SPEC_V2.md#12 is a draft fragment rather than a standalone plan file; the charter, the evidence Gap and the Phase-G review all carry that difference as open rather than resolved. A reader can therefore mistake the draft plan for an accepted one.\n- T9-R2: The phase gate's refusal is declared but has no measured runtime run \u2014 The gate in the project meta and the seven approved A\u2013D artefacts are exercised in the record, but no runtime run of the /design/adm surface or of adm.spec.ts is in the facts, and the Business Capability Map records that no runtime run of the phase gates is recorded. A production phase could therefore pass a gate that has never refused anything outside this pack's checker.\n\n## Dependency map\n\nT1, T3, P0 \u2192 T9. T9 supplies: Sponsoring group; Architecture Board (conveyor-architecture-board); Programme architect (conveyor-e2e); Programme approver (conveyor-approver); Tranche-4 delivery teams. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.276953Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22416-c547-756f-9b87-9b0efc888acc",
      "document_id": "01a22416-c547-756f-9b87-9b0efc888acc",
      "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900"
    },
    "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
    "size_bytes": 2314
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2314,
  "status": "active",
  "title": "Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.276953Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Current state\n\nThe typed artefact repository, the phase-gated lifecycle, contracts, compliance and waivers, board and governance, maturity and skills, the architecture project type and the retrospective assembly. The data the design owns is catalogued in the Data Entity/Data Component Catalog: artefact, baseline, compliance review, contract, gate, output, project, tranche.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One typed artefact standard and repository; D2 An executable refusal at the gate; D3 Contracts carry a live or superseded state and an approval; D4 One level per review; D5 Every waiver names an owner and a review date; D6 Exactly one change or kata; D7 One stated precedence for status; D8 Dated assessments with named dimensions. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T9-R1: The plan fragment and the measured status are never reconciled \u2014 The row records meta.plan_status: draft against meta.measured_status: built, and the plan path docs/SPEC_V2.md#12 is a draft fragment rather than a standalone plan file; the charter, the evidence Gap and the Phase-G review all carry that difference as open rather than resolved. A reader can therefore mistake the draft plan for an accepted one.\n- T9-R2: The phase gate's refusal is declared but has no measured runtime run \u2014 The gate in the project meta and the seven approved A\u2013D artefacts are exercised in the record, but no runtime run of the /design/adm surface or of adm.spec.ts is in the facts, and the Business Capability Map records that no runtime run of the phase gates is recorded. A production phase could therefore pass a gate that has never refused anything outside this pack's checker.\n\n## Dependency map\n\nT1, T3, P0 \u2192 T9. T9 supplies: Sponsoring group; Architecture Board (conveyor-architecture-board); Programme architect (conveyor-e2e); Programme approver (conveyor-approver); Tranche-4 delivery teams. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.276953Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22416-c547-756f-9b87-9b0efc888acc",
      "document_id": "01a22416-c547-756f-9b87-9b0efc888acc",
      "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900"
    },
    "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
    "size_bytes": 2314
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2314,
  "status": "active",
  "title": "Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.276953Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T9.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T9` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T9.json` at the rehearsal snapshot; `acceptance/programme/T9.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 47 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T9 TOGAF ADM capability's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-b279-748a-9616-573a86a2f540.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.592675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22416-b279-748a-9616-573a86a2f540",
      "document_id": "01a22416-b279-748a-9616-573a86a2f540",
      "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138"
    },
    "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
    "size_bytes": 2095
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2095,
  "status": "active",
  "title": "Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.592675Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T9.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T9` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T9.json` at the rehearsal snapshot; `acceptance/programme/T9.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 47 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T9 TOGAF ADM capability's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-b279-748a-9616-573a86a2f540.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.592675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22416-b279-748a-9616-573a86a2f540",
      "document_id": "01a22416-b279-748a-9616-573a86a2f540",
      "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138"
    },
    "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
    "size_bytes": 2095
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2095,
  "status": "active",
  "title": "Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.592675Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T9's content pack, `acceptance/programme/T9.toml` and T9's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T9.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 47 live v4 packages that name T9 TOGAF ADM capability: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T9.toml`; the work is the 47 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T9`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\n- blocked-by: T1, T3 and P0, the three keys named in `meta.depends_on`. - sequencing: SPEC_V2 \u00a712 states that T9 and T10 follow T1 and T3 and may run in parallel once T1 and T3 exist. - acceptance-blocked-by: the tranche-4 exit criteria, which require every project in tranche 4 \u2014 S05, S07, S09, T10, T14, T16, T4 and T9 \u2014 to meet its acceptance with published evidence before the review records continue, pause or stop. - blocks: the delivery projects that need a live contract and a compliance review before design and delivery, because T9 is where that obligation is defined.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.722409Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22416-a1c5-717e-87f5-28dddce0b995",
      "document_id": "01a22416-a1c5-717e-87f5-28dddce0b995",
      "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458"
    },
    "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
    "size_bytes": 3038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3038,
  "status": "active",
  "title": "Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.722409Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T9's content pack, `acceptance/programme/T9.toml` and T9's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T9.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 47 live v4 packages that name T9 TOGAF ADM capability: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T9.toml`; the work is the 47 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T9`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\n- blocked-by: T1, T3 and P0, the three keys named in `meta.depends_on`. - sequencing: SPEC_V2 \u00a712 states that T9 and T10 follow T1 and T3 and may run in parallel once T1 and T3 exist. - acceptance-blocked-by: the tranche-4 exit criteria, which require every project in tranche 4 \u2014 S05, S07, S09, T10, T14, T16, T4 and T9 \u2014 to meet its acceptance with published evidence before the review records continue, pause or stop. - blocks: the delivery projects that need a live contract and a compliance review before design and delivery, because T9 is where that obligation is defined.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.722409Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22416-a1c5-717e-87f5-28dddce0b995",
      "document_id": "01a22416-a1c5-717e-87f5-28dddce0b995",
      "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458"
    },
    "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
    "size_bytes": 3038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3038,
  "status": "active",
  "title": "Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.722409Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T9 record, when `T9-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T9 record, when `T9-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T9 record, when `T9-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T9 record, when `T9-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T9 record, when `T9-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T9 record, when `T9-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T9 record, when `T9-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T9 record, when `T9-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T9 record, when `T9-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T9 record, when `T9-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T9 record, when `T9-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T9 record, when `T9-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T9 record, when `T9-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T9 record, when `T9-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T9 record, when `T9-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T9 record, when `T9-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T9 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T9 TOGAF ADM capability carries **47 open packages** of the v4 standard: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T9.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-90c8-72a8-b9de-24306d98a3d1.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.346043Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22416-90c8-72a8-b9de-24306d98a3d1",
      "document_id": "01a22416-90c8-72a8-b9de-24306d98a3d1",
      "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168"
    },
    "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
    "size_bytes": 4287
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4287,
  "status": "active",
  "title": "Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.346043Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T9 record, when `T9-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T9 record, when `T9-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T9 record, when `T9-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T9 record, when `T9-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T9 record, when `T9-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T9 record, when `T9-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T9 record, when `T9-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T9 record, when `T9-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T9 record, when `T9-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T9 record, when `T9-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T9 record, when `T9-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T9 record, when `T9-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T9 record, when `T9-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T9 record, when `T9-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T9 record, when `T9-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T9 record, when `T9-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T9 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T9 TOGAF ADM capability carries **47 open packages** of the v4 standard: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T9.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-90c8-72a8-b9de-24306d98a3d1.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.346043Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22416-90c8-72a8-b9de-24306d98a3d1",
      "document_id": "01a22416-90c8-72a8-b9de-24306d98a3d1",
      "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168"
    },
    "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
    "size_bytes": 4287
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4287,
  "status": "active",
  "title": "Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.346043Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome\n\nAfter P0, the programme has a published and adopted definition set: the 21 output categories the standard declares, the 15-artefact TOGAF set, the seven measured benefit profiles with their map, the tranche plan and the governance record. Every delivery project then has a governing brief, and every benefit a measured profile, instead of a document library nobody binds to.\n\n## Boundary\n\nOut of scope is the delivery projects' own records and the U6 realization transition: P0 defines the programme, it does not deliver the slices or claim a benefit realised. The project must not fork the programme seed, the blueprint or the benefit profiles; a deviation is a change request, and the definition set is the one input the tranche reviews are held to.\n\n## Reuse sources\n\nThe record already carries the SoAW, the delivery contract, the approved scope baseline and a compliant Phase-G review; those rows are verified, not duplicated. The design record docs/SPEC_V2.md supplies the standards, the plan docs/plans/P0-programme-definition.md supplies the definition set, and the existing published outputs supply the bodies the 21 categories must resolve.\n\n## Inception units\n\nThe analysis unit inventories the record: the seven approved A\u2013D artefacts, the 21 published output categories, the contracts, the baseline and the review, and states which packages are open. The architecture unit authors the eight E\u2013H artefacts, the four Phase-E category documents and the five register kinds to the adopted standard, and records the artefact links the set is read through.\n\n## Dependencies\n\nThe work runs under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-0 authorisation recorded in the programme plan. The project depends on the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` for its re-close, and every delivery project in tranches 1\u201313 depends on this definition set remaining live; the benefit profiles depend on U6 for their transitions.\n\n## Acceptance\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, and the strict conformance audit carries no P0/P1 entry for P0. The closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver distinct from its requester, and the acceptance record is regenerated after the content pack is applied.\n\n## Capabilities\n\nThe project exercises architecture, programme management, project management and business analysis. The sponsoring group authorises the mandate and the tranche decisions, the SRO is accountable for the coherent capability and the benefits, the BCM owns each benefit, and the programme architect authors the set under the delegation.\n\n## Plan\n\nThe plan is docs/plans/P0-programme-definition.md: the definition set as 21 output categories, the project brief template and the per-project inception standard. The retrospective rework applies it through scripts/rework-batch.py --projects P0, which reopens, authors, reviews and re-closes the project on the record.\n",
  "card_id": null,
  "category": "project-brief",
  "content_hash": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.425733Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "kind": "document",
  "meta": {
    "category": "project-brief",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-brief",
      "claim_id": "output:01a22689-192c-7299-803c-f26012a8429c",
      "document_id": "01a22689-192c-7299-803c-f26012a8429c",
      "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7"
    },
    "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
    "size_bytes": 3099
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3099,
  "status": "active",
  "title": "Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.425733Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome\n\nAfter P0, the programme has a published and adopted definition set: the 21 output categories the standard declares, the 15-artefact TOGAF set, the seven measured benefit profiles with their map, the tranche plan and the governance record. Every delivery project then has a governing brief, and every benefit a measured profile, instead of a document library nobody binds to.\n\n## Boundary\n\nOut of scope is the delivery projects' own records and the U6 realization transition: P0 defines the programme, it does not deliver the slices or claim a benefit realised. The project must not fork the programme seed, the blueprint or the benefit profiles; a deviation is a change request, and the definition set is the one input the tranche reviews are held to.\n\n## Reuse sources\n\nThe record already carries the SoAW, the delivery contract, the approved scope baseline and a compliant Phase-G review; those rows are verified, not duplicated. The design record docs/SPEC_V2.md supplies the standards, the plan docs/plans/P0-programme-definition.md supplies the definition set, and the existing published outputs supply the bodies the 21 categories must resolve.\n\n## Inception units\n\nThe analysis unit inventories the record: the seven approved A\u2013D artefacts, the 21 published output categories, the contracts, the baseline and the review, and states which packages are open. The architecture unit authors the eight E\u2013H artefacts, the four Phase-E category documents and the five register kinds to the adopted standard, and records the artefact links the set is read through.\n\n## Dependencies\n\nThe work runs under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-0 authorisation recorded in the programme plan. The project depends on the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` for its re-close, and every delivery project in tranches 1\u201313 depends on this definition set remaining live; the benefit profiles depend on U6 for their transitions.\n\n## Acceptance\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, and the strict conformance audit carries no P0/P1 entry for P0. The closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver distinct from its requester, and the acceptance record is regenerated after the content pack is applied.\n\n## Capabilities\n\nThe project exercises architecture, programme management, project management and business analysis. The sponsoring group authorises the mandate and the tranche decisions, the SRO is accountable for the coherent capability and the benefits, the BCM owns each benefit, and the programme architect authors the set under the delegation.\n\n## Plan\n\nThe plan is docs/plans/P0-programme-definition.md: the definition set as 21 output categories, the project brief template and the per-project inception standard. The retrospective rework applies it through scripts/rework-batch.py --projects P0, which reopens, authors, reviews and re-closes the project on the record.\n",
  "card_id": null,
  "category": "project-brief",
  "content_hash": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.425733Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "kind": "document",
  "meta": {
    "category": "project-brief",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-brief",
      "claim_id": "output:01a22689-192c-7299-803c-f26012a8429c",
      "document_id": "01a22689-192c-7299-803c-f26012a8429c",
      "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7"
    },
    "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
    "size_bytes": 3099
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3099,
  "status": "active",
  "title": "Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:51.425733Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Change Control\n\n## Change requests\n\nTen change rows are recorded against the approved scope baseline\n(`01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`), each a `kind='change'` register item:\nre-baselining tranches 9\u201313 to the accepted management baseline v2; recording the six benefit\nprofile baselines and six field groups; seeding the architecture decision register; re-keying that\nregister to its grammar; completing the benefit records (B7 link, B7 conditions, baseline\nmeasurement); accepting the conformance baseline at output standard v4; re-accepting it after the\ntranche-3 review; re-basing the evidence ratchet to the live record's first truthful reading;\nre-baselining the conformance ledger at the tranche-4 exit; and re-baselining it at B8's benefit\nclosures.\n\n## Impact\n\nEach row names its own impact against the baseline; none changes P0's scope \u2014 they are record\nre-baselines the programme's own gates require. The change rows are append-only: a later change\nsupersedes an earlier one rather than editing it.\n\n## Decisions\n\nThe change gate's decisions are the approvals attached to each row; a change row is only cited by a\ndependent write once its gate is approved. The ten rows are the record's decision history for the\ndefinition baseline.\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.256730Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a2268a-707f-700b-9208-44d166a3933e",
      "document_id": "01a2268a-707f-700b-9208-44d166a3933e",
      "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754"
    },
    "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
    "size_bytes": 1255
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1255,
  "status": "active",
  "title": "Change control \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:52.256730Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Change Control\n\n## Change requests\n\nTen change rows are recorded against the approved scope baseline\n(`01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`), each a `kind='change'` register item:\nre-baselining tranches 9\u201313 to the accepted management baseline v2; recording the six benefit\nprofile baselines and six field groups; seeding the architecture decision register; re-keying that\nregister to its grammar; completing the benefit records (B7 link, B7 conditions, baseline\nmeasurement); accepting the conformance baseline at output standard v4; re-accepting it after the\ntranche-3 review; re-basing the evidence ratchet to the live record's first truthful reading;\nre-baselining the conformance ledger at the tranche-4 exit; and re-baselining it at B8's benefit\nclosures.\n\n## Impact\n\nEach row names its own impact against the baseline; none changes P0's scope \u2014 they are record\nre-baselines the programme's own gates require. The change rows are append-only: a later change\nsupersedes an earlier one rather than editing it.\n\n## Decisions\n\nThe change gate's decisions are the approvals attached to each row; a change row is only cited by a\ndependent write once its gate is approved. The ten rows are the record's decision history for the\ndefinition baseline.\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.256730Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a2268a-707f-700b-9208-44d166a3933e",
      "document_id": "01a2268a-707f-700b-9208-44d166a3933e",
      "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754"
    },
    "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
    "size_bytes": 1255
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1255,
  "status": "active",
  "title": "Change control \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:52.256730Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for P0 is fifteen deliverables on the programme track: the seven A\u2013D artefacts the record already carries and the eight E\u2013H artefacts this rework creates on 2026-11-26. Each is an approved row carrying its standard key and a published body; the owner is the programme architect under the standing rework delegation, and the Architecture Board reviews the set.\n\n## Entries\n\nThe catalogue is the project's approved artefact rows: the stakeholder map, the driver/goal/objective and requirements catalogues, the solution concept, the business capability map, the data entity and technology standards catalogues, the gap analysis, the candidate solutions catalogue, the project context and benefits diagrams, the implementation and migration plan, the compliance assessment, the architecture change request catalogue and the architecture requirements catalogue.\n\n## Links\n\nThe artefact links are the typed edges the pack declares: requirements to the stakeholder map, the solution concept to the requirements, the capability map to the solution concept, the gap analysis to the requirements, the candidate solutions to the gap analysis, and the change and compliance catalogues to the plan. They are written by architecture.artifacts_link and read back through architecture.artifacts_links; an artefact with no link is refused as an orphan.\n\n## Document\n\nEvery artefact's body is published as a document of category architecture-artifact-instance dated 2026-11-26, and the four TOGAF deliverables (benefits diagram, candidate solutions, project context diagram and gap analysis) are also published under their own categories. This index is the document the standard's architecture-artifact package reads; the artefact rows above are its entries.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.608430Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e744-7076-a111-850acf5f2a71",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a22689-2101-7399-810c-637538544665",
      "document_id": "01a22689-2101-7399-810c-637538544665",
      "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623"
    },
    "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
    "size_bytes": 1841
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1841,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:52.608430Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for P0 is fifteen deliverables on the programme track: the seven A\u2013D artefacts the record already carries and the eight E\u2013H artefacts this rework creates on 2026-11-26. Each is an approved row carrying its standard key and a published body; the owner is the programme architect under the standing rework delegation, and the Architecture Board reviews the set.\n\n## Entries\n\nThe catalogue is the project's approved artefact rows: the stakeholder map, the driver/goal/objective and requirements catalogues, the solution concept, the business capability map, the data entity and technology standards catalogues, the gap analysis, the candidate solutions catalogue, the project context and benefits diagrams, the implementation and migration plan, the compliance assessment, the architecture change request catalogue and the architecture requirements catalogue.\n\n## Links\n\nThe artefact links are the typed edges the pack declares: requirements to the stakeholder map, the solution concept to the requirements, the capability map to the solution concept, the gap analysis to the requirements, the candidate solutions to the gap analysis, and the change and compliance catalogues to the plan. They are written by architecture.artifacts_link and read back through architecture.artifacts_links; an artefact with no link is refused as an orphan.\n\n## Document\n\nEvery artefact's body is published as a document of category architecture-artifact-instance dated 2026-11-26, and the four TOGAF deliverables (benefits diagram, candidate solutions, project context diagram and gap analysis) are also published under their own categories. This index is the document the standard's architecture-artifact package reads; the artefact rows above are its entries.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.608430Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e744-7076-a111-850acf5f2a71",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a22689-2101-7399-810c-637538544665",
      "document_id": "01a22689-2101-7399-810c-637538544665",
      "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623"
    },
    "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
    "size_bytes": 1841
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1841,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:52.608430Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Delivery Contract\n\n## Commitments\n\nThe Phase F delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` (approved 2026-11-21) commits\nP0 to deliver its definition set under the manifest `acceptance/programme/P0.toml`, with acceptance\nat the PR head and the deployed revision.\n\n## Compliance method\n\nAs recorded in the contract: `acceptance/programme/P0.toml` is run by `scripts/verify-project.py`\nagainst the published snapshot, and a red manifest blocks the closure. The Phase G compliance review\nrecords the resulting level.\n\n## Approval\n\nApproved 2026-11-21 under delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the compliance review\n`01a1fdd7-8227-7441-8f43-385bd3e186fa` records `compliant` against this contract, with the\nacceptance evidence and the seven artefact ids it names.\n",
  "card_id": null,
  "category": "delivery-contract",
  "content_hash": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:53.892235Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
  "kind": "document",
  "meta": {
    "category": "delivery-contract",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "delivery-contract",
      "claim_id": "output:01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "document_id": "01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2"
    },
    "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
    "size_bytes": 790
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 790,
  "status": "active",
  "title": "Delivery contract \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:13:53.892235Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Delivery Contract\n\n## Commitments\n\nThe Phase F delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` (approved 2026-11-21) commits\nP0 to deliver its definition set under the manifest `acceptance/programme/P0.toml`, with acceptance\nat the PR head and the deployed revision.\n\n## Compliance method\n\nAs recorded in the contract: `acceptance/programme/P0.toml` is run by `scripts/verify-project.py`\nagainst the published snapshot, and a red manifest blocks the closure. The Phase G compliance review\nrecords the resulting level.\n\n## Approval\n\nApproved 2026-11-21 under delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the compliance review\n`01a1fdd7-8227-7441-8f43-385bd3e186fa` records `compliant` against this contract, with the\nacceptance evidence and the seven artefact ids it names.\n",
  "card_id": null,
  "category": "delivery-contract",
  "content_hash": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:53.892235Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
  "kind": "document",
  "meta": {
    "category": "delivery-contract",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "delivery-contract",
      "claim_id": "output:01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "document_id": "01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2"
    },
    "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
    "size_bytes": 790
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 790,
  "status": "active",
  "title": "Delivery contract \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:13:53.892235Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation, the T9 gate and the decision to keep the record open under this rework (engagement: decide); Architecture Board (conveyor-architecture-board) \u2014 approves the phase artefact set and each phase contract; the board is named in the T9 capability row of SPEC_V2 \u00a712 (engagement: approve); Programme architect (conveyor-e2e) \u2014 owns the capability, the tailored ADM profile and this seven-artefact A\u2013D set (engagement: responsible); Programme approver (conveyor-approver) \u2014 records the compliance level against the live contracts; the 2026-11-22 and 2026-11-24 reviews are recorded under this reviewer name (engagement: approve); Tranche-4 delivery teams \u2014 S05, S07, S09, T10, T14, T16 and T4 are held by the tranche exit criteria to live contracts and compliance reviews that T9 supplies (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T9.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one typed artefact standard and repository, removing the driver: architecture was carried in free-form documents with no typed artefact record.\n- As the Architecture Board (conveyor-architecture-board), I want an executable refusal at the gate, removing the driver: a phase gate expressed only as prose cannot refuse anything.\n- As the Programme architect (conveyor-e2e), I want contracts carry a live or superseded state and an approval, removing the driver: a contract with no state cannot govern a phase.\n- As the Programme approver (conveyor-approver), I want one level per review, removing the driver: compliance was asserted rather than recorded at one level.\n- As the Tranche-4 delivery teams, I want every waiver names an owner and a review date, removing the driver: a waiver without an owner and a review date is permanent.\n- As the Senior responsible owner, I want exactly one change or kata, removing the driver: a Phase H review that returns a list of changes has no stopping point.\n- As the Seed and record maintainers, I want one stated precedence for status, removing the driver: project status drifted from plan status.\n- As the Tenants and downstream readers, I want dated assessments with named dimensions, removing the driver: maturity and skills claims without a dated baseline cannot be compared.\n\n## Scenarios\n\nS1 R1 Three published pages, each under its own category \u2014 acceptance: the architecture principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa are published on 2026-11-22 under the categories architecture-principles, adm-profile and artifact-standard.\nS2 R2 Stakeholder map, driver/goal/objective catalog, requirements catalog and solution concept \u2014 acceptance: 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and 01a2027f-4e4b-72dc-88de-d3ae876995c3 all carry status approved at phase a and plateau psa.\nS3 R3 The Statement of Architecture Work is live and approved \u2014 acceptance: 01a2023e-4e59-75ad-b2ab-fd7d014511d2 is status live, re-issued 2026-11-22, under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2; the superseded predecessor 01a1f2c2-0e1a-787f-9011-46b424d1ec71 is retained, not deleted.\nS4 R4 Capability map, data entity catalog and technology standards catalog \u2014 acceptance: 01a2027f-835a-7682-922b-a5ed89a1c39e (phase b, plateau hld, diagram), 01a2027f-b71a-753f-adec-3d7c8185de80 (phase c, hld, catalog) and 01a2027f-e9b2-7af9-9758-acc4947a9122 (phase d, hld, catalog) all carry status approved.\nS5 R5 The level is one of the six allowed values \u2014 acceptance: the three reviews 01a1f357-69eb-7716-811e-ce22ea93d496, 01a20284-debf-7149-ba0d-d59c876255f7 and each record the single level compliant; the checker refuses any level outside irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant.\nS6 R6 The register waiver is a governed record, not a note \u2014 acceptance: the published waiver 'Architecture waiver \u2014 the register at 2026-11-19' (01a1f2e0-d72c-776e-b137-a48ad1560663) is under the waiver category, and the gate requires the accepting owner and the reassessment date.\nS7 R7 The H outcome is bounded \u2014 acceptance: the clause is part of the gate recorded in the project meta; an H review returning several changes would fail the gate and no such review is recorded for T9 in the facts.\nS8 R8 One baseline of kind scope \u2014 acceptance: 01a20280-71de-7b06-9086-ae0158bfd36f is the single baseline, kind scope, taken 2026-11-22T09:05:00Z against the project.\nS9 R9 The twelve expected categories and the two closure categories \u2014 acceptance: meta.expected_outputs names project-brief, inception-analysis, architecture-design, architecture-principles, adm-profile, artifact-standard, architecture-artifact, statement-of-architecture-work, compliance-review, waiver, maturity-assessment and skills-assessment, and meta.closure_outputs names evidence and closure-review; the facts list twenty-four published outputs covering them, including the project brief 01a20280-9490-7278-88dc-af487c379f55 and the evidence page 01a1f35f-1032-72bf-a2ee-4ee1a9375550.\nS10 R10 Issues and the stated status precedence \u2014 acceptance: the project meta names issues #81 'T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance' and #503 'programme: the seed records tranche 1 as authorised after the continue review', both CLOSED, and meta.status_source orders GitHub issue state before measured coverage and plan frontmatter.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an architecture project passes Preliminary and A\u2013F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T9 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T9.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T9`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-8186-77bb-9220-fde3e2e8e8ff.html`.\n\n## Notes\n\n- Scope: the stories of T9 \u2014 TOGAF ADM capability; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:49.889828Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "document_id": "01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab"
    },
    "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
    "size_bytes": 7486
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:55.254270Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7486,
  "status": "active",
  "title": "User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:55.254270Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Personas\n\nThe slice's Stakeholder Map names: Sponsoring group \u2014 tranche-4 authorisation, the T9 gate and the decision to keep the record open under this rework (engagement: decide); Architecture Board (conveyor-architecture-board) \u2014 approves the phase artefact set and each phase contract; the board is named in the T9 capability row of SPEC_V2 \u00a712 (engagement: approve); Programme architect (conveyor-e2e) \u2014 owns the capability, the tailored ADM profile and this seven-artefact A\u2013D set (engagement: responsible); Programme approver (conveyor-approver) \u2014 records the compliance level against the live contracts; the 2026-11-22 and 2026-11-24 reviews are recorded under this reviewer name (engagement: approve); Tranche-4 delivery teams \u2014 S05, S07, S09, T10, T14, T16 and T4 are held by the tranche exit criteria to live contracts and compliance reviews that T9 supplies (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T9.toml`.\n\n## Stories\n\n- As the Sponsoring group, I want one typed artefact standard and repository, removing the driver: architecture was carried in free-form documents with no typed artefact record.\n- As the Architecture Board (conveyor-architecture-board), I want an executable refusal at the gate, removing the driver: a phase gate expressed only as prose cannot refuse anything.\n- As the Programme architect (conveyor-e2e), I want contracts carry a live or superseded state and an approval, removing the driver: a contract with no state cannot govern a phase.\n- As the Programme approver (conveyor-approver), I want one level per review, removing the driver: compliance was asserted rather than recorded at one level.\n- As the Tranche-4 delivery teams, I want every waiver names an owner and a review date, removing the driver: a waiver without an owner and a review date is permanent.\n- As the Senior responsible owner, I want exactly one change or kata, removing the driver: a Phase H review that returns a list of changes has no stopping point.\n- As the Seed and record maintainers, I want one stated precedence for status, removing the driver: project status drifted from plan status.\n- As the Tenants and downstream readers, I want dated assessments with named dimensions, removing the driver: maturity and skills claims without a dated baseline cannot be compared.\n\n## Scenarios\n\nS1 R1 Three published pages, each under its own category \u2014 acceptance: the architecture principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored ADM profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa are published on 2026-11-22 under the categories architecture-principles, adm-profile and artifact-standard.\nS2 R2 Stakeholder map, driver/goal/objective catalog, requirements catalog and solution concept \u2014 acceptance: 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and 01a2027f-4e4b-72dc-88de-d3ae876995c3 all carry status approved at phase a and plateau psa.\nS3 R3 The Statement of Architecture Work is live and approved \u2014 acceptance: 01a2023e-4e59-75ad-b2ab-fd7d014511d2 is status live, re-issued 2026-11-22, under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2; the superseded predecessor 01a1f2c2-0e1a-787f-9011-46b424d1ec71 is retained, not deleted.\nS4 R4 Capability map, data entity catalog and technology standards catalog \u2014 acceptance: 01a2027f-835a-7682-922b-a5ed89a1c39e (phase b, plateau hld, diagram), 01a2027f-b71a-753f-adec-3d7c8185de80 (phase c, hld, catalog) and 01a2027f-e9b2-7af9-9758-acc4947a9122 (phase d, hld, catalog) all carry status approved.\nS5 R5 The level is one of the six allowed values \u2014 acceptance: the three reviews 01a1f357-69eb-7716-811e-ce22ea93d496, 01a20284-debf-7149-ba0d-d59c876255f7 and each record the single level compliant; the checker refuses any level outside irrelevant, consistent, compliant, conformant, fully_conformant and non_conformant.\nS6 R6 The register waiver is a governed record, not a note \u2014 acceptance: the published waiver 'Architecture waiver \u2014 the register at 2026-11-19' (01a1f2e0-d72c-776e-b137-a48ad1560663) is under the waiver category, and the gate requires the accepting owner and the reassessment date.\nS7 R7 The H outcome is bounded \u2014 acceptance: the clause is part of the gate recorded in the project meta; an H review returning several changes would fail the gate and no such review is recorded for T9 in the facts.\nS8 R8 One baseline of kind scope \u2014 acceptance: 01a20280-71de-7b06-9086-ae0158bfd36f is the single baseline, kind scope, taken 2026-11-22T09:05:00Z against the project.\nS9 R9 The twelve expected categories and the two closure categories \u2014 acceptance: meta.expected_outputs names project-brief, inception-analysis, architecture-design, architecture-principles, adm-profile, artifact-standard, architecture-artifact, statement-of-architecture-work, compliance-review, waiver, maturity-assessment and skills-assessment, and meta.closure_outputs names evidence and closure-review; the facts list twenty-four published outputs covering them, including the project brief 01a20280-9490-7278-88dc-af487c379f55 and the evidence page 01a1f35f-1032-72bf-a2ee-4ee1a9375550.\nS10 R10 Issues and the stated status precedence \u2014 acceptance: the project meta names issues #81 'T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance' and #503 'programme: the seed records tranche 1 as authorised after the continue review', both CLOSED, and meta.status_source orders GitHub issue state before measured coverage and plan frontmatter.\n The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an architecture project passes Preliminary and A\u2013F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata\n\n## Verify\n\n`python3 scripts/verify-project.py --project T9 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T9.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T9`; the live record is the snapshot the receipt cites.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-8186-77bb-9220-fde3e2e8e8ff.html`.\n\n## Notes\n\n- Scope: the stories of T9 \u2014 TOGAF ADM capability; the programme-level definition, benefits and governance sit on P0 and are not restated here.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:49.889828Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "document_id": "01a22416-8186-77bb-9220-fde3e2e8e8ff",
      "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab"
    },
    "sha256": "23b3f8fc8c54b2733c0a4906b0be47bc9afc38025e43286dd7444a4a0abd3eab",
    "size_bytes": 7486
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:55.254270Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 7486,
  "status": "active",
  "title": "User stories \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:55.254270Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture design\n\n## Context and boundary\n\nP0 owns the programme's definition, not an application component: its design boundary is the set of\npublished definition documents, the two approved contracts and the scope baseline. It must not\nduplicate the architecture artefact standard (owned by the architecture service) or the delivery\ncontract of any later project.\n\n## Aggregates, tables and actions\n\nThe record's own rows are the design: `project` (P0, closed), `baseline` (scope, approved),\n`architecture_contract` (2: SoAW and delivery contract), `architecture_compliance_review` (1,\nlevel `compliant`), `wbs_deliverable` (1 accepted), `register_item` (11: 1 issue, 10 changes) and\nthe published `document` rows for the 21 declared outputs. The actions that wrote them are the\nprogramme record's own: `projects.programme_meta`, `projects.baseline`, `architecture.contracts_*`,\n`compliance.reviews_create`, `registers.create`, `wbs.*` and `documents.compose|publish`.\n\n## Decisions\n\n- The definition set is delivered as published documents under P0, not as a separate microsite.\n- The two contracts are the Phase A statement of architecture work and the Phase F delivery contract.\n- The project closes on a green manifest (`acceptance/programme/P0.toml`) and a distinct approver.\n\n## Acceptance\n\n`acceptance/programme/P0.toml` green against the live record at the published SHA; the\ncompliance review records `compliant` against the delivery contract.\n\n## Architecture artefacts\n\nThe 14 recorded artefacts for P0 (kinds recorded in `architecture.artifacts`) and the published\narchitecture-artifact index (`Architecture Artefact Index \u2014 P0`), plus the Phase A/F contracts they\ntrace to.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:55.202721Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2268a-6862-754c-992e-e558bc840dda",
      "document_id": "01a2268a-6862-754c-992e-e558bc840dda",
      "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a"
    },
    "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
    "size_bytes": 1696
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1696,
  "status": "active",
  "title": "Architecture design \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:55.202721Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture design\n\n## Context and boundary\n\nP0 owns the programme's definition, not an application component: its design boundary is the set of\npublished definition documents, the two approved contracts and the scope baseline. It must not\nduplicate the architecture artefact standard (owned by the architecture service) or the delivery\ncontract of any later project.\n\n## Aggregates, tables and actions\n\nThe record's own rows are the design: `project` (P0, closed), `baseline` (scope, approved),\n`architecture_contract` (2: SoAW and delivery contract), `architecture_compliance_review` (1,\nlevel `compliant`), `wbs_deliverable` (1 accepted), `register_item` (11: 1 issue, 10 changes) and\nthe published `document` rows for the 21 declared outputs. The actions that wrote them are the\nprogramme record's own: `projects.programme_meta`, `projects.baseline`, `architecture.contracts_*`,\n`compliance.reviews_create`, `registers.create`, `wbs.*` and `documents.compose|publish`.\n\n## Decisions\n\n- The definition set is delivered as published documents under P0, not as a separate microsite.\n- The two contracts are the Phase A statement of architecture work and the Phase F delivery contract.\n- The project closes on a green manifest (`acceptance/programme/P0.toml`) and a distinct approver.\n\n## Acceptance\n\n`acceptance/programme/P0.toml` green against the live record at the published SHA; the\ncompliance review records `compliant` against the delivery contract.\n\n## Architecture artefacts\n\nThe 14 recorded artefacts for P0 (kinds recorded in `architecture.artifacts`) and the published\narchitecture-artifact index (`Architecture Artefact Index \u2014 P0`), plus the Phase A/F contracts they\ntrace to.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:55.202721Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2268a-6862-754c-992e-e558bc840dda",
      "document_id": "01a2268a-6862-754c-992e-e558bc840dda",
      "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a"
    },
    "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
    "size_bytes": 1696
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1696,
  "status": "active",
  "title": "Architecture design \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:55.202721Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T9 record, when `T9-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T9 record, when `T9-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T9 record, when `T9-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T9 record, when `T9-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T9 record, when `T9-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T9 record, when `T9-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T9 record, when `T9-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T9 record, when `T9-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T9 record, when `T9-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T9 record, when `T9-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T9 record, when `T9-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T9 record, when `T9-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T9 record, when `T9-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T9 record, when `T9-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T9 record, when `T9-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T9 record, when `T9-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T9 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T9 TOGAF ADM capability carries **47 open packages** of the v4 standard: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T9.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-90c8-72a8-b9de-24306d98a3d1.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.346043Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22416-90c8-72a8-b9de-24306d98a3d1",
      "document_id": "01a22416-90c8-72a8-b9de-24306d98a3d1",
      "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168"
    },
    "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
    "size_bytes": 4287
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:58.012485Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4287,
  "status": "active",
  "title": "Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.012485Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Scenarios\n\nAC1 Given the T9 record, when `T9-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.\nAC2 Given the T9 record, when `T9-charter` runs, then the charter asset exists and the charter gate is approved.\nAC3 Given the T9 record, when `T9-closure-outputs` runs, then the declared closure outputs are declared and published.\nAC4 Given the T9 record, when `T9-contract` runs, then a live board-approved delivery contract exists.\nAC5 Given the T9 record, when `T9-review` runs, then the Phase-G review cites a published standing delegation.\nAC6 Given the T9 record, when `T9-closure-gate` runs, then the closure gate was decided by an approver other than its requester.\nAC7 Given the T9 record, when `T9-waivers` runs, then no active waiver is expired or owned by its reviewer.\nAC8 Given the T9 record, when `T9-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.\nAC9 Given the T9 record, when `T9-pi-plan` runs, then the project tranche's PI plan is published.\nAC10 Given the T9 record, when `T9-pi-objectives` runs, then the project tranche's PI objectives are published.\nAC11 Given the T9 record, when `T9-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.\nAC12 Given the T9 record, when `T9-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.\nAC13 Given the T9 record, when `T9-lessons` runs, then the tranche retro produced at least one lesson.\nAC14 Given the T9 record, when `T9-product` runs, then no open P0 product finding remains for the project.\nAC15 Given the T9 record, when `T9-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.\nAC16 Given the T9 record, when `T9-rework` runs, then no unresolved P0/P1 rework package remains for the project.\n\n## Verify commands\n\n- `python3 scripts/verify-project.py --project T9 --snapshot <snap>/data`\n- `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snap>/data`\n- `python3 scripts/promote-record.py --check`\n\n## Results\n\nAt the 2026-11-28 live audit, T9 TOGAF ADM capability carries **47 open packages** of the v4 standard: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T9.json` at the rehearsal snapshot, never asserted here before that run.\n\n## Status\n\nRework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-90c8-72a8-b9de-24306d98a3d1.html`.\n",
  "card_id": null,
  "category": "acceptance-criteria",
  "content_hash": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.346043Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "kind": "document",
  "meta": {
    "category": "acceptance-criteria",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "acceptance-criteria",
      "claim_id": "output:01a22416-90c8-72a8-b9de-24306d98a3d1",
      "document_id": "01a22416-90c8-72a8-b9de-24306d98a3d1",
      "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168"
    },
    "sha256": "a0616394ecd37f2d96830b5c08e347bbf58c022d5409b07fddf8e54d8dfb2168",
    "size_bytes": 4287
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:58.012485Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4287,
  "status": "active",
  "title": "Acceptance criteria \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.012485Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Change Control\n\n## Change requests\n\nTen change rows are recorded against the approved scope baseline\n(`01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`), each a `kind='change'` register item:\nre-baselining tranches 9\u201313 to the accepted management baseline v2; recording the six benefit\nprofile baselines and six field groups; seeding the architecture decision register; re-keying that\nregister to its grammar; completing the benefit records (B7 link, B7 conditions, baseline\nmeasurement); accepting the conformance baseline at output standard v4; re-accepting it after the\ntranche-3 review; re-basing the evidence ratchet to the live record's first truthful reading;\nre-baselining the conformance ledger at the tranche-4 exit; and re-baselining it at B8's benefit\nclosures.\n\n## Impact\n\nEach row names its own impact against the baseline; none changes P0's scope \u2014 they are record\nre-baselines the programme's own gates require. The change rows are append-only: a later change\nsupersedes an earlier one rather than editing it.\n\n## Decisions\n\nThe change gate's decisions are the approvals attached to each row; a change row is only cited by a\ndependent write once its gate is approved. The ten rows are the record's decision history for the\ndefinition baseline.\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.256730Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a2268a-707f-700b-9208-44d166a3933e",
      "document_id": "01a2268a-707f-700b-9208-44d166a3933e",
      "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754"
    },
    "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
    "size_bytes": 1255
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.069222Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1255,
  "status": "active",
  "title": "Change control \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.069222Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Change Control\n\n## Change requests\n\nTen change rows are recorded against the approved scope baseline\n(`01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`), each a `kind='change'` register item:\nre-baselining tranches 9\u201313 to the accepted management baseline v2; recording the six benefit\nprofile baselines and six field groups; seeding the architecture decision register; re-keying that\nregister to its grammar; completing the benefit records (B7 link, B7 conditions, baseline\nmeasurement); accepting the conformance baseline at output standard v4; re-accepting it after the\ntranche-3 review; re-basing the evidence ratchet to the live record's first truthful reading;\nre-baselining the conformance ledger at the tranche-4 exit; and re-baselining it at B8's benefit\nclosures.\n\n## Impact\n\nEach row names its own impact against the baseline; none changes P0's scope \u2014 they are record\nre-baselines the programme's own gates require. The change rows are append-only: a later change\nsupersedes an earlier one rather than editing it.\n\n## Decisions\n\nThe change gate's decisions are the approvals attached to each row; a change row is only cited by a\ndependent write once its gate is approved. The ten rows are the record's decision history for the\ndefinition baseline.\n",
  "card_id": null,
  "category": "change-control",
  "content_hash": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.256730Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
  "kind": "document",
  "meta": {
    "category": "change-control",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "change-control",
      "claim_id": "output:01a2268a-707f-700b-9208-44d166a3933e",
      "document_id": "01a2268a-707f-700b-9208-44d166a3933e",
      "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754"
    },
    "sha256": "401f7ffa4599c106f01c6c83fe09dd4cf85ad225d2de3cfd4a39285049a6f754",
    "size_bytes": 1255
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.069222Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1255,
  "status": "active",
  "title": "Change control \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.069222Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T9.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T9` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T9.json` at the rehearsal snapshot; `acceptance/programme/T9.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 47 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T9 TOGAF ADM capability's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-b279-748a-9616-573a86a2f540.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.592675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22416-b279-748a-9616-573a86a2f540",
      "document_id": "01a22416-b279-748a-9616-573a86a2f540",
      "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138"
    },
    "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
    "size_bytes": 2095
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:57.696545Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2095,
  "status": "active",
  "title": "Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:57.696545Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Acceptance criteria\n\nThe 16 criteria in the acceptance-criteria document (AC1\u2013AC16), each carried by its named gate check in `acceptance/programme/T9.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T9` exits 0 only when every one passes.\n\n## Evidence at completion\n\nThe receipt `docs/evidence/rework/T9.json` at the rehearsal snapshot; `acceptance/programme/T9.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 47 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).\n\n## Repo gate\n\nThe #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.\n\n## Merge and closure\n\nOne PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T9 TOGAF ADM capability's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.\n\n## Links\n\n- The delivery-item standard: `docs/SPEC_V2.md` \u00a75.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.\n- The project's units in the issue registry:\n  - #81 \u2014 T9 \u2014 the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance\n  - #503 \u2014 programme: the seed records tranche 1 as authorised after the continue review\n  - #831 \u2014 T4/T9/T10: the tranche-4 P0 residuals \u2014 six code findings and the two missing reviews\n  - #1090 \u2014 architecture: seed the Phase C artefact set and refuse empty diagrams\n  - #1101 \u2014 skills: ArchiMate, UML and BPMN modelling artefacts\n  - \u2026 and 6 more in the issue registry.\n- This document's published page: `docs/design/docs/output-01a22416-b279-748a-9616-573a86a2f540.html`.\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.592675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a22416-b279-748a-9616-573a86a2f540",
      "document_id": "01a22416-b279-748a-9616-573a86a2f540",
      "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138"
    },
    "sha256": "08548c49fb4d14aef40c408a64376b8f0278f817496852ae54323a212c275138",
    "size_bytes": 2095
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:57.696545Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2095,
  "status": "active",
  "title": "Definition of done \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:57.696545Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome\n\nAfter P0, the programme has a published and adopted definition set: the 21 output categories the standard declares, the 15-artefact TOGAF set, the seven measured benefit profiles with their map, the tranche plan and the governance record. Every delivery project then has a governing brief, and every benefit a measured profile, instead of a document library nobody binds to.\n\n## Boundary\n\nOut of scope is the delivery projects' own records and the U6 realization transition: P0 defines the programme, it does not deliver the slices or claim a benefit realised. The project must not fork the programme seed, the blueprint or the benefit profiles; a deviation is a change request, and the definition set is the one input the tranche reviews are held to.\n\n## Reuse sources\n\nThe record already carries the SoAW, the delivery contract, the approved scope baseline and a compliant Phase-G review; those rows are verified, not duplicated. The design record docs/SPEC_V2.md supplies the standards, the plan docs/plans/P0-programme-definition.md supplies the definition set, and the existing published outputs supply the bodies the 21 categories must resolve.\n\n## Inception units\n\nThe analysis unit inventories the record: the seven approved A\u2013D artefacts, the 21 published output categories, the contracts, the baseline and the review, and states which packages are open. The architecture unit authors the eight E\u2013H artefacts, the four Phase-E category documents and the five register kinds to the adopted standard, and records the artefact links the set is read through.\n\n## Dependencies\n\nThe work runs under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-0 authorisation recorded in the programme plan. The project depends on the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` for its re-close, and every delivery project in tranches 1\u201313 depends on this definition set remaining live; the benefit profiles depend on U6 for their transitions.\n\n## Acceptance\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, and the strict conformance audit carries no P0/P1 entry for P0. The closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver distinct from its requester, and the acceptance record is regenerated after the content pack is applied.\n\n## Capabilities\n\nThe project exercises architecture, programme management, project management and business analysis. The sponsoring group authorises the mandate and the tranche decisions, the SRO is accountable for the coherent capability and the benefits, the BCM owns each benefit, and the programme architect authors the set under the delegation.\n\n## Plan\n\nThe plan is docs/plans/P0-programme-definition.md: the definition set as 21 output categories, the project brief template and the per-project inception standard. The retrospective rework applies it through scripts/rework-batch.py --projects P0, which reopens, authors, reviews and re-closes the project on the record.\n",
  "card_id": null,
  "category": "project-brief",
  "content_hash": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.425733Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "kind": "document",
  "meta": {
    "category": "project-brief",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-brief",
      "claim_id": "output:01a22689-192c-7299-803c-f26012a8429c",
      "document_id": "01a22689-192c-7299-803c-f26012a8429c",
      "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7"
    },
    "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
    "size_bytes": 3099
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.040019Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3099,
  "status": "active",
  "title": "Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.040019Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)\n\n## Outcome\n\nAfter P0, the programme has a published and adopted definition set: the 21 output categories the standard declares, the 15-artefact TOGAF set, the seven measured benefit profiles with their map, the tranche plan and the governance record. Every delivery project then has a governing brief, and every benefit a measured profile, instead of a document library nobody binds to.\n\n## Boundary\n\nOut of scope is the delivery projects' own records and the U6 realization transition: P0 defines the programme, it does not deliver the slices or claim a benefit realised. The project must not fork the programme seed, the blueprint or the benefit profiles; a deviation is a change request, and the definition set is the one input the tranche reviews are held to.\n\n## Reuse sources\n\nThe record already carries the SoAW, the delivery contract, the approved scope baseline and a compliant Phase-G review; those rows are verified, not duplicated. The design record docs/SPEC_V2.md supplies the standards, the plan docs/plans/P0-programme-definition.md supplies the definition set, and the existing published outputs supply the bodies the 21 categories must resolve.\n\n## Inception units\n\nThe analysis unit inventories the record: the seven approved A\u2013D artefacts, the 21 published output categories, the contracts, the baseline and the review, and states which packages are open. The architecture unit authors the eight E\u2013H artefacts, the four Phase-E category documents and the five register kinds to the adopted standard, and records the artefact links the set is read through.\n\n## Dependencies\n\nThe work runs under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-0 authorisation recorded in the programme plan. The project depends on the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` for its re-close, and every delivery project in tranches 1\u201313 depends on this definition set remaining live; the benefit profiles depend on U6 for their transitions.\n\n## Acceptance\n\nscripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, and the strict conformance audit carries no P0/P1 entry for P0. The closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver distinct from its requester, and the acceptance record is regenerated after the content pack is applied.\n\n## Capabilities\n\nThe project exercises architecture, programme management, project management and business analysis. The sponsoring group authorises the mandate and the tranche decisions, the SRO is accountable for the coherent capability and the benefits, the BCM owns each benefit, and the programme architect authors the set under the delegation.\n\n## Plan\n\nThe plan is docs/plans/P0-programme-definition.md: the definition set as 21 output categories, the project brief template and the per-project inception standard. The retrospective rework applies it through scripts/rework-batch.py --projects P0, which reopens, authors, reviews and re-closes the project on the record.\n",
  "card_id": null,
  "category": "project-brief",
  "content_hash": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.425733Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "kind": "document",
  "meta": {
    "category": "project-brief",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-brief",
      "claim_id": "output:01a22689-192c-7299-803c-f26012a8429c",
      "document_id": "01a22689-192c-7299-803c-f26012a8429c",
      "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7"
    },
    "sha256": "5f94d5ce855fdf0c646561016cc7b5242727ab2314006f6f4055552106648eb7",
    "size_bytes": 3099
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.040019Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3099,
  "status": "active",
  "title": "Project Brief \u2014 P0 programme definition (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.040019Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T9's content pack, `acceptance/programme/T9.toml` and T9's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T9.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 47 live v4 packages that name T9 TOGAF ADM capability: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T9.toml`; the work is the 47 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T9`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\n- blocked-by: T1, T3 and P0, the three keys named in `meta.depends_on`. - sequencing: SPEC_V2 \u00a712 states that T9 and T10 follow T1 and T3 and may run in parallel once T1 and T3 exist. - acceptance-blocked-by: the tranche-4 exit criteria, which require every project in tranche 4 \u2014 S05, S07, S09, T10, T14, T16, T4 and T9 \u2014 to meet its acceptance with published evidence before the review records continue, pause or stop. - blocks: the delivery projects that need a live contract and a compliance review before design and delivery, because T9 is where that obligation is defined.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.722409Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22416-a1c5-717e-87f5-28dddce0b995",
      "document_id": "01a22416-a1c5-717e-87f5-28dddce0b995",
      "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458"
    },
    "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
    "size_bytes": 3038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:57.877019Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3038,
  "status": "active",
  "title": "Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:57.877019Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Independent\n\nThe slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T9's content pack, `acceptance/programme/T9.toml` and T9's record rows on the #854 lane.\n\n## Negotiable\n\nThe outcome is fixed by the gate in `acceptance/programme/T9.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.\n\n## Valuable\n\nThe rework removes the 47 live v4 packages that name T9 TOGAF ADM capability: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.\n\n## Estimable\n\nThe baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T9.toml`; the work is the 47 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.\n\n## Small\n\nOne project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.\n\n## Testable\n\nEvery criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T9`, the content checker, and the live snapshot. None is a prose assertion.\n\n## Dependencies\n\n- blocked-by: T1, T3 and P0, the three keys named in `meta.depends_on`. - sequencing: SPEC_V2 \u00a712 states that T9 and T10 follow T1 and T3 and may run in parallel once T1 and T3 exist. - acceptance-blocked-by: the tranche-4 exit criteria, which require every project in tranche 4 \u2014 S05, S07, S09, T10, T14, T16, T4 and T9 \u2014 to meet its acceptance with published evidence before the review records continue, pause or stop. - blocks: the delivery projects that need a live contract and a compliance review before design and delivery, because T9 is where that obligation is defined.\n\n## Notes\n\n- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.\n- This section was added from the standard's optional set on 2026-12-04 (#1491).\n",
  "card_id": null,
  "category": "definition-of-ready",
  "content_hash": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.722409Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
  "kind": "document",
  "meta": {
    "category": "definition-of-ready",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-ready",
      "claim_id": "output:01a22416-a1c5-717e-87f5-28dddce0b995",
      "document_id": "01a22416-a1c5-717e-87f5-28dddce0b995",
      "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458"
    },
    "sha256": "2f38d4b907ace0ad05187681a94990516c64fbb39d0dad4ad06c538ec7b7c458",
    "size_bytes": 3038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:57.877019Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3038,
  "status": "active",
  "title": "Definition of ready \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:57.877019Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for P0 is fifteen deliverables on the programme track: the seven A\u2013D artefacts the record already carries and the eight E\u2013H artefacts this rework creates on 2026-11-26. Each is an approved row carrying its standard key and a published body; the owner is the programme architect under the standing rework delegation, and the Architecture Board reviews the set.\n\n## Entries\n\nThe catalogue is the project's approved artefact rows: the stakeholder map, the driver/goal/objective and requirements catalogues, the solution concept, the business capability map, the data entity and technology standards catalogues, the gap analysis, the candidate solutions catalogue, the project context and benefits diagrams, the implementation and migration plan, the compliance assessment, the architecture change request catalogue and the architecture requirements catalogue.\n\n## Links\n\nThe artefact links are the typed edges the pack declares: requirements to the stakeholder map, the solution concept to the requirements, the capability map to the solution concept, the gap analysis to the requirements, the candidate solutions to the gap analysis, and the change and compliance catalogues to the plan. They are written by architecture.artifacts_link and read back through architecture.artifacts_links; an artefact with no link is refused as an orphan.\n\n## Document\n\nEvery artefact's body is published as a document of category architecture-artifact-instance dated 2026-11-26, and the four TOGAF deliverables (benefits diagram, candidate solutions, project context diagram and gap analysis) are also published under their own categories. This index is the document the standard's architecture-artifact package reads; the artefact rows above are its entries.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.608430Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e744-7076-a111-850acf5f2a71",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a22689-2101-7399-810c-637538544665",
      "document_id": "01a22689-2101-7399-810c-637538544665",
      "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623"
    },
    "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
    "size_bytes": 1841
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.089547Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1841,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.089547Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)\n\n## Metadata\n\nThe artefact set for P0 is fifteen deliverables on the programme track: the seven A\u2013D artefacts the record already carries and the eight E\u2013H artefacts this rework creates on 2026-11-26. Each is an approved row carrying its standard key and a published body; the owner is the programme architect under the standing rework delegation, and the Architecture Board reviews the set.\n\n## Entries\n\nThe catalogue is the project's approved artefact rows: the stakeholder map, the driver/goal/objective and requirements catalogues, the solution concept, the business capability map, the data entity and technology standards catalogues, the gap analysis, the candidate solutions catalogue, the project context and benefits diagrams, the implementation and migration plan, the compliance assessment, the architecture change request catalogue and the architecture requirements catalogue.\n\n## Links\n\nThe artefact links are the typed edges the pack declares: requirements to the stakeholder map, the solution concept to the requirements, the capability map to the solution concept, the gap analysis to the requirements, the candidate solutions to the gap analysis, and the change and compliance catalogues to the plan. They are written by architecture.artifacts_link and read back through architecture.artifacts_links; an artefact with no link is refused as an orphan.\n\n## Document\n\nEvery artefact's body is published as a document of category architecture-artifact-instance dated 2026-11-26, and the four TOGAF deliverables (benefits diagram, candidate solutions, project context diagram and gap analysis) are also published under their own categories. This index is the document the standard's architecture-artifact package reads; the artefact rows above are its entries.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:52.608430Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e744-7076-a111-850acf5f2a71",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a22689-2101-7399-810c-637538544665",
      "document_id": "01a22689-2101-7399-810c-637538544665",
      "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623"
    },
    "sha256": "ab1e83b5b850b8c8334ecbf1d2f511901c858509c63a5d8e2d9c383f1fcd2623",
    "size_bytes": 1841
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.089547Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1841,
  "status": "active",
  "title": "Architecture Artefact Index \u2014 P0 (retrospective, 2026-11-26)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.089547Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Current state\n\nThe typed artefact repository, the phase-gated lifecycle, contracts, compliance and waivers, board and governance, maturity and skills, the architecture project type and the retrospective assembly. The data the design owns is catalogued in the Data Entity/Data Component Catalog: artefact, baseline, compliance review, contract, gate, output, project, tranche.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One typed artefact standard and repository; D2 An executable refusal at the gate; D3 Contracts carry a live or superseded state and an approval; D4 One level per review; D5 Every waiver names an owner and a review date; D6 Exactly one change or kata; D7 One stated precedence for status; D8 Dated assessments with named dimensions. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T9-R1: The plan fragment and the measured status are never reconciled \u2014 The row records meta.plan_status: draft against meta.measured_status: built, and the plan path docs/SPEC_V2.md#12 is a draft fragment rather than a standalone plan file; the charter, the evidence Gap and the Phase-G review all carry that difference as open rather than resolved. A reader can therefore mistake the draft plan for an accepted one.\n- T9-R2: The phase gate's refusal is declared but has no measured runtime run \u2014 The gate in the project meta and the seven approved A\u2013D artefacts are exercised in the record, but no runtime run of the /design/adm surface or of adm.spec.ts is in the facts, and the Business Capability Map records that no runtime run of the phase gates is recorded. A production phase could therefore pass a gate that has never refused anything outside this pack's checker.\n\n## Dependency map\n\nT1, T3, P0 \u2192 T9. T9 supplies: Sponsoring group; Architecture Board (conveyor-architecture-board); Programme architect (conveyor-e2e); Programme approver (conveyor-approver); Tranche-4 delivery teams. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.276953Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22416-c547-756f-9b87-9b0efc888acc",
      "document_id": "01a22416-c547-756f-9b87-9b0efc888acc",
      "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900"
    },
    "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
    "size_bytes": 2314
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:58.008005Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2314,
  "status": "active",
  "title": "Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.008005Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)\n\n## Current state\n\nThe typed artefact repository, the phase-gated lifecycle, contracts, compliance and waivers, board and governance, maturity and skills, the architecture project type and the retrospective assembly. The data the design owns is catalogued in the Data Entity/Data Component Catalog: artefact, baseline, compliance review, contract, gate, output, project, tranche.\n\n## Options considered\n\nThe Driver/Goal/Objective Catalog records the options the slice settled: D1 One typed artefact standard and repository; D2 An executable refusal at the gate; D3 Contracts carry a live or superseded state and an approval; D4 One level per review; D5 Every waiver names an owner and a review date; D6 Exactly one change or kata; D7 One stated precedence for status; D8 Dated assessments with named dimensions. The rejected alternative is consistently a second implementation \u2014 a second store, registry or write path \u2014 because the gate is read from the single record this slice already owns.\n\n## Risks\n\n- T9-R1: The plan fragment and the measured status are never reconciled \u2014 The row records meta.plan_status: draft against meta.measured_status: built, and the plan path docs/SPEC_V2.md#12 is a draft fragment rather than a standalone plan file; the charter, the evidence Gap and the Phase-G review all carry that difference as open rather than resolved. A reader can therefore mistake the draft plan for an accepted one.\n- T9-R2: The phase gate's refusal is declared but has no measured runtime run \u2014 The gate in the project meta and the seven approved A\u2013D artefacts are exercised in the record, but no runtime run of the /design/adm surface or of adm.spec.ts is in the facts, and the Business Capability Map records that no runtime run of the phase gates is recorded. A production phase could therefore pass a gate that has never refused anything outside this pack's checker.\n\n## Dependency map\n\nT1, T3, P0 \u2192 T9. T9 supplies: Sponsoring group; Architecture Board (conveyor-architecture-board); Programme architect (conveyor-e2e); Programme approver (conveyor-approver); Tranche-4 delivery teams. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:51.276953Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a22416-c547-756f-9b87-9b0efc888acc",
      "document_id": "01a22416-c547-756f-9b87-9b0efc888acc",
      "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900"
    },
    "sha256": "abbb34c83f32e84037b2e06252e5643d6c7f15ea08db77e687e480027803c900",
    "size_bytes": 2314
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
  "publish_requested_at": "2026-12-14T17:13:58.008005Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2314,
  "status": "active",
  "title": "Architecture Analysis \u2014 T9 TOGAF ADM capability (retrospective, 2026-11-28)",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.008005Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Delivery Contract\n\n## Commitments\n\nThe Phase F delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` (approved 2026-11-21) commits\nP0 to deliver its definition set under the manifest `acceptance/programme/P0.toml`, with acceptance\nat the PR head and the deployed revision.\n\n## Compliance method\n\nAs recorded in the contract: `acceptance/programme/P0.toml` is run by `scripts/verify-project.py`\nagainst the published snapshot, and a red manifest blocks the closure. The Phase G compliance review\nrecords the resulting level.\n\n## Approval\n\nApproved 2026-11-21 under delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the compliance review\n`01a1fdd7-8227-7441-8f43-385bd3e186fa` records `compliant` against this contract, with the\nacceptance evidence and the seven artefact ids it names.\n",
  "card_id": null,
  "category": "delivery-contract",
  "content_hash": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:53.892235Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
  "kind": "document",
  "meta": {
    "category": "delivery-contract",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "delivery-contract",
      "claim_id": "output:01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "document_id": "01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2"
    },
    "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
    "size_bytes": 790
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.640949Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 790,
  "status": "active",
  "title": "Delivery contract \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.640949Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Delivery Contract\n\n## Commitments\n\nThe Phase F delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` (approved 2026-11-21) commits\nP0 to deliver its definition set under the manifest `acceptance/programme/P0.toml`, with acceptance\nat the PR head and the deployed revision.\n\n## Compliance method\n\nAs recorded in the contract: `acceptance/programme/P0.toml` is run by `scripts/verify-project.py`\nagainst the published snapshot, and a red manifest blocks the closure. The Phase G compliance review\nrecords the resulting level.\n\n## Approval\n\nApproved 2026-11-21 under delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the compliance review\n`01a1fdd7-8227-7441-8f43-385bd3e186fa` records `compliant` against this contract, with the\nacceptance evidence and the seven artefact ids it names.\n",
  "card_id": null,
  "category": "delivery-contract",
  "content_hash": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:53.892235Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
  "kind": "document",
  "meta": {
    "category": "delivery-contract",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "delivery-contract",
      "claim_id": "output:01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "document_id": "01a2268a-8044-74a6-abd6-5e2d575ca4d8",
      "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2"
    },
    "sha256": "d8cfa6753ce3ddb57b4bf25baf75af1eb4f69d604f27751cc131b5cbaf7ddfa2",
    "size_bytes": 790
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:13:58.640949Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 790,
  "status": "active",
  "title": "Delivery contract \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:13:58.640949Z",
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
  "created_at": "2026-12-14T17:14:00.741575Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a22416-8186-77bb-9220-fde3e2e8e8ff as a new version with the same body (sha256 23b3f8fc8c54), then publish 01a2758b-dc9f-74a1-b394-b8df01dd3865 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-078e-78dc-aa25-1ffa92e89a62",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:00.741575Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a22416-8186-77bb-9220-fde3e2e8e8ff as a new version with the same body (sha256 23b3f8fc8c54), then publish 01a2758b-dc9f-74a1-b394-b8df01dd3865 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-078e-78dc-aa25-1ffa92e89a62",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-dc9f-74a1-b394-b8df01dd3865",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-dc9f-74a1-b394-b8df01dd3865",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture design\n\n## Context and boundary\n\nP0 owns the programme's definition, not an application component: its design boundary is the set of\npublished definition documents, the two approved contracts and the scope baseline. It must not\nduplicate the architecture artefact standard (owned by the architecture service) or the delivery\ncontract of any later project.\n\n## Aggregates, tables and actions\n\nThe record's own rows are the design: `project` (P0, closed), `baseline` (scope, approved),\n`architecture_contract` (2: SoAW and delivery contract), `architecture_compliance_review` (1,\nlevel `compliant`), `wbs_deliverable` (1 accepted), `register_item` (11: 1 issue, 10 changes) and\nthe published `document` rows for the 21 declared outputs. The actions that wrote them are the\nprogramme record's own: `projects.programme_meta`, `projects.baseline`, `architecture.contracts_*`,\n`compliance.reviews_create`, `registers.create`, `wbs.*` and `documents.compose|publish`.\n\n## Decisions\n\n- The definition set is delivered as published documents under P0, not as a separate microsite.\n- The two contracts are the Phase A statement of architecture work and the Phase F delivery contract.\n- The project closes on a green manifest (`acceptance/programme/P0.toml`) and a distinct approver.\n\n## Acceptance\n\n`acceptance/programme/P0.toml` green against the live record at the published SHA; the\ncompliance review records `compliant` against the delivery contract.\n\n## Architecture artefacts\n\nThe 14 recorded artefacts for P0 (kinds recorded in `architecture.artifacts`) and the published\narchitecture-artifact index (`Architecture Artefact Index \u2014 P0`), plus the Phase A/F contracts they\ntrace to.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:55.202721Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2268a-6862-754c-992e-e558bc840dda",
      "document_id": "01a2268a-6862-754c-992e-e558bc840dda",
      "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a"
    },
    "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
    "size_bytes": 1696
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:00.818461Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1696,
  "status": "active",
  "title": "Architecture design \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:00.818461Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture design\n\n## Context and boundary\n\nP0 owns the programme's definition, not an application component: its design boundary is the set of\npublished definition documents, the two approved contracts and the scope baseline. It must not\nduplicate the architecture artefact standard (owned by the architecture service) or the delivery\ncontract of any later project.\n\n## Aggregates, tables and actions\n\nThe record's own rows are the design: `project` (P0, closed), `baseline` (scope, approved),\n`architecture_contract` (2: SoAW and delivery contract), `architecture_compliance_review` (1,\nlevel `compliant`), `wbs_deliverable` (1 accepted), `register_item` (11: 1 issue, 10 changes) and\nthe published `document` rows for the 21 declared outputs. The actions that wrote them are the\nprogramme record's own: `projects.programme_meta`, `projects.baseline`, `architecture.contracts_*`,\n`compliance.reviews_create`, `registers.create`, `wbs.*` and `documents.compose|publish`.\n\n## Decisions\n\n- The definition set is delivered as published documents under P0, not as a separate microsite.\n- The two contracts are the Phase A statement of architecture work and the Phase F delivery contract.\n- The project closes on a green manifest (`acceptance/programme/P0.toml`) and a distinct approver.\n\n## Acceptance\n\n`acceptance/programme/P0.toml` green against the live record at the published SHA; the\ncompliance review records `compliant` against the delivery contract.\n\n## Architecture artefacts\n\nThe 14 recorded artefacts for P0 (kinds recorded in `architecture.artifacts`) and the published\narchitecture-artifact index (`Architecture Artefact Index \u2014 P0`), plus the Phase A/F contracts they\ntrace to.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:13:55.202721Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2268a-6862-754c-992e-e558bc840dda",
      "document_id": "01a2268a-6862-754c-992e-e558bc840dda",
      "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a"
    },
    "sha256": "cb969b65e1ac00f7013b24b895ee22d3cbfebe2db3447a785eee783ea40bcc1a",
    "size_bytes": 1696
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:00.818461Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1696,
  "status": "active",
  "title": "Architecture design \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:00.818461Z",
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
  "created_at": "2026-12-14T17:14:03.211555Z",
  "decisions": [],
  "description": "Re-author the project-brief output 01a22689-192c-7299-803c-f26012a8429c as a new version with the same body (sha256 5f94d5ce855f), then publish 01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1147-7952-a913-a7f767703e70",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:03.211555Z",
  "decisions": [],
  "description": "Re-author the project-brief output 01a22689-192c-7299-803c-f26012a8429c as a new version with the same body (sha256 5f94d5ce855f), then publish 01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1147-7952-a913-a7f767703e70",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:03.409924Z",
  "decisions": [],
  "description": "Re-author the change-control output 01a2268a-707f-700b-9208-44d166a3933e as a new version with the same body (sha256 401f7ffa4599), then publish 01a2758b-e5f7-7417-b090-cf093e7218e5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1202-78ba-beac-ec93b781dd42",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e5f7-7417-b090-cf093e7218e5",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:03.409924Z",
  "decisions": [],
  "description": "Re-author the change-control output 01a2268a-707f-700b-9208-44d166a3933e as a new version with the same body (sha256 401f7ffa4599), then publish 01a2758b-e5f7-7417-b090-cf093e7218e5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1202-78ba-beac-ec93b781dd42",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e5f7-7417-b090-cf093e7218e5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e5f7-7417-b090-cf093e7218e5",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:03.464092Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a22416-90c8-72a8-b9de-24306d98a3d1 as a new version with the same body (sha256 a0616394ecd3), then publish 01a2758b-e27a-7059-a695-26bb6fe9c05e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1253-7b23-846c-b97ff32d4f14",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:03.464092Z",
  "decisions": [],
  "description": "Re-author the acceptance-criteria output 01a22416-90c8-72a8-b9de-24306d98a3d1 as a new version with the same body (sha256 a0616394ecd3), then publish 01a2758b-e27a-7059-a695-26bb6fe9c05e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1253-7b23-846c-b97ff32d4f14",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e27a-7059-a695-26bb6fe9c05e",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e27a-7059-a695-26bb6fe9c05e",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.329402Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a22416-b279-748a-9616-573a86a2f540 as a new version with the same body (sha256 08548c49fb4d), then publish 01a2758b-e363-7486-94a9-02c6116af7ff under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-15ac-7530-b53d-993e791b0b7e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e363-7486-94a9-02c6116af7ff",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.329402Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a22416-b279-748a-9616-573a86a2f540 as a new version with the same body (sha256 08548c49fb4d), then publish 01a2758b-e363-7486-94a9-02c6116af7ff under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-15ac-7530-b53d-993e791b0b7e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e363-7486-94a9-02c6116af7ff",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e363-7486-94a9-02c6116af7ff",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.437769Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a22416-c547-756f-9b87-9b0efc888acc as a new version with the same body (sha256 abbb34c83f32), then publish 01a2758b-e20d-7163-864c-716ef1c8e016 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1627-7c2b-ba96-ece74f68f04d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e20d-7163-864c-716ef1c8e016",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.437769Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a22416-c547-756f-9b87-9b0efc888acc as a new version with the same body (sha256 abbb34c83f32), then publish 01a2758b-e20d-7163-864c-716ef1c8e016 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1627-7c2b-ba96-ece74f68f04d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e20d-7163-864c-716ef1c8e016",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e20d-7163-864c-716ef1c8e016",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.470288Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a22416-a1c5-717e-87f5-28dddce0b995 as a new version with the same body (sha256 2f38d4b907ac), then publish 01a2758b-e3c9-71cf-879b-df4135c16653 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1648-7882-8458-304975fc2da6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e3c9-71cf-879b-df4135c16653",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.470288Z",
  "decisions": [],
  "description": "Re-author the definition-of-ready output 01a22416-a1c5-717e-87f5-28dddce0b995 as a new version with the same body (sha256 2f38d4b907ac), then publish 01a2758b-e3c9-71cf-879b-df4135c16653 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1648-7882-8458-304975fc2da6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e3c9-71cf-879b-df4135c16653",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e3c9-71cf-879b-df4135c16653",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:05.041291Z",
  "decisions": [],
  "description": "Re-author the delivery-contract output 01a2268a-8044-74a6-abd6-5e2d575ca4d8 as a new version with the same body (sha256 d8cfa6753ce3), then publish 01a2758b-ec4c-7604-8673-5a35f569a965 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1855-7451-b3b5-1dd5a815f8dd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-ec4c-7604-8673-5a35f569a965",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:05.041291Z",
  "decisions": [],
  "description": "Re-author the delivery-contract output 01a2268a-8044-74a6-abd6-5e2d575ca4d8 as a new version with the same body (sha256 d8cfa6753ce3), then publish 01a2758b-ec4c-7604-8673-5a35f569a965 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-1855-7451-b3b5-1dd5a815f8dd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-ec4c-7604-8673-5a35f569a965",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-ec4c-7604-8673-5a35f569a965",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.382583Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a22689-2101-7399-810c-637538544665 as a new version with the same body (sha256 ab1e83b5b850), then publish 01a2758b-e744-7076-a111-850acf5f2a71 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-15e8-7161-9e82-256963482fca",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e744-7076-a111-850acf5f2a71",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e744-7076-a111-850acf5f2a71",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:04.382583Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a22689-2101-7399-810c-637538544665 as a new version with the same body (sha256 ab1e83b5b850), then publish 01a2758b-e744-7076-a111-850acf5f2a71 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-15e8-7161-9e82-256963482fca",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-e744-7076-a111-850acf5f2a71",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-e744-7076-a111-850acf5f2a71",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:07.677849Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2268a-6862-754c-992e-e558bc840dda as a new version with the same body (sha256 cb969b65e1ac), then publish 01a2758b-f15f-7600-90c6-882ef8e3554c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-22c4-746d-a1d7-89ccd4cdd9a0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-f15f-7600-90c6-882ef8e3554c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:07.677849Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2268a-6862-754c-992e-e558bc840dda as a new version with the same body (sha256 cb969b65e1ac), then publish 01a2758b-f15f-7600-90c6-882ef8e3554c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-22c4-746d-a1d7-89ccd4cdd9a0",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758b-f15f-7600-90c6-882ef8e3554c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758b-f15f-7600-90c6-882ef8e3554c",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Inception analysis\n\n## Current state\n\nP0 is the programme-definition project of the conveyor buildout: it owns the definition set the\nlater tranches build against \u2014 the vision, the blueprint, the business case, the programme plan, the\ngovernance and the 21 declared outputs in `meta.expected_outputs`. The live record shows the project\n**closed** (version 16) with a scope baseline approved by `conveyor-approver` on 2026-11-21 and a\ntranche-0 review recorded. The capability exists; what this analysis records is what already exists\nbefore any further build.\n\n## Reuse sources\n\n- The definition set itself: `docs/plans/P0-programme-definition.md` and the 21 published outputs\n  under P0 (vision, blueprint, business-case, programme-plan, governance, reuse-map, brief-template,\n  architecture-analysis, benefit profiles and map, projects-dossier, tranche plan and review,\n  benefits strategy, realization plan, stakeholder profiles, architecture principles, adm-profile,\n  artifact standard, maturity and skills assessments).\n- The recorded contracts: `statement_of_architecture_work` (Phase A, approved 2026-11-21) and\n  `delivery_contract` (Phase F, approved 2026-11-21).\n- The scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the WBS deliverable\n  `01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7`.\n\n## Build vs reuse\n\nReuse: the whole definition set and both contracts. Build: nothing new \u2014 this document is the\nreconstituted inception analysis the v4 standard requires, derived from the record rather than a new\ncapability.\n\n## Risks\n\n- The definition set's age: most of it predates the v4 standard, so its sections are being evidenced\n  by the tranches 0\u20132 rework rather than re-authored wholesale.\n- Record hygiene: the register carries a leftover probe row (`schema probe \u2014 delete me`) that must be\n  removed before the closure evidence is read as clean.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:09.355112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-28b4-7572-b92f-a49c33755616",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "document_id": "01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee"
    },
    "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
    "size_bytes": 1871
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1871,
  "status": "active",
  "title": "Inception analysis \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:09.355112Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inception analysis\n\n## Current state\n\nP0 is the programme-definition project of the conveyor buildout: it owns the definition set the\nlater tranches build against \u2014 the vision, the blueprint, the business case, the programme plan, the\ngovernance and the 21 declared outputs in `meta.expected_outputs`. The live record shows the project\n**closed** (version 16) with a scope baseline approved by `conveyor-approver` on 2026-11-21 and a\ntranche-0 review recorded. The capability exists; what this analysis records is what already exists\nbefore any further build.\n\n## Reuse sources\n\n- The definition set itself: `docs/plans/P0-programme-definition.md` and the 21 published outputs\n  under P0 (vision, blueprint, business-case, programme-plan, governance, reuse-map, brief-template,\n  architecture-analysis, benefit profiles and map, projects-dossier, tranche plan and review,\n  benefits strategy, realization plan, stakeholder profiles, architecture principles, adm-profile,\n  artifact standard, maturity and skills assessments).\n- The recorded contracts: `statement_of_architecture_work` (Phase A, approved 2026-11-21) and\n  `delivery_contract` (Phase F, approved 2026-11-21).\n- The scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the WBS deliverable\n  `01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7`.\n\n## Build vs reuse\n\nReuse: the whole definition set and both contracts. Build: nothing new \u2014 this document is the\nreconstituted inception analysis the v4 standard requires, derived from the record rather than a new\ncapability.\n\n## Risks\n\n- The definition set's age: most of it predates the v4 standard, so its sections are being evidenced\n  by the tranches 0\u20132 rework rather than re-authored wholesale.\n- Record hygiene: the register carries a leftover probe row (`schema probe \u2014 delete me`) that must be\n  removed before the closure evidence is read as clean.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:09.355112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-28b4-7572-b92f-a49c33755616",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "document_id": "01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee"
    },
    "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
    "size_bytes": 1871
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1871,
  "status": "active",
  "title": "Inception analysis \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:09.355112Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Definition of done \u2014 S00\n\n## Acceptance criteria\n\nThe gate recorded in the manifest: \"The A\u2013D artefacts, the closure review and the declared outputs\nexist; the project re-closes through the one gate.\" Every one of the 14 checks runs and passes.\n\n## Evidence at completion\n\n`docs/evidence/rework/S00.json` \u2014 the green receipt (2026-11-26, 15 checks, 0 failures) \u2014 plus the\npublished A\u2013D artefacts, the closure review and the declared outputs under S00.\n\n## Repo gate\n\nThe repo gate is the PR's `ci-public` and `preflight.yml`; the manifest's command checks shell through\n`scripts/programme-record.py --check` against the published snapshot.\n\n## Merge and closure\n\nMerged through the one gate; the closure gate was decided by an approver other than its requester\n(check `S00-closure-gate`), and the scope baseline approved (`S00-baseline`).\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.299531Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3424-7476-9344-ef300c8b946f",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a226a9-0dd0-736a-bd72-ef5537e84718",
      "document_id": "01a226a9-0dd0-736a-bd72-ef5537e84718",
      "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2"
    },
    "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
    "size_bytes": 851
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 851,
  "status": "active",
  "title": "Definition of done \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.299531Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 S00\n\n## Acceptance criteria\n\nThe gate recorded in the manifest: \"The A\u2013D artefacts, the closure review and the declared outputs\nexist; the project re-closes through the one gate.\" Every one of the 14 checks runs and passes.\n\n## Evidence at completion\n\n`docs/evidence/rework/S00.json` \u2014 the green receipt (2026-11-26, 15 checks, 0 failures) \u2014 plus the\npublished A\u2013D artefacts, the closure review and the declared outputs under S00.\n\n## Repo gate\n\nThe repo gate is the PR's `ci-public` and `preflight.yml`; the manifest's command checks shell through\n`scripts/programme-record.py --check` against the published snapshot.\n\n## Merge and closure\n\nMerged through the one gate; the closure gate was decided by an approver other than its requester\n(check `S00-closure-gate`), and the scope baseline approved (`S00-baseline`).\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.299531Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3424-7476-9344-ef300c8b946f",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a226a9-0dd0-736a-bd72-ef5537e84718",
      "document_id": "01a226a9-0dd0-736a-bd72-ef5537e84718",
      "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2"
    },
    "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
    "size_bytes": 851
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 851,
  "status": "active",
  "title": "Definition of done \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.299531Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# User stories \u2014 S00\n\n## Personas\n\n- The **programme office** (SRO and PMO): needs a signed parity baseline so the buildout ports only used surface.\n- The **S00 delivery lead**: owns the measurement and the signed `parity/parity.yaml`.\n- The **architect of the later slices** (S02\u2013S14): consumes the parity ids as `parity_ids` and gates S14 on 100 % of `used`.\n\n## Stories\n\n- As the programme office, I want the used surface of fr, RM, Planka and n8n measured from durable and sampled evidence, so that zero-usage features are dropped rather than ported.\n- As the S00 delivery lead, I want one signed `parity/parity.yaml`, so that every later slice consumes the same ids.\n- As the architect, I want the parity ids to be the only source of `parity_ids`, so that S14's gate can require 100 % of `used`.\n\n## Scenarios\n\n```gherkin\nScenario: the usage inventory is measured\n  Given the source systems' durable and sampled evidence\n  When S00 records which operations are actually used\n  Then the inventory names each used operation and its evidence\n\nScenario: the parity baseline is signed\n  Given the measured inventory\n  When the programme office signs it\n  Then `parity/parity.yaml` carries every used id and no zero-usage feature is carried forward\n\nScenario: the later slices consume one source\n  Given the signed parity file\n  When a slice cites `parity_ids`\n  Then it cites the signed file, not a private list\n```\n\n## Verify\n\n`acceptance/programme/S00.toml` \u2014 14 checks; the green receipt is `docs/evidence/rework/S00.json`\n(2026-11-26). The gate: the A\u2013D artefacts, the closure review and the declared outputs exist, and the\nproject re-closes through the one gate.\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.205940Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a226a9-1d46-7305-a250-ffd36cdb820c",
      "document_id": "01a226a9-1d46-7305-a250-ffd36cdb820c",
      "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b"
    },
    "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
    "size_bytes": 1676
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1676,
  "status": "active",
  "title": "User stories \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.205940Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 S00\n\n## Personas\n\n- The **programme office** (SRO and PMO): needs a signed parity baseline so the buildout ports only used surface.\n- The **S00 delivery lead**: owns the measurement and the signed `parity/parity.yaml`.\n- The **architect of the later slices** (S02\u2013S14): consumes the parity ids as `parity_ids` and gates S14 on 100 % of `used`.\n\n## Stories\n\n- As the programme office, I want the used surface of fr, RM, Planka and n8n measured from durable and sampled evidence, so that zero-usage features are dropped rather than ported.\n- As the S00 delivery lead, I want one signed `parity/parity.yaml`, so that every later slice consumes the same ids.\n- As the architect, I want the parity ids to be the only source of `parity_ids`, so that S14's gate can require 100 % of `used`.\n\n## Scenarios\n\n```gherkin\nScenario: the usage inventory is measured\n  Given the source systems' durable and sampled evidence\n  When S00 records which operations are actually used\n  Then the inventory names each used operation and its evidence\n\nScenario: the parity baseline is signed\n  Given the measured inventory\n  When the programme office signs it\n  Then `parity/parity.yaml` carries every used id and no zero-usage feature is carried forward\n\nScenario: the later slices consume one source\n  Given the signed parity file\n  When a slice cites `parity_ids`\n  Then it cites the signed file, not a private list\n```\n\n## Verify\n\n`acceptance/programme/S00.toml` \u2014 14 checks; the green receipt is `docs/evidence/rework/S00.json`\n(2026-11-26). The gate: the A\u2013D artefacts, the closure review and the declared outputs exist, and the\nproject re-closes through the one gate.\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.205940Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a226a9-1d46-7305-a250-ffd36cdb820c",
      "document_id": "01a226a9-1d46-7305-a250-ffd36cdb820c",
      "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b"
    },
    "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
    "size_bytes": 1676
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1676,
  "status": "active",
  "title": "User stories \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.205940Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Project Baseline\n\n## Scope\n\nThe scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` was approved by `conveyor-approver` on\n2026-11-21 and is frozen (`snapshot.frozen = true`). It carries the project's register snapshot and\nthe 21 declared outputs; every change row cites it.\n\n## Schedule\n\nNo schedule baseline row exists for P0 in the live record. Explicit absence: the tranche plan and\nthe tranche-0 review carry the programme's schedule at programme level, and the closure gate did not\nrequire a project-level schedule baseline for a definition project.\n\n## Cost\n\nNo cost baseline row exists for P0. Explicit absence: the programme carries no token-spend KPI\n(owner decision 2026-11-25), and a cost baseline for the definition project would have no measure to\nrecord.\n\n## Approval\n\nScope: approved by `conveyor-approver` (approval recorded on the baseline row). Schedule and cost:\nabsent, as recorded above; the closure review records the scope baseline as the approved baseline of\nrecord.\n",
  "card_id": null,
  "category": "project-baseline",
  "content_hash": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.314242Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
  "kind": "document",
  "meta": {
    "category": "project-baseline",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-baseline",
      "claim_id": "output:01a2268a-9032-7223-8b76-29c956388794",
      "document_id": "01a2268a-9032-7223-8b76-29c956388794",
      "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259"
    },
    "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
    "size_bytes": 996
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 996,
  "status": "active",
  "title": "Project baseline \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.314242Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project Baseline\n\n## Scope\n\nThe scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` was approved by `conveyor-approver` on\n2026-11-21 and is frozen (`snapshot.frozen = true`). It carries the project's register snapshot and\nthe 21 declared outputs; every change row cites it.\n\n## Schedule\n\nNo schedule baseline row exists for P0 in the live record. Explicit absence: the tranche plan and\nthe tranche-0 review carry the programme's schedule at programme level, and the closure gate did not\nrequire a project-level schedule baseline for a definition project.\n\n## Cost\n\nNo cost baseline row exists for P0. Explicit absence: the programme carries no token-spend KPI\n(owner decision 2026-11-25), and a cost baseline for the definition project would have no measure to\nrecord.\n\n## Approval\n\nScope: approved by `conveyor-approver` (approval recorded on the baseline row). Schedule and cost:\nabsent, as recorded above; the closure review records the scope baseline as the approved baseline of\nrecord.\n",
  "card_id": null,
  "category": "project-baseline",
  "content_hash": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.314242Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
  "kind": "document",
  "meta": {
    "category": "project-baseline",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-baseline",
      "claim_id": "output:01a2268a-9032-7223-8b76-29c956388794",
      "document_id": "01a2268a-9032-7223-8b76-29c956388794",
      "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259"
    },
    "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
    "size_bytes": 996
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 996,
  "status": "active",
  "title": "Project baseline \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.314242Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Statement of Architecture Work\n\n## Assignment\n\nRework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue\n#526), as recorded in the Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c` (approved\n2026-11-21).\n\n## Scope\n\nThe contract's scope: the 21 programme-definition outputs, the charter and scope baseline, the\nbenefit and governance baselines, the tranche-0 record and the closure review.\n\n## Responsibilities\n\nAs recorded: the programme architect is `conveyor-e2e`; the approver is `conveyor-approver`; the\narchitecture board is `conveyor-architecture-board`. Separation of duties holds: the builder does not\napprove its own contract.\n\n## Acceptance criteria\n\n`acceptance/programme/P0.toml` is green against the live record at the published SHA (the contract's\nown acceptance criterion).\n\n## Contract\n\nThe Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c`, approved 2026-11-21, with the\ndelegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the manifest\n`acceptance/programme/P0.toml`.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.155406Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3394-777c-b82a-65666d16a75d",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "document_id": "01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93"
    },
    "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
    "size_bytes": 1039
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1039,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.155406Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work\n\n## Assignment\n\nRework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue\n#526), as recorded in the Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c` (approved\n2026-11-21).\n\n## Scope\n\nThe contract's scope: the 21 programme-definition outputs, the charter and scope baseline, the\nbenefit and governance baselines, the tranche-0 record and the closure review.\n\n## Responsibilities\n\nAs recorded: the programme architect is `conveyor-e2e`; the approver is `conveyor-approver`; the\narchitecture board is `conveyor-architecture-board`. Separation of duties holds: the builder does not\napprove its own contract.\n\n## Acceptance criteria\n\n`acceptance/programme/P0.toml` is green against the live record at the published SHA (the contract's\nown acceptance criterion).\n\n## Contract\n\nThe Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c`, approved 2026-11-21, with the\ndelegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the manifest\n`acceptance/programme/P0.toml`.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.155406Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3394-777c-b82a-65666d16a75d",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "document_id": "01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93"
    },
    "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
    "size_bytes": 1039
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1039,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.155406Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S01 \u00b7 version: 1 \u00b7 owner: S01 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S01.\n\n## Entries\n\n21 artefact(s) are recorded for S01 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, approved); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff2e-7974-74cd-be6d-377e3c0071a4`, `01a1ff31-30fe-7003-8d62-59278699d128`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S01,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.436511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-6498-767f-b545-6a7eeabbda98",
      "document_id": "01a226aa-6498-767f-b545-6a7eeabbda98",
      "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0"
    },
    "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
    "size_bytes": 1200
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1200,
  "status": "active",
  "title": "Architecture artefact index \u2014 S01",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.436511Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S01 \u00b7 version: 1 \u00b7 owner: S01 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S01.\n\n## Entries\n\n21 artefact(s) are recorded for S01 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, approved); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff2e-7974-74cd-be6d-377e3c0071a4`, `01a1ff31-30fe-7003-8d62-59278699d128`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S01,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.436511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-6498-767f-b545-6a7eeabbda98",
      "document_id": "01a226aa-6498-767f-b545-6a7eeabbda98",
      "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0"
    },
    "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
    "size_bytes": 1200
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1200,
  "status": "active",
  "title": "Architecture artefact index \u2014 S01",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.436511Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 DESIGN-PUBLISH \u00b7 version: 1 \u00b7 owner: DESIGN-PUBLISH \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: DESIGN-PUBLISH.\n\n## Entries\n\n21 artefact(s) are recorded for DESIGN-PUBLISH (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, approved); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff3c-7aad-7dda-820e-1c7d85fe70a8`, `01a1ff3e-0f21-7e12-888d-1a54e7a90c9d`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for DESIGN-PUBLISH,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.369902Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-26fa-7622-a503-0642650f0882",
      "document_id": "01a226aa-26fa-7622-a503-0642650f0882",
      "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3"
    },
    "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
    "size_bytes": 1339
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1339,
  "status": "active",
  "title": "Architecture artefact index \u2014 DESIGN-PUBLISH",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.369902Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 DESIGN-PUBLISH \u00b7 version: 1 \u00b7 owner: DESIGN-PUBLISH \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: DESIGN-PUBLISH.\n\n## Entries\n\n21 artefact(s) are recorded for DESIGN-PUBLISH (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, approved); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff3c-7aad-7dda-820e-1c7d85fe70a8`, `01a1ff3e-0f21-7e12-888d-1a54e7a90c9d`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for DESIGN-PUBLISH,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.369902Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-26fa-7622-a503-0642650f0882",
      "document_id": "01a226aa-26fa-7622-a503-0642650f0882",
      "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3"
    },
    "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
    "size_bytes": 1339
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1339,
  "status": "active",
  "title": "Architecture artefact index \u2014 DESIGN-PUBLISH",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.369902Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 P0 \u00b7 version: 1 \u00b7 owner: P0 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: P0.\n\n## Entries\n\n14 artefact(s) are recorded for P0 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, superseded); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1fdd2-5041-7f80-8032-3305751d498c`, `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for P0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.386918Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "document_id": "01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6"
    },
    "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
    "size_bytes": 1319
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1319,
  "status": "active",
  "title": "Architecture artefact index \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.386918Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 P0 \u00b7 version: 1 \u00b7 owner: P0 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: P0.\n\n## Entries\n\n14 artefact(s) are recorded for P0 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, superseded); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1fdd2-5041-7f80-8032-3305751d498c`, `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for P0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.386918Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "document_id": "01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6"
    },
    "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
    "size_bytes": 1319
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1319,
  "status": "active",
  "title": "Architecture artefact index \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:12.386918Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S00 \u00b7 version: 1 \u00b7 owner: S00 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S00.\n\n## Entries\n\n21 artefact(s) are recorded for S00 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, approved); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff37-e240-779b-aab5-74a3fa86ecad`, `01a1ff39-4ee0-7ecc-93cc-eeaf21fb9738`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S00,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:16.462763Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-5531-7415-a04e-845b31ae4a05",
      "document_id": "01a226aa-5531-7415-a04e-845b31ae4a05",
      "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399"
    },
    "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
    "size_bytes": 1242
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1242,
  "status": "active",
  "title": "Architecture artefact index \u2014 S00",
  "unit": null,
  "updated_at": "2026-12-14T17:14:16.462763Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S00 \u00b7 version: 1 \u00b7 owner: S00 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S00.\n\n## Entries\n\n21 artefact(s) are recorded for S00 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, approved); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff37-e240-779b-aab5-74a3fa86ecad`, `01a1ff39-4ee0-7ecc-93cc-eeaf21fb9738`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S00,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:16.462763Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-5531-7415-a04e-845b31ae4a05",
      "document_id": "01a226aa-5531-7415-a04e-845b31ae4a05",
      "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399"
    },
    "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
    "size_bytes": 1242
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1242,
  "status": "active",
  "title": "Architecture artefact index \u2014 S00",
  "unit": null,
  "updated_at": "2026-12-14T17:14:16.462763Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Inception analysis\n\n## Current state\n\nP0 is the programme-definition project of the conveyor buildout: it owns the definition set the\nlater tranches build against \u2014 the vision, the blueprint, the business case, the programme plan, the\ngovernance and the 21 declared outputs in `meta.expected_outputs`. The live record shows the project\n**closed** (version 16) with a scope baseline approved by `conveyor-approver` on 2026-11-21 and a\ntranche-0 review recorded. The capability exists; what this analysis records is what already exists\nbefore any further build.\n\n## Reuse sources\n\n- The definition set itself: `docs/plans/P0-programme-definition.md` and the 21 published outputs\n  under P0 (vision, blueprint, business-case, programme-plan, governance, reuse-map, brief-template,\n  architecture-analysis, benefit profiles and map, projects-dossier, tranche plan and review,\n  benefits strategy, realization plan, stakeholder profiles, architecture principles, adm-profile,\n  artifact standard, maturity and skills assessments).\n- The recorded contracts: `statement_of_architecture_work` (Phase A, approved 2026-11-21) and\n  `delivery_contract` (Phase F, approved 2026-11-21).\n- The scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the WBS deliverable\n  `01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7`.\n\n## Build vs reuse\n\nReuse: the whole definition set and both contracts. Build: nothing new \u2014 this document is the\nreconstituted inception analysis the v4 standard requires, derived from the record rather than a new\ncapability.\n\n## Risks\n\n- The definition set's age: most of it predates the v4 standard, so its sections are being evidenced\n  by the tranches 0\u20132 rework rather than re-authored wholesale.\n- Record hygiene: the register carries a leftover probe row (`schema probe \u2014 delete me`) that must be\n  removed before the closure evidence is read as clean.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:09.355112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-28b4-7572-b92f-a49c33755616",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "document_id": "01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee"
    },
    "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
    "size_bytes": 1871
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:16.315978Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1871,
  "status": "active",
  "title": "Inception analysis \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:16.315978Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Inception analysis\n\n## Current state\n\nP0 is the programme-definition project of the conveyor buildout: it owns the definition set the\nlater tranches build against \u2014 the vision, the blueprint, the business case, the programme plan, the\ngovernance and the 21 declared outputs in `meta.expected_outputs`. The live record shows the project\n**closed** (version 16) with a scope baseline approved by `conveyor-approver` on 2026-11-21 and a\ntranche-0 review recorded. The capability exists; what this analysis records is what already exists\nbefore any further build.\n\n## Reuse sources\n\n- The definition set itself: `docs/plans/P0-programme-definition.md` and the 21 published outputs\n  under P0 (vision, blueprint, business-case, programme-plan, governance, reuse-map, brief-template,\n  architecture-analysis, benefit profiles and map, projects-dossier, tranche plan and review,\n  benefits strategy, realization plan, stakeholder profiles, architecture principles, adm-profile,\n  artifact standard, maturity and skills assessments).\n- The recorded contracts: `statement_of_architecture_work` (Phase A, approved 2026-11-21) and\n  `delivery_contract` (Phase F, approved 2026-11-21).\n- The scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` and the WBS deliverable\n  `01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7`.\n\n## Build vs reuse\n\nReuse: the whole definition set and both contracts. Build: nothing new \u2014 this document is the\nreconstituted inception analysis the v4 standard requires, derived from the record rather than a new\ncapability.\n\n## Risks\n\n- The definition set's age: most of it predates the v4 standard, so its sections are being evidenced\n  by the tranches 0\u20132 rework rather than re-authored wholesale.\n- Record hygiene: the register carries a leftover probe row (`schema probe \u2014 delete me`) that must be\n  removed before the closure evidence is read as clean.\n",
  "card_id": null,
  "category": "inception-analysis",
  "content_hash": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:09.355112Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-28b4-7572-b92f-a49c33755616",
  "kind": "document",
  "meta": {
    "category": "inception-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "inception-analysis",
      "claim_id": "output:01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "document_id": "01a2268a-8862-74b2-9a82-ed7b3e9d3df4",
      "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee"
    },
    "sha256": "b8fb1027b3ca6ad2c7fc653b50ee6b13fa98ddfaa199ef6ee08b58c1f8d977ee",
    "size_bytes": 1871
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:16.315978Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1871,
  "status": "active",
  "title": "Inception analysis \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:16.315978Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# User stories \u2014 S00\n\n## Personas\n\n- The **programme office** (SRO and PMO): needs a signed parity baseline so the buildout ports only used surface.\n- The **S00 delivery lead**: owns the measurement and the signed `parity/parity.yaml`.\n- The **architect of the later slices** (S02\u2013S14): consumes the parity ids as `parity_ids` and gates S14 on 100 % of `used`.\n\n## Stories\n\n- As the programme office, I want the used surface of fr, RM, Planka and n8n measured from durable and sampled evidence, so that zero-usage features are dropped rather than ported.\n- As the S00 delivery lead, I want one signed `parity/parity.yaml`, so that every later slice consumes the same ids.\n- As the architect, I want the parity ids to be the only source of `parity_ids`, so that S14's gate can require 100 % of `used`.\n\n## Scenarios\n\n```gherkin\nScenario: the usage inventory is measured\n  Given the source systems' durable and sampled evidence\n  When S00 records which operations are actually used\n  Then the inventory names each used operation and its evidence\n\nScenario: the parity baseline is signed\n  Given the measured inventory\n  When the programme office signs it\n  Then `parity/parity.yaml` carries every used id and no zero-usage feature is carried forward\n\nScenario: the later slices consume one source\n  Given the signed parity file\n  When a slice cites `parity_ids`\n  Then it cites the signed file, not a private list\n```\n\n## Verify\n\n`acceptance/programme/S00.toml` \u2014 14 checks; the green receipt is `docs/evidence/rework/S00.json`\n(2026-11-26). The gate: the A\u2013D artefacts, the closure review and the declared outputs exist, and the\nproject re-closes through the one gate.\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.205940Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a226a9-1d46-7305-a250-ffd36cdb820c",
      "document_id": "01a226a9-1d46-7305-a250-ffd36cdb820c",
      "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b"
    },
    "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
    "size_bytes": 1676
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:19.345080Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1676,
  "status": "active",
  "title": "User stories \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.345080Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# User stories \u2014 S00\n\n## Personas\n\n- The **programme office** (SRO and PMO): needs a signed parity baseline so the buildout ports only used surface.\n- The **S00 delivery lead**: owns the measurement and the signed `parity/parity.yaml`.\n- The **architect of the later slices** (S02\u2013S14): consumes the parity ids as `parity_ids` and gates S14 on 100 % of `used`.\n\n## Stories\n\n- As the programme office, I want the used surface of fr, RM, Planka and n8n measured from durable and sampled evidence, so that zero-usage features are dropped rather than ported.\n- As the S00 delivery lead, I want one signed `parity/parity.yaml`, so that every later slice consumes the same ids.\n- As the architect, I want the parity ids to be the only source of `parity_ids`, so that S14's gate can require 100 % of `used`.\n\n## Scenarios\n\n```gherkin\nScenario: the usage inventory is measured\n  Given the source systems' durable and sampled evidence\n  When S00 records which operations are actually used\n  Then the inventory names each used operation and its evidence\n\nScenario: the parity baseline is signed\n  Given the measured inventory\n  When the programme office signs it\n  Then `parity/parity.yaml` carries every used id and no zero-usage feature is carried forward\n\nScenario: the later slices consume one source\n  Given the signed parity file\n  When a slice cites `parity_ids`\n  Then it cites the signed file, not a private list\n```\n\n## Verify\n\n`acceptance/programme/S00.toml` \u2014 14 checks; the green receipt is `docs/evidence/rework/S00.json`\n(2026-11-26). The gate: the A\u2013D artefacts, the closure review and the declared outputs exist, and the\nproject re-closes through the one gate.\n",
  "card_id": null,
  "category": "user-stories",
  "content_hash": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.205940Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "kind": "document",
  "meta": {
    "category": "user-stories",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "user-stories",
      "claim_id": "output:01a226a9-1d46-7305-a250-ffd36cdb820c",
      "document_id": "01a226a9-1d46-7305-a250-ffd36cdb820c",
      "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b"
    },
    "sha256": "229d4a375819b69c1333678b3bdbb47ac340b27236110ff40a59291e1edfef7b",
    "size_bytes": 1676
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:19.345080Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1676,
  "status": "active",
  "title": "User stories \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.345080Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Statement of Architecture Work\n\n## Assignment\n\nRework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue\n#526), as recorded in the Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c` (approved\n2026-11-21).\n\n## Scope\n\nThe contract's scope: the 21 programme-definition outputs, the charter and scope baseline, the\nbenefit and governance baselines, the tranche-0 record and the closure review.\n\n## Responsibilities\n\nAs recorded: the programme architect is `conveyor-e2e`; the approver is `conveyor-approver`; the\narchitecture board is `conveyor-architecture-board`. Separation of duties holds: the builder does not\napprove its own contract.\n\n## Acceptance criteria\n\n`acceptance/programme/P0.toml` is green against the live record at the published SHA (the contract's\nown acceptance criterion).\n\n## Contract\n\nThe Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c`, approved 2026-11-21, with the\ndelegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the manifest\n`acceptance/programme/P0.toml`.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.155406Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3394-777c-b82a-65666d16a75d",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "document_id": "01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93"
    },
    "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
    "size_bytes": 1039
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:19.370084Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1039,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.370084Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Statement of Architecture Work\n\n## Assignment\n\nRework the programme definition project P0 by the reconstituted MSP/TOGAF lifecycle (U5a, issue\n#526), as recorded in the Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c` (approved\n2026-11-21).\n\n## Scope\n\nThe contract's scope: the 21 programme-definition outputs, the charter and scope baseline, the\nbenefit and governance baselines, the tranche-0 record and the closure review.\n\n## Responsibilities\n\nAs recorded: the programme architect is `conveyor-e2e`; the approver is `conveyor-approver`; the\narchitecture board is `conveyor-architecture-board`. Separation of duties holds: the builder does not\napprove its own contract.\n\n## Acceptance criteria\n\n`acceptance/programme/P0.toml` is green against the live record at the published SHA (the contract's\nown acceptance criterion).\n\n## Contract\n\nThe Phase A contract `01a1fdd2-5041-7f80-8032-3305751d498c`, approved 2026-11-21, with the\ndelegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the manifest\n`acceptance/programme/P0.toml`.\n",
  "card_id": null,
  "category": "statement-of-architecture-work",
  "content_hash": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.155406Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3394-777c-b82a-65666d16a75d",
  "kind": "document",
  "meta": {
    "category": "statement-of-architecture-work",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "statement-of-architecture-work",
      "claim_id": "output:01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "document_id": "01a2268a-a7de-7296-9fc5-4fd82bbd14b8",
      "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93"
    },
    "sha256": "62f196d59a8ccf7f436bd69078231e57d7ae04837d5438ccd7ccced59e2ccc93",
    "size_bytes": 1039
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:19.370084Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1039,
  "status": "active",
  "title": "Statement of Architecture Work \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.370084Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Definition of done \u2014 S00\n\n## Acceptance criteria\n\nThe gate recorded in the manifest: \"The A\u2013D artefacts, the closure review and the declared outputs\nexist; the project re-closes through the one gate.\" Every one of the 14 checks runs and passes.\n\n## Evidence at completion\n\n`docs/evidence/rework/S00.json` \u2014 the green receipt (2026-11-26, 15 checks, 0 failures) \u2014 plus the\npublished A\u2013D artefacts, the closure review and the declared outputs under S00.\n\n## Repo gate\n\nThe repo gate is the PR's `ci-public` and `preflight.yml`; the manifest's command checks shell through\n`scripts/programme-record.py --check` against the published snapshot.\n\n## Merge and closure\n\nMerged through the one gate; the closure gate was decided by an approver other than its requester\n(check `S00-closure-gate`), and the scope baseline approved (`S00-baseline`).\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.299531Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3424-7476-9344-ef300c8b946f",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a226a9-0dd0-736a-bd72-ef5537e84718",
      "document_id": "01a226a9-0dd0-736a-bd72-ef5537e84718",
      "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2"
    },
    "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
    "size_bytes": 851
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:19.537356Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 851,
  "status": "active",
  "title": "Definition of done \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.537356Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Definition of done \u2014 S00\n\n## Acceptance criteria\n\nThe gate recorded in the manifest: \"The A\u2013D artefacts, the closure review and the declared outputs\nexist; the project re-closes through the one gate.\" Every one of the 14 checks runs and passes.\n\n## Evidence at completion\n\n`docs/evidence/rework/S00.json` \u2014 the green receipt (2026-11-26, 15 checks, 0 failures) \u2014 plus the\npublished A\u2013D artefacts, the closure review and the declared outputs under S00.\n\n## Repo gate\n\nThe repo gate is the PR's `ci-public` and `preflight.yml`; the manifest's command checks shell through\n`scripts/programme-record.py --check` against the published snapshot.\n\n## Merge and closure\n\nMerged through the one gate; the closure gate was decided by an approver other than its requester\n(check `S00-closure-gate`), and the scope baseline approved (`S00-baseline`).\n",
  "card_id": null,
  "category": "definition-of-done",
  "content_hash": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.299531Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-3424-7476-9344-ef300c8b946f",
  "kind": "document",
  "meta": {
    "category": "definition-of-done",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "definition-of-done",
      "claim_id": "output:01a226a9-0dd0-736a-bd72-ef5537e84718",
      "document_id": "01a226a9-0dd0-736a-bd72-ef5537e84718",
      "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2"
    },
    "sha256": "9ae89b4c40ad16a8ace63bc5d319caf4d61ae855f5ee282fbb5b84081c5494b2",
    "size_bytes": 851
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:19.537356Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 851,
  "status": "active",
  "title": "Definition of done \u2014 S00 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.537356Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Project Baseline\n\n## Scope\n\nThe scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` was approved by `conveyor-approver` on\n2026-11-21 and is frozen (`snapshot.frozen = true`). It carries the project's register snapshot and\nthe 21 declared outputs; every change row cites it.\n\n## Schedule\n\nNo schedule baseline row exists for P0 in the live record. Explicit absence: the tranche plan and\nthe tranche-0 review carry the programme's schedule at programme level, and the closure gate did not\nrequire a project-level schedule baseline for a definition project.\n\n## Cost\n\nNo cost baseline row exists for P0. Explicit absence: the programme carries no token-spend KPI\n(owner decision 2026-11-25), and a cost baseline for the definition project would have no measure to\nrecord.\n\n## Approval\n\nScope: approved by `conveyor-approver` (approval recorded on the baseline row). Schedule and cost:\nabsent, as recorded above; the closure review records the scope baseline as the approved baseline of\nrecord.\n",
  "card_id": null,
  "category": "project-baseline",
  "content_hash": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.314242Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
  "kind": "document",
  "meta": {
    "category": "project-baseline",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-baseline",
      "claim_id": "output:01a2268a-9032-7223-8b76-29c956388794",
      "document_id": "01a2268a-9032-7223-8b76-29c956388794",
      "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259"
    },
    "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
    "size_bytes": 996
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:19.528935Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 996,
  "status": "active",
  "title": "Project baseline \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.528935Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Project Baseline\n\n## Scope\n\nThe scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc` was approved by `conveyor-approver` on\n2026-11-21 and is frozen (`snapshot.frozen = true`). It carries the project's register snapshot and\nthe 21 declared outputs; every change row cites it.\n\n## Schedule\n\nNo schedule baseline row exists for P0 in the live record. Explicit absence: the tranche plan and\nthe tranche-0 review carry the programme's schedule at programme level, and the closure gate did not\nrequire a project-level schedule baseline for a definition project.\n\n## Cost\n\nNo cost baseline row exists for P0. Explicit absence: the programme carries no token-spend KPI\n(owner decision 2026-11-25), and a cost baseline for the definition project would have no measure to\nrecord.\n\n## Approval\n\nScope: approved by `conveyor-approver` (approval recorded on the baseline row). Schedule and cost:\nabsent, as recorded above; the closure review records the scope baseline as the approved baseline of\nrecord.\n",
  "card_id": null,
  "category": "project-baseline",
  "content_hash": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.314242Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
  "kind": "document",
  "meta": {
    "category": "project-baseline",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "project-baseline",
      "claim_id": "output:01a2268a-9032-7223-8b76-29c956388794",
      "document_id": "01a2268a-9032-7223-8b76-29c956388794",
      "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259"
    },
    "sha256": "a6b004206f42c3c2ec9cc9aadbc1e2c5cb37ae27b9ec8fcb6950dd4c8a467259",
    "size_bytes": 996
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:19.528935Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 996,
  "status": "active",
  "title": "Project baseline \u2014 P0 programme definition",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.528935Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S01 \u00b7 version: 1 \u00b7 owner: S01 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S01.\n\n## Entries\n\n21 artefact(s) are recorded for S01 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, approved); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff2e-7974-74cd-be6d-377e3c0071a4`, `01a1ff31-30fe-7003-8d62-59278699d128`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S01,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.436511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-6498-767f-b545-6a7eeabbda98",
      "document_id": "01a226aa-6498-767f-b545-6a7eeabbda98",
      "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0"
    },
    "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
    "size_bytes": 1200
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:14:20.005401Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1200,
  "status": "active",
  "title": "Architecture artefact index \u2014 S01",
  "unit": null,
  "updated_at": "2026-12-14T17:14:20.005401Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S01 \u00b7 version: 1 \u00b7 owner: S01 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S01.\n\n## Entries\n\n21 artefact(s) are recorded for S01 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, superseded); `Driver/goal/objective \u2014 UI stack` (catalog, approved); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, superseded); `Requirements catalog \u2014 UI stack` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff2e-7974-74cd-be6d-377e3c0071a4`, `01a1ff31-30fe-7003-8d62-59278699d128`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S01,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.436511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-6498-767f-b545-6a7eeabbda98",
      "document_id": "01a226aa-6498-767f-b545-6a7eeabbda98",
      "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0"
    },
    "sha256": "45a48144dd5a616e8822bb7f90306c85c52bb3adfb4b2dd11ee3152aefb7f3c0",
    "size_bytes": 1200
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
  "publish_requested_at": "2026-12-14T17:14:20.005401Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1200,
  "status": "active",
  "title": "Architecture artefact index \u2014 S01",
  "unit": null,
  "updated_at": "2026-12-14T17:14:20.005401Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 DESIGN-PUBLISH \u00b7 version: 1 \u00b7 owner: DESIGN-PUBLISH \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: DESIGN-PUBLISH.\n\n## Entries\n\n21 artefact(s) are recorded for DESIGN-PUBLISH (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, approved); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff3c-7aad-7dda-820e-1c7d85fe70a8`, `01a1ff3e-0f21-7e12-888d-1a54e7a90c9d`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for DESIGN-PUBLISH,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.369902Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-26fa-7622-a503-0642650f0882",
      "document_id": "01a226aa-26fa-7622-a503-0642650f0882",
      "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3"
    },
    "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
    "size_bytes": 1339
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
  "publish_requested_at": "2026-12-14T17:14:19.821496Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1339,
  "status": "active",
  "title": "Architecture artefact index \u2014 DESIGN-PUBLISH",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.821496Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 DESIGN-PUBLISH \u00b7 version: 1 \u00b7 owner: DESIGN-PUBLISH \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: DESIGN-PUBLISH.\n\n## Entries\n\n21 artefact(s) are recorded for DESIGN-PUBLISH (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 DESIGN-PUBLISH` (catalog, approved); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, superseded); `Requirements Catalog \u2014 DESIGN-PUBLISH` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff3c-7aad-7dda-820e-1c7d85fe70a8`, `01a1ff3e-0f21-7e12-888d-1a54e7a90c9d`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for DESIGN-PUBLISH,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.369902Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-26fa-7622-a503-0642650f0882",
      "document_id": "01a226aa-26fa-7622-a503-0642650f0882",
      "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3"
    },
    "sha256": "e9c81c7af36bf3fa965ddce139ca1c7b1e94d976969ff6341b5e0704f8a8cdf3",
    "size_bytes": 1339
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7414-b43c-450de170ffe1",
  "publish_requested_at": "2026-12-14T17:14:19.821496Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1339,
  "status": "active",
  "title": "Architecture artefact index \u2014 DESIGN-PUBLISH",
  "unit": null,
  "updated_at": "2026-12-14T17:14:19.821496Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S02 \u00b7 version: 1 \u00b7 owner: S02 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S02.\n\n## Entries\n\n21 artefact(s) are recorded for S02 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff84-4425-75d9-8772-08e09cf71069`, `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S02,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:20.762056Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-73d7-77b0-9340-673f2415a4ed",
      "document_id": "01a226aa-73d7-77b0-9340-673f2415a4ed",
      "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2"
    },
    "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
    "size_bytes": 1428
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1428,
  "status": "active",
  "title": "Architecture artefact index \u2014 S02",
  "unit": null,
  "updated_at": "2026-12-14T17:14:20.762056Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S02 \u00b7 version: 1 \u00b7 owner: S02 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S02.\n\n## Entries\n\n21 artefact(s) are recorded for S02 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff84-4425-75d9-8772-08e09cf71069`, `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S02,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:20.762056Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-73d7-77b0-9340-673f2415a4ed",
      "document_id": "01a226aa-73d7-77b0-9340-673f2415a4ed",
      "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2"
    },
    "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
    "size_bytes": 1428
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1428,
  "status": "active",
  "title": "Architecture artefact index \u2014 S02",
  "unit": null,
  "updated_at": "2026-12-14T17:14:20.762056Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 P0 \u00b7 version: 1 \u00b7 owner: P0 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: P0.\n\n## Entries\n\n14 artefact(s) are recorded for P0 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, superseded); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1fdd2-5041-7f80-8032-3305751d498c`, `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for P0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.386918Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "document_id": "01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6"
    },
    "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
    "size_bytes": 1319
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:21.093868Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1319,
  "status": "active",
  "title": "Architecture artefact index \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:21.093868Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 P0 \u00b7 version: 1 \u00b7 owner: P0 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: P0.\n\n## Entries\n\n14 artefact(s) are recorded for P0 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Driver, goal and objective catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, superseded); `Requirements catalogue \u2014 P0 (retrospective, U5a)` (catalog, approved); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, superseded); `Solution concept \u2014 P0 (retrospective, U5a)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1fdd2-5041-7f80-8032-3305751d498c`, `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for P0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:12.386918Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "document_id": "01a226aa-36af-7456-8c4c-d66b2966d0a3",
      "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6"
    },
    "sha256": "5118cac70d878b31d1752f8ff9a93f74f49dbb7096ca8938e16bcad5e49b70e6",
    "size_bytes": 1319
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T17:14:21.093868Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1319,
  "status": "active",
  "title": "Architecture artefact index \u2014 P0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:21.093868Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S00 \u00b7 version: 1 \u00b7 owner: S00 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S00.\n\n## Entries\n\n21 artefact(s) are recorded for S00 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, approved); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff37-e240-779b-aab5-74a3fa86ecad`, `01a1ff39-4ee0-7ecc-93cc-eeaf21fb9738`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S00,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:16.462763Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-5531-7415-a04e-845b31ae4a05",
      "document_id": "01a226aa-5531-7415-a04e-845b31ae4a05",
      "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399"
    },
    "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
    "size_bytes": 1242
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:22.286826Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1242,
  "status": "active",
  "title": "Architecture artefact index \u2014 S00",
  "unit": null,
  "updated_at": "2026-12-14T17:14:22.286826Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S00 \u00b7 version: 1 \u00b7 owner: S00 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S00.\n\n## Entries\n\n21 artefact(s) are recorded for S00 (12 catalog, 3 diagram, 6 matrix).\nThe first entries: `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, superseded); `Driver/goal/objective \u2014 usage inventory` (catalog, approved); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, superseded); `Requirements catalog \u2014 usage inventory` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff37-e240-779b-aab5-74a3fa86ecad`, `01a1ff39-4ee0-7ecc-93cc-eeaf21fb9738`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S00,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:16.462763Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-5531-7415-a04e-845b31ae4a05",
      "document_id": "01a226aa-5531-7415-a04e-845b31ae4a05",
      "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399"
    },
    "sha256": "8812cfcaac437f1c8810f7ce0a80022bc5feae7f7b872e34f86f36f0ec943399",
    "size_bytes": 1242
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:22.286826Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1242,
  "status": "active",
  "title": "Architecture artefact index \u2014 S00",
  "unit": null,
  "updated_at": "2026-12-14T17:14:22.286826Z",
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
  "created_at": "2026-12-14T17:14:22.340856Z",
  "decisions": [],
  "description": "Re-author the inception-analysis output 01a2268a-8862-74b2-9a82-ed7b3e9d3df4 as a new version with the same body (sha256 b8fb1027b3ca), then publish 01a2758c-28b4-7572-b92f-a49c33755616 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-5be8-7a09-830d-487515c1967c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-28b4-7572-b92f-a49c33755616",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-28b4-7572-b92f-a49c33755616",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:22.340856Z",
  "decisions": [],
  "description": "Re-author the inception-analysis output 01a2268a-8862-74b2-9a82-ed7b3e9d3df4 as a new version with the same body (sha256 b8fb1027b3ca), then publish 01a2758c-28b4-7572-b92f-a49c33755616 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-5be8-7a09-830d-487515c1967c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-28b4-7572-b92f-a49c33755616",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-28b4-7572-b92f-a49c33755616",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.509217Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a226a9-1d46-7305-a250-ffd36cdb820c as a new version with the same body (sha256 229d4a375819), then publish 01a2758c-33c9-746a-b5a1-2d02c7467f72 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-64c8-71a0-8967-83bc40b7fd07",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.509217Z",
  "decisions": [],
  "description": "Re-author the user-stories output 01a226a9-1d46-7305-a250-ffd36cdb820c as a new version with the same body (sha256 229d4a375819), then publish 01a2758c-33c9-746a-b5a1-2d02c7467f72 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-64c8-71a0-8967-83bc40b7fd07",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-33c9-746a-b5a1-2d02c7467f72",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-33c9-746a-b5a1-2d02c7467f72",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.636674Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2268a-a7de-7296-9fc5-4fd82bbd14b8 as a new version with the same body (sha256 62f196d59a8c), then publish 01a2758c-3394-777c-b82a-65666d16a75d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-652f-76b0-bd52-0b7b3b47835e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-3394-777c-b82a-65666d16a75d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-3394-777c-b82a-65666d16a75d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.636674Z",
  "decisions": [],
  "description": "Re-author the statement-of-architecture-work output 01a2268a-a7de-7296-9fc5-4fd82bbd14b8 as a new version with the same body (sha256 62f196d59a8c), then publish 01a2758c-3394-777c-b82a-65666d16a75d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-652f-76b0-bd52-0b7b3b47835e",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-3394-777c-b82a-65666d16a75d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-3394-777c-b82a-65666d16a75d",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.991388Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-26fa-7622-a503-0642650f0882 as a new version with the same body (sha256 e9c81c7af36b), then publish 01a2758c-346d-7011-9a1c-d76a960ea0b0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6656-7b05-bd29-c5b77891bb43",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:24.991388Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-26fa-7622-a503-0642650f0882 as a new version with the same body (sha256 e9c81c7af36b), then publish 01a2758c-346d-7011-9a1c-d76a960ea0b0 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6656-7b05-bd29-c5b77891bb43",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-346d-7011-9a1c-d76a960ea0b0",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-346d-7011-9a1c-d76a960ea0b0",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.040655Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-6498-767f-b545-6a7eeabbda98 as a new version with the same body (sha256 45a48144dd5a), then publish 01a2758c-34b9-7446-afe1-4f77b42164e4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6689-722b-b521-c4d233b3814f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-34b9-7446-afe1-4f77b42164e4",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.040655Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-6498-767f-b545-6a7eeabbda98 as a new version with the same body (sha256 45a48144dd5a), then publish 01a2758c-34b9-7446-afe1-4f77b42164e4 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6689-722b-b521-c4d233b3814f",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-34b9-7446-afe1-4f77b42164e4",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-34b9-7446-afe1-4f77b42164e4",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.105431Z",
  "decisions": [],
  "description": "Re-author the project-baseline output 01a2268a-9032-7223-8b76-29c956388794 as a new version with the same body (sha256 a6b004206f42), then publish 01a2758c-343b-761c-b339-2dcf565abbaf under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-66c6-7712-a7dd-436ea3f1c2af",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-343b-761c-b339-2dcf565abbaf",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.105431Z",
  "decisions": [],
  "description": "Re-author the project-baseline output 01a2268a-9032-7223-8b76-29c956388794 as a new version with the same body (sha256 a6b004206f42), then publish 01a2758c-343b-761c-b339-2dcf565abbaf under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-66c6-7712-a7dd-436ea3f1c2af",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-343b-761c-b339-2dcf565abbaf",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-343b-761c-b339-2dcf565abbaf",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.162532Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a226a9-0dd0-736a-bd72-ef5537e84718 as a new version with the same body (sha256 9ae89b4c40ad), then publish 01a2758c-3424-7476-9344-ef300c8b946f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6701-7953-aed7-259152305eb7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-3424-7476-9344-ef300c8b946f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-3424-7476-9344-ef300c8b946f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.162532Z",
  "decisions": [],
  "description": "Re-author the definition-of-done output 01a226a9-0dd0-736a-bd72-ef5537e84718 as a new version with the same body (sha256 9ae89b4c40ad), then publish 01a2758c-3424-7476-9344-ef300c8b946f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-6701-7953-aed7-259152305eb7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-3424-7476-9344-ef300c8b946f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-3424-7476-9344-ef300c8b946f",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S02 \u00b7 version: 1 \u00b7 owner: S02 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S02.\n\n## Entries\n\n21 artefact(s) are recorded for S02 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff84-4425-75d9-8772-08e09cf71069`, `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S02,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:20.762056Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-73d7-77b0-9340-673f2415a4ed",
      "document_id": "01a226aa-73d7-77b0-9340-673f2415a4ed",
      "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2"
    },
    "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
    "size_bytes": 1428
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:14:25.749441Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1428,
  "status": "active",
  "title": "Architecture artefact index \u2014 S02",
  "unit": null,
  "updated_at": "2026-12-14T17:14:25.749441Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S02 \u00b7 version: 1 \u00b7 owner: S02 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S02.\n\n## Entries\n\n21 artefact(s) are recorded for S02 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Driver / Goal / Objective Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, superseded); `Requirements Catalog \u2014 S02 Skeleton (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff84-4425-75d9-8772-08e09cf71069`, `01a1ff85-bda3-7671-a5b1-42eae3b0e6ee`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S02,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:20.762056Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-73d7-77b0-9340-673f2415a4ed",
      "document_id": "01a226aa-73d7-77b0-9340-673f2415a4ed",
      "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2"
    },
    "sha256": "dfcfa00cc00d968a29dc53065d1b72e3faa75409c2890a46308ab1cb138e69a2",
    "size_bytes": 1428
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
  "publish_requested_at": "2026-12-14T17:14:25.749441Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1428,
  "status": "active",
  "title": "Architecture artefact index \u2014 S02",
  "unit": null,
  "updated_at": "2026-12-14T17:14:25.749441Z",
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
  "created_at": "2026-12-14T17:14:25.856667Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-36af-7456-8c4c-d66b2966d0a3 as a new version with the same body (sha256 5118cac70d87), then publish 01a2758c-347f-764d-aebd-980d2c1c3079 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-69a6-79b6-a931-7bbde2aef78d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-347f-764d-aebd-980d2c1c3079",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:25.856667Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-36af-7456-8c4c-d66b2966d0a3 as a new version with the same body (sha256 5118cac70d87), then publish 01a2758c-347f-764d-aebd-980d2c1c3079 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-69a6-79b6-a931-7bbde2aef78d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-347f-764d-aebd-980d2c1c3079",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-347f-764d-aebd-980d2c1c3079",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:28.803348Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-5531-7415-a04e-845b31ae4a05 as a new version with the same body (sha256 8812cfcaac43), then publish 01a2758c-4467-774b-b4d4-18feb242f9c3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-7535-7d4c-bb6d-ff9f65ca35a1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-4467-774b-b4d4-18feb242f9c3",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:28.803348Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-5531-7415-a04e-845b31ae4a05 as a new version with the same body (sha256 8812cfcaac43), then publish 01a2758c-4467-774b-b4d4-18feb242f9c3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-7535-7d4c-bb6d-ff9f65ca35a1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-4467-774b-b4d4-18feb242f9c3",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-4467-774b-b4d4-18feb242f9c3",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S03 \u00b7 version: 1 \u00b7 owner: S03 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S03.\n\n## Entries\n\n14 artefact(s) are recorded for S03 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a20061-bd73-7a89-b08c-bd8b867eb061`, `01a20063-3a7d-7e67-a437-2e0884f6c46a`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S03,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:31.613298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-8320-712b-8551-2960cd6905cb",
      "document_id": "01a226aa-8320-712b-8551-2960cd6905cb",
      "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279"
    },
    "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
    "size_bytes": 1358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1358,
  "status": "active",
  "title": "Architecture artefact index \u2014 S03",
  "unit": null,
  "updated_at": "2026-12-14T17:14:31.613298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S03 \u00b7 version: 1 \u00b7 owner: S03 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S03.\n\n## Entries\n\n14 artefact(s) are recorded for S03 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a20061-bd73-7a89-b08c-bd8b867eb061`, `01a20063-3a7d-7e67-a437-2e0884f6c46a`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S03,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:31.613298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-8320-712b-8551-2960cd6905cb",
      "document_id": "01a226aa-8320-712b-8551-2960cd6905cb",
      "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279"
    },
    "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
    "size_bytes": 1358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1358,
  "status": "active",
  "title": "Architecture artefact index \u2014 S03",
  "unit": null,
  "updated_at": "2026-12-14T17:14:31.613298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:31.601560Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-73d7-77b0-9340-673f2415a4ed as a new version with the same body (sha256 dfcfa00cc00d), then publish 01a2758c-5537-75f7-9cfd-ad40d1f1789f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-8021-7f89-ab67-6159e30bd827",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:31.601560Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-73d7-77b0-9340-673f2415a4ed as a new version with the same body (sha256 dfcfa00cc00d), then publish 01a2758c-5537-75f7-9cfd-ad40d1f1789f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-8021-7f89-ab67-6159e30bd827",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-5537-75f7-9cfd-ad40d1f1789f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-5537-75f7-9cfd-ad40d1f1789f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T0 \u00b7 version: 1 \u00b7 owner: T0 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T0.\n\n## Entries\n\n21 artefact(s) are recorded for T0 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff45-b2ce-7276-8a88-cf3d744e7976`, `01a1ff47-1159-707b-a737-582f894cc956`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.477298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-874d-77c0-9f43-0feece56204c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-a207-773f-b403-9cfae588bf93",
      "document_id": "01a226aa-a207-773f-b403-9cfae588bf93",
      "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c"
    },
    "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
    "size_bytes": 1365
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1365,
  "status": "active",
  "title": "Architecture artefact index \u2014 T0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:33.477298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T0 \u00b7 version: 1 \u00b7 owner: T0 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T0.\n\n## Entries\n\n21 artefact(s) are recorded for T0 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff45-b2ce-7276-8a88-cf3d744e7976`, `01a1ff47-1159-707b-a737-582f894cc956`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.477298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-874d-77c0-9f43-0feece56204c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-a207-773f-b403-9cfae588bf93",
      "document_id": "01a226aa-a207-773f-b403-9cfae588bf93",
      "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c"
    },
    "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
    "size_bytes": 1365
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1365,
  "status": "active",
  "title": "Architecture artefact index \u2014 T0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:33.477298Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 SPEC-V2 \u00b7 version: 1 \u00b7 owner: SPEC-V2 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: SPEC-V2.\n\n## Entries\n\n21 artefact(s) are recorded for SPEC-V2 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff41-19f9-77bb-aa4a-f416f0d758e3`, `01a1ff42-7bd0-7d9e-883a-1059368cd356`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for SPEC-V2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.481562Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-926a-759e-9061-8d95a7f98212",
      "document_id": "01a226aa-926a-759e-9061-8d95a7f98212",
      "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4"
    },
    "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
    "size_bytes": 1433
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1433,
  "status": "active",
  "title": "Architecture artefact index \u2014 SPEC-V2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:33.481562Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 SPEC-V2 \u00b7 version: 1 \u00b7 owner: SPEC-V2 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: SPEC-V2.\n\n## Entries\n\n21 artefact(s) are recorded for SPEC-V2 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff41-19f9-77bb-aa4a-f416f0d758e3`, `01a1ff42-7bd0-7d9e-883a-1059368cd356`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for SPEC-V2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.481562Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-926a-759e-9061-8d95a7f98212",
      "document_id": "01a226aa-926a-759e-9061-8d95a7f98212",
      "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4"
    },
    "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
    "size_bytes": 1433
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1433,
  "status": "active",
  "title": "Architecture artefact index \u2014 SPEC-V2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:33.481562Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "---\nartefact: GW-A9\ntype: closure-review\ncategory: closure-review\nproject: GEMBA-WALK\nversion: 1\nstatus: draft\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 Closure review (GW-A9)\n\n> Draft prepared at S4 (#817). It records the acceptance evidence and the recommendation; the\n> decision is not this session's to make.\n\n## Outcome vs acceptance\n\nThe S4 acceptance parts are met: the instrument is green; every destination is verified; the\naccessibility budgets are met; the performance budgets are met after the soak protocol correction\n(1.059\u00d7). The per-part records are GW-A8 (`07-governance-and-evidence.md` \u00a7Evidence).\n\n## Evidence\n\n| Record | What it proves |\n|---|---|\n| `docs/evidence/walk-gate-audit.md` | the slice-gate audit: 40 destination modules read at `main@8430123a7`; every non-live state matches `apps/web` or is a recorded, sanctioned divergence; #910 and #912 own the gaps |\n| `docs/evidence/walk-a11y.md` | the accessibility budgets met: keyboard path, focus in sheets, 390 px and 200 % zoom, 44 px controls, WCAG 2.2 AA contrast |\n| `docs/evidence/walk-perf.md` | the performance budgets met: shell 36.2 KB, frames p95 16.7 ms, soak 1.059\u00d7 \u2014 first=3786641, last=4011855 B over 702 visits, warm baseline |\n| `docs/evidence/walk-coverage.json` | the coverage record: 56 routes, 0 absent; the P6 gate reads the suite's report to mark them verified |\n\n## Open items\n\n- **Primacy is not claimed \u2014 it is the owner's decision (D-S4-3), and the default stands: the walk remains an alternative client and `apps/web` stays normative.** Closed by the owner's recorded decision.\n- GW-A8 and GW-A9 are unpublished. Closed by the live publish and a hash-equal read-back.\n- #910 and #912 are open follow-ons. Closed by the owning wings' units.\n\n## Decision\n\n`pending` \u2014 the closure requires a distinct seat (the requester cannot approve) and a published,\nhash-equal body. No approval is recorded here.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.536618Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2275d-7b31-765b-abb0-76da467e57c3",
      "document_id": "01a2275d-7b31-765b-abb0-76da467e57c3",
      "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f"
    },
    "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
    "size_bytes": 1970,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1970,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Closure review (GW-A9)",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:14:34.536618Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\nartefact: GW-A9\ntype: closure-review\ncategory: closure-review\nproject: GEMBA-WALK\nversion: 1\nstatus: draft\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 Closure review (GW-A9)\n\n> Draft prepared at S4 (#817). It records the acceptance evidence and the recommendation; the\n> decision is not this session's to make.\n\n## Outcome vs acceptance\n\nThe S4 acceptance parts are met: the instrument is green; every destination is verified; the\naccessibility budgets are met; the performance budgets are met after the soak protocol correction\n(1.059\u00d7). The per-part records are GW-A8 (`07-governance-and-evidence.md` \u00a7Evidence).\n\n## Evidence\n\n| Record | What it proves |\n|---|---|\n| `docs/evidence/walk-gate-audit.md` | the slice-gate audit: 40 destination modules read at `main@8430123a7`; every non-live state matches `apps/web` or is a recorded, sanctioned divergence; #910 and #912 own the gaps |\n| `docs/evidence/walk-a11y.md` | the accessibility budgets met: keyboard path, focus in sheets, 390 px and 200 % zoom, 44 px controls, WCAG 2.2 AA contrast |\n| `docs/evidence/walk-perf.md` | the performance budgets met: shell 36.2 KB, frames p95 16.7 ms, soak 1.059\u00d7 \u2014 first=3786641, last=4011855 B over 702 visits, warm baseline |\n| `docs/evidence/walk-coverage.json` | the coverage record: 56 routes, 0 absent; the P6 gate reads the suite's report to mark them verified |\n\n## Open items\n\n- **Primacy is not claimed \u2014 it is the owner's decision (D-S4-3), and the default stands: the walk remains an alternative client and `apps/web` stays normative.** Closed by the owner's recorded decision.\n- GW-A8 and GW-A9 are unpublished. Closed by the live publish and a hash-equal read-back.\n- #910 and #912 are open follow-ons. Closed by the owning wings' units.\n\n## Decision\n\n`pending` \u2014 the closure requires a distinct seat (the requester cannot approve) and a published,\nhash-equal body. No approval is recorded here.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.536618Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2275d-7b31-765b-abb0-76da467e57c3",
      "document_id": "01a2275d-7b31-765b-abb0-76da467e57c3",
      "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f"
    },
    "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
    "size_bytes": 1970,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1970,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Closure review (GW-A9)",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:14:34.536618Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T1 \u00b7 version: 1 \u00b7 owner: T1 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T1.\n\n## Entries\n\n21 artefact(s) are recorded for T1 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff89-02bd-7b6d-902e-ffa5902cc7f5`, `01a1ff8a-754f-70de-a63a-fa8d00596433`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T1,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.564264Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "document_id": "01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117"
    },
    "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
    "size_bytes": 1311
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1311,
  "status": "active",
  "title": "Architecture artefact index \u2014 T1",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.564264Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T1 \u00b7 version: 1 \u00b7 owner: T1 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T1.\n\n## Entries\n\n21 artefact(s) are recorded for T1 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff89-02bd-7b6d-902e-ffa5902cc7f5`, `01a1ff8a-754f-70de-a63a-fa8d00596433`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T1,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.564264Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "document_id": "01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117"
    },
    "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
    "size_bytes": 1311
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1311,
  "status": "active",
  "title": "Architecture artefact index \u2014 T1",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.564264Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T2 \u00b7 version: 1 \u00b7 owner: T2 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T2.\n\n## Entries\n\n14 artefact(s) are recorded for T2 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, draft).\n\n## Links\n\n3 contract(s) govern this project (`01a2005a-7886-7f2d-9b49-53d174544ee9`, `01a2005c-18e4-75a7-9c20-2d83728194e0`, `01a2009a-7bce-7a8f-96fd-f5159286a09e`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.599286Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b42-706f-8a77-e64789e49499",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-d065-7443-abe2-37470ac964c9",
      "document_id": "01a226aa-d065-7443-abe2-37470ac964c9",
      "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334"
    },
    "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
    "size_bytes": 1374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1374,
  "status": "active",
  "title": "Architecture artefact index \u2014 T2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.599286Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T2 \u00b7 version: 1 \u00b7 owner: T2 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T2.\n\n## Entries\n\n14 artefact(s) are recorded for T2 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, draft).\n\n## Links\n\n3 contract(s) govern this project (`01a2005a-7886-7f2d-9b49-53d174544ee9`, `01a2005c-18e4-75a7-9c20-2d83728194e0`, `01a2009a-7bce-7a8f-96fd-f5159286a09e`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.599286Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b42-706f-8a77-e64789e49499",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-d065-7443-abe2-37470ac964c9",
      "document_id": "01a226aa-d065-7443-abe2-37470ac964c9",
      "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334"
    },
    "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
    "size_bytes": 1374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1374,
  "status": "active",
  "title": "Architecture artefact index \u2014 T2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.599286Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder map \u2014 usage inventory\n\n## Metadata\n\nRetrospective matrix for S00, authored 2026-11-26 from the slice plan docs/plans/slices/S00-usage-inventory.md and the rework note docs/evidence/rework/S00.md. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix actors on the influence, interest and engagement axes. The sponsoring group decides the tranche-0 authorisation and the exit criteria that consume the inventory. The programme owner reviews and signs the SUMMARY, and that signature states that every used id will be built and every dropped id will not. The programme architect is responsible for the seven A\u2013D artefacts and the retrospective record. The S0 executor, a fresh session running the plan verbatim, performs steps 0\u201314 read-only. Later slices consume parity_ids and S14 gates on 100 % of used, while the estate operator supplies the read-only access that makes the measurement possible.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as dependency, because the requirements fix what each actor receives from the inventory. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the measurement so each concern has a named owner and a stated engagement. Scope: the stakeholders of the usage inventory and its signed contract. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the inventory after the 2026-11-08 sign-off.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.755193Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-499d-778b-942e-56ebf602178f",
      "document_id": "01a22776-499d-778b-942e-56ebf602178f",
      "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212"
    },
    "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
    "size_bytes": 1712
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1712,
  "status": "active",
  "title": "Stakeholder map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.755193Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 usage inventory\n\n## Metadata\n\nRetrospective matrix for S00, authored 2026-11-26 from the slice plan docs/plans/slices/S00-usage-inventory.md and the rework note docs/evidence/rework/S00.md. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix actors on the influence, interest and engagement axes. The sponsoring group decides the tranche-0 authorisation and the exit criteria that consume the inventory. The programme owner reviews and signs the SUMMARY, and that signature states that every used id will be built and every dropped id will not. The programme architect is responsible for the seven A\u2013D artefacts and the retrospective record. The S0 executor, a fresh session running the plan verbatim, performs steps 0\u201314 read-only. Later slices consume parity_ids and S14 gates on 100 % of used, while the estate operator supplies the read-only access that makes the measurement possible.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as dependency, because the requirements fix what each actor receives from the inventory. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the measurement so each concern has a named owner and a stated engagement. Scope: the stakeholders of the usage inventory and its signed contract. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the inventory after the 2026-11-08 sign-off.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.755193Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-499d-778b-942e-56ebf602178f",
      "document_id": "01a22776-499d-778b-942e-56ebf602178f",
      "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212"
    },
    "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
    "size_bytes": 1712
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1712,
  "status": "active",
  "title": "Stakeholder map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.755193Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T11 \u00b7 version: 1 \u00b7 owner: T11 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T11.\n\n## Entries\n\n21 artefact(s) are recorded for T11 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff8d-a0ad-7a91-b026-d9a2575daa3f`, `01a1ff8f-08ee-7bc5-bb39-81304d03c4ef`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T11,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.624605Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "document_id": "01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131"
    },
    "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
    "size_bytes": 1442
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1442,
  "status": "active",
  "title": "Architecture artefact index \u2014 T11",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.624605Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T11 \u00b7 version: 1 \u00b7 owner: T11 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T11.\n\n## Entries\n\n21 artefact(s) are recorded for T11 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff8d-a0ad-7a91-b026-d9a2575daa3f`, `01a1ff8f-08ee-7bc5-bb39-81304d03c4ef`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T11,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.624605Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "document_id": "01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131"
    },
    "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
    "size_bytes": 1442
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1442,
  "status": "active",
  "title": "Architecture artefact index \u2014 T11",
  "unit": null,
  "updated_at": "2026-12-14T17:14:34.624605Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/goal/objective \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the cost of porting blind; G1 measures first and drops zero-usage surface. D2 records the empty starting tree; G2 makes the inventory the programme's first signed contract. D3 records the declaration-count trap; G3 measures the served operations and the handlers the spec omits. D4 records the 24-hour window; G4 requires two samples and a positive control. D5 separates idle from unused; G5 fixes the evidence precedence. D6 records the n8n flood; G6 measures operation tuples and keeps flows as a named set.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 usage inventory as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the inventory exists and what the measurement is meant to achieve. Scope: the drivers and goals of measuring usage before any porting begins. It was authored retrospectively on 2026-11-26 from the plan and the rework note, and it records the objective the plan set rather than claiming that a later reader can reproduce the sampling.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:37.019911Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "document_id": "01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8"
    },
    "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
    "size_bytes": 1524
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1524,
  "status": "active",
  "title": "Driver/goal/objective \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:37.019911Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the cost of porting blind; G1 measures first and drops zero-usage surface. D2 records the empty starting tree; G2 makes the inventory the programme's first signed contract. D3 records the declaration-count trap; G3 measures the served operations and the handlers the spec omits. D4 records the 24-hour window; G4 requires two samples and a positive control. D5 separates idle from unused; G5 fixes the evidence precedence. D6 records the n8n flood; G6 measures operation tuples and keeps flows as a named set.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 usage inventory as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the inventory exists and what the measurement is meant to achieve. Scope: the drivers and goals of measuring usage before any porting begins. It was authored retrospectively on 2026-11-26 from the plan and the rework note, and it records the objective the plan set rather than claiming that a later reader can reproduce the sampling.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:37.019911Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "document_id": "01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8"
    },
    "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
    "size_bytes": 1524
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1524,
  "status": "active",
  "title": "Driver/goal/objective \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:37.019911Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S03 \u00b7 version: 1 \u00b7 owner: S03 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S03.\n\n## Entries\n\n14 artefact(s) are recorded for S03 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a20061-bd73-7a89-b08c-bd8b867eb061`, `01a20063-3a7d-7e67-a437-2e0884f6c46a`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S03,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:31.613298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-8320-712b-8551-2960cd6905cb",
      "document_id": "01a226aa-8320-712b-8551-2960cd6905cb",
      "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279"
    },
    "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
    "size_bytes": 1358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-14T17:14:37.254990Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1358,
  "status": "active",
  "title": "Architecture artefact index \u2014 S03",
  "unit": null,
  "updated_at": "2026-12-14T17:14:37.254990Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 S03 \u00b7 version: 1 \u00b7 owner: S03 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ndelivery \u00b7 related project: S03.\n\n## Entries\n\n14 artefact(s) are recorded for S03 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 S03 Domain and schema (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 S03 Domain and schema (Phase A)` (diagram, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a20061-bd73-7a89-b08c-bd8b867eb061`, `01a20063-3a7d-7e67-a437-2e0884f6c46a`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for S03,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:31.613298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-8320-712b-8551-2960cd6905cb",
      "document_id": "01a226aa-8320-712b-8551-2960cd6905cb",
      "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279"
    },
    "sha256": "2d406465e8eb25825537d933fb3216ec74f6652de7e9f3fd6ae3d2baed875279",
    "size_bytes": 1358
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-14T17:14:37.254990Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1358,
  "status": "active",
  "title": "Architecture artefact index \u2014 S03",
  "unit": null,
  "updated_at": "2026-12-14T17:14:37.254990Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T0 \u00b7 version: 1 \u00b7 owner: T0 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T0.\n\n## Entries\n\n21 artefact(s) are recorded for T0 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff45-b2ce-7276-8a88-cf3d744e7976`, `01a1ff47-1159-707b-a737-582f894cc956`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.477298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-874d-77c0-9f43-0feece56204c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-a207-773f-b403-9cfae588bf93",
      "document_id": "01a226aa-a207-773f-b403-9cfae588bf93",
      "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c"
    },
    "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
    "size_bytes": 1365
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:14:38.688389Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1365,
  "status": "active",
  "title": "Architecture artefact index \u2014 T0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:38.688389Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T0 \u00b7 version: 1 \u00b7 owner: T0 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T0.\n\n## Entries\n\n21 artefact(s) are recorded for T0 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T0 Model and contracts (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff45-b2ce-7276-8a88-cf3d744e7976`, `01a1ff47-1159-707b-a737-582f894cc956`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T0,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.477298Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-874d-77c0-9f43-0feece56204c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-a207-773f-b403-9cfae588bf93",
      "document_id": "01a226aa-a207-773f-b403-9cfae588bf93",
      "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c"
    },
    "sha256": "716c80b54f219c51da2b26cf7c527eff57030cbb5ee733305872851687e3b86c",
    "size_bytes": 1365
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
  "publish_requested_at": "2026-12-14T17:14:38.688389Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1365,
  "status": "active",
  "title": "Architecture artefact index \u2014 T0",
  "unit": null,
  "updated_at": "2026-12-14T17:14:38.688389Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 SPEC-V2 \u00b7 version: 1 \u00b7 owner: SPEC-V2 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: SPEC-V2.\n\n## Entries\n\n21 artefact(s) are recorded for SPEC-V2 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff41-19f9-77bb-aa4a-f416f0d758e3`, `01a1ff42-7bd0-7d9e-883a-1059368cd356`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for SPEC-V2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.481562Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-926a-759e-9061-8d95a7f98212",
      "document_id": "01a226aa-926a-759e-9061-8d95a7f98212",
      "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4"
    },
    "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
    "size_bytes": 1433
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
  "publish_requested_at": "2026-12-14T17:14:38.586669Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1433,
  "status": "active",
  "title": "Architecture artefact index \u2014 SPEC-V2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:38.586669Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 SPEC-V2 \u00b7 version: 1 \u00b7 owner: SPEC-V2 \u00b7\nreviewer: the architecture board \u00b7 phase: Preliminary \u00b7 plateau:\ndefinition \u00b7 related project: SPEC-V2.\n\n## Entries\n\n21 artefact(s) are recorded for SPEC-V2 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Driver, goal and objective catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, superseded); `Requirements catalog \u2014 SPEC-V2 (retrospective, 2026-11-21)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff41-19f9-77bb-aa4a-f416f0d758e3`, `01a1ff42-7bd0-7d9e-883a-1059368cd356`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for SPEC-V2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:33.481562Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-926a-759e-9061-8d95a7f98212",
      "document_id": "01a226aa-926a-759e-9061-8d95a7f98212",
      "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4"
    },
    "sha256": "1e079417fb4de2814bd609c3351771b12e85251565f0744364a2af903e6419d4",
    "size_bytes": 1433
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-7f3b-bd04-211f7dfe1e50",
  "publish_requested_at": "2026-12-14T17:14:38.586669Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1433,
  "status": "active",
  "title": "Architecture artefact index \u2014 SPEC-V2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:38.586669Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T2 \u00b7 version: 1 \u00b7 owner: T2 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T2.\n\n## Entries\n\n14 artefact(s) are recorded for T2 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, draft).\n\n## Links\n\n3 contract(s) govern this project (`01a2005a-7886-7f2d-9b49-53d174544ee9`, `01a2005c-18e4-75a7-9c20-2d83728194e0`, `01a2009a-7bce-7a8f-96fd-f5159286a09e`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.599286Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b42-706f-8a77-e64789e49499",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-d065-7443-abe2-37470ac964c9",
      "document_id": "01a226aa-d065-7443-abe2-37470ac964c9",
      "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334"
    },
    "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
    "size_bytes": 1374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
  "publish_requested_at": "2026-12-14T17:14:40.162153Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1374,
  "status": "active",
  "title": "Architecture artefact index \u2014 T2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.162153Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T2 \u00b7 version: 1 \u00b7 owner: T2 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T2.\n\n## Entries\n\n14 artefact(s) are recorded for T2 (8 catalog, 4 diagram, 2 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T2 Decision ladder (Phase A)` (catalog, approved); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, superseded); `Solution Concept Diagram \u2014 T2 Decision ladder (Phase A)` (diagram, draft).\n\n## Links\n\n3 contract(s) govern this project (`01a2005a-7886-7f2d-9b49-53d174544ee9`, `01a2005c-18e4-75a7-9c20-2d83728194e0`, `01a2009a-7bce-7a8f-96fd-f5159286a09e`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T2,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.599286Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b42-706f-8a77-e64789e49499",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-d065-7443-abe2-37470ac964c9",
      "document_id": "01a226aa-d065-7443-abe2-37470ac964c9",
      "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334"
    },
    "sha256": "afeba072e644d541ad6f43938f54a308dc77b2541b58900b82df72d7495e1334",
    "size_bytes": 1374
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
  "publish_requested_at": "2026-12-14T17:14:40.162153Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1374,
  "status": "active",
  "title": "Architecture artefact index \u2014 T2",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.162153Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T1 \u00b7 version: 1 \u00b7 owner: T1 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T1.\n\n## Entries\n\n21 artefact(s) are recorded for T1 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff89-02bd-7b6d-902e-ffa5902cc7f5`, `01a1ff8a-754f-70de-a63a-fa8d00596433`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T1,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.564264Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "document_id": "01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117"
    },
    "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
    "size_bytes": 1311
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": "2026-12-14T17:14:40.279090Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1311,
  "status": "active",
  "title": "Architecture artefact index \u2014 T1",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.279090Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T1 \u00b7 version: 1 \u00b7 owner: T1 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T1.\n\n## Entries\n\n21 artefact(s) are recorded for T1 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T1 Plan spine (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff89-02bd-7b6d-902e-ffa5902cc7f5`, `01a1ff8a-754f-70de-a63a-fa8d00596433`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T1,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.564264Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "document_id": "01a226aa-b177-73b9-9aa4-8ea7f2121b43",
      "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117"
    },
    "sha256": "2ad68c5da328ea8262819c331f2d8792fcaebbd38a97532d94c36487db6b8117",
    "size_bytes": 1311
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d32-7c81-8365-371217d16ef7",
  "publish_requested_at": "2026-12-14T17:14:40.279090Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1311,
  "status": "active",
  "title": "Architecture artefact index \u2014 T1",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.279090Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
error: database: pool timed out while waiting for an open connection
command terminated with exit code 1
FAILED: documents.request_publish: transport exited 1
```

```
== write: documents.compose ==
{
  "body": "# Requirements catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTen requirements. R1 to R4 fix the four surface sets \u2014 785 fr operations over 616 paths, 314 RM decorators, 67 Planka paths, and the active n8n operation tuples with the four named flows. R5 fixes the row schema at nine required keys with no extras. R6 makes the gate executable. R7 keeps the measurement read-only and off PgBouncer. R8 binds the sign-off to a hash. R9 restricts acceptance strings to used rows. R10 records the residual honestly: the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 usage inventory as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the inventory and its evidence must satisfy. Scope: surface enumeration, identity, classification, schema, gate, read-only discipline and sign-off. It was reconstructed retrospectively on 2026-11-26 from the verified gate and the signed SUMMARY, so each acceptance line names a check that actually ran rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:40.601192Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-91d0-723b-9f28-cb3e3f19c495",
      "document_id": "01a22776-91d0-723b-9f28-cb3e3f19c495",
      "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de"
    },
    "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
    "size_bytes": 1480
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1480,
  "status": "active",
  "title": "Requirements catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.601192Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTen requirements. R1 to R4 fix the four surface sets \u2014 785 fr operations over 616 paths, 314 RM decorators, 67 Planka paths, and the active n8n operation tuples with the four named flows. R5 fixes the row schema at nine required keys with no extras. R6 makes the gate executable. R7 keeps the measurement read-only and off PgBouncer. R8 binds the sign-off to a hash. R9 restricts acceptance strings to used rows. R10 records the residual honestly: the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 usage inventory as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the inventory and its evidence must satisfy. Scope: surface enumeration, identity, classification, schema, gate, read-only discipline and sign-off. It was reconstructed retrospectively on 2026-11-26 from the verified gate and the signed SUMMARY, so each acceptance line names a check that actually ran rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:40.601192Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-91d0-723b-9f28-cb3e3f19c495",
      "document_id": "01a22776-91d0-723b-9f28-cb3e3f19c495",
      "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de"
    },
    "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
    "size_bytes": 1480
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1480,
  "status": "active",
  "title": "Requirements catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.601192Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder map \u2014 usage inventory\n\n## Metadata\n\nRetrospective matrix for S00, authored 2026-11-26 from the slice plan docs/plans/slices/S00-usage-inventory.md and the rework note docs/evidence/rework/S00.md. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix actors on the influence, interest and engagement axes. The sponsoring group decides the tranche-0 authorisation and the exit criteria that consume the inventory. The programme owner reviews and signs the SUMMARY, and that signature states that every used id will be built and every dropped id will not. The programme architect is responsible for the seven A\u2013D artefacts and the retrospective record. The S0 executor, a fresh session running the plan verbatim, performs steps 0\u201314 read-only. Later slices consume parity_ids and S14 gates on 100 % of used, while the estate operator supplies the read-only access that makes the measurement possible.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as dependency, because the requirements fix what each actor receives from the inventory. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the measurement so each concern has a named owner and a stated engagement. Scope: the stakeholders of the usage inventory and its signed contract. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the inventory after the 2026-11-08 sign-off.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.755193Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-499d-778b-942e-56ebf602178f",
      "document_id": "01a22776-499d-778b-942e-56ebf602178f",
      "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212"
    },
    "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
    "size_bytes": 1712
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:40.704234Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1712,
  "status": "active",
  "title": "Stakeholder map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.704234Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 usage inventory\n\n## Metadata\n\nRetrospective matrix for S00, authored 2026-11-26 from the slice plan docs/plans/slices/S00-usage-inventory.md and the rework note docs/evidence/rework/S00.md. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix actors on the influence, interest and engagement axes. The sponsoring group decides the tranche-0 authorisation and the exit criteria that consume the inventory. The programme owner reviews and signs the SUMMARY, and that signature states that every used id will be built and every dropped id will not. The programme architect is responsible for the seven A\u2013D artefacts and the retrospective record. The S0 executor, a fresh session running the plan verbatim, performs steps 0\u201314 read-only. Later slices consume parity_ids and S14 gates on 100 % of used, while the estate operator supplies the read-only access that makes the measurement possible.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 usage inventory as dependency, because the requirements fix what each actor receives from the inventory. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the measurement so each concern has a named owner and a stated engagement. Scope: the stakeholders of the usage inventory and its signed contract. It was reconstructed retrospectively on 2026-11-26 from the recorded roles rather than from a live elicitation, and it does not claim that any actor re-accepted the inventory after the 2026-11-08 sign-off.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.755193Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-499d-778b-942e-56ebf602178f",
      "document_id": "01a22776-499d-778b-942e-56ebf602178f",
      "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212"
    },
    "sha256": "9cf2821cdd653aa8ddb8b977e32ceb73a88d58e965f4ff7f7658b95b6641c212",
    "size_bytes": 1712
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:40.704234Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1712,
  "status": "active",
  "title": "Stakeholder map \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.704234Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T11 \u00b7 version: 1 \u00b7 owner: T11 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T11.\n\n## Entries\n\n21 artefact(s) are recorded for T11 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff8d-a0ad-7a91-b026-d9a2575daa3f`, `01a1ff8f-08ee-7bc5-bb39-81304d03c4ef`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T11,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.624605Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "document_id": "01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131"
    },
    "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
    "size_bytes": 1442
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
  "publish_requested_at": "2026-12-14T17:14:40.685198Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1442,
  "status": "active",
  "title": "Architecture artefact index \u2014 T11",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.685198Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Architecture artefact\n\n## Metadata\n\nType: index \u00b7 title: Architecture Artefact Index \u2014 T11 \u00b7 version: 1 \u00b7 owner: T11 \u00b7\nreviewer: the architecture board \u00b7 phase: G \u00b7 plateau:\ncapability \u00b7 related project: T11.\n\n## Entries\n\n21 artefact(s) are recorded for T11 (12 catalog, 6 diagram, 3 matrix).\nThe first entries: `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Driver/Goal/Objective Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, superseded); `Requirements Catalog \u2014 T11 Metrics, metering and maturity (Phase A)` (catalog, approved).\n\n## Links\n\n2 contract(s) govern this project (`01a1ff8d-a0ad-7a91-b026-d9a2575daa3f`, `01a1ff8f-08ee-7bc5-bb39-81304d03c4ef`);\neach artefact row carries its `contract_id` and its `phase_code`, and the index links to the\nproject's published documents.\n\n## Document\n\nThis index is the project's architecture-artefact document: it names every artefact recorded for T11,\nits kind, its version and its status, and the contracts it traces to. It is generated from the live\nrecord (`architecture.artifacts`) rather than re-authored.\n",
  "card_id": null,
  "category": "architecture-artifact",
  "content_hash": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.624605Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact",
      "claim_id": "output:01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "document_id": "01a226aa-c101-7435-92c3-2f6fcdd994a4",
      "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131"
    },
    "sha256": "e33688e3db3a804619d0ca1fd67ea97329fb06897cf2cae75ad5cf432303c131",
    "size_bytes": 1442
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
  "publish_requested_at": "2026-12-14T17:14:40.685198Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1442,
  "status": "active",
  "title": "Architecture artefact index \u2014 T11",
  "unit": null,
  "updated_at": "2026-12-14T17:14:40.685198Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/goal/objective \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the cost of porting blind; G1 measures first and drops zero-usage surface. D2 records the empty starting tree; G2 makes the inventory the programme's first signed contract. D3 records the declaration-count trap; G3 measures the served operations and the handlers the spec omits. D4 records the 24-hour window; G4 requires two samples and a positive control. D5 separates idle from unused; G5 fixes the evidence precedence. D6 records the n8n flood; G6 measures operation tuples and keeps flows as a named set.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 usage inventory as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the inventory exists and what the measurement is meant to achieve. Scope: the drivers and goals of measuring usage before any porting begins. It was authored retrospectively on 2026-11-26 from the plan and the rework note, and it records the objective the plan set rather than claiming that a later reader can reproduce the sampling.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:37.019911Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "document_id": "01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8"
    },
    "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
    "size_bytes": 1524
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:42.957876Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1524,
  "status": "active",
  "title": "Driver/goal/objective \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:42.957876Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the cost of porting blind; G1 measures first and drops zero-usage surface. D2 records the empty starting tree; G2 makes the inventory the programme's first signed contract. D3 records the declaration-count trap; G3 measures the served operations and the handlers the spec omits. D4 records the 24-hour window; G4 requires two samples and a positive control. D5 separates idle from unused; G5 fixes the evidence precedence. D6 records the n8n flood; G6 measures operation tuples and keeps flows as a named set.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 usage inventory as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the inventory exists and what the measurement is meant to achieve. Scope: the drivers and goals of measuring usage before any porting begins. It was authored retrospectively on 2026-11-26 from the plan and the rework note, and it records the objective the plan set rather than claiming that a later reader can reproduce the sampling.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:37.019911Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "document_id": "01a22776-6d9c-71a6-b9fd-089bb8c92ea0",
      "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8"
    },
    "sha256": "5731a557543791d19eba5055cf4b4ed026b503e9fe0c4804169cde14e05576f8",
    "size_bytes": 1524
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:42.957876Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1524,
  "status": "active",
  "title": "Driver/goal/objective \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:42.957876Z",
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
  "created_at": "2026-12-14T17:14:43.373458Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-8320-712b-8551-2960cd6905cb as a new version with the same body (sha256 2d406465e8eb), then publish 01a2758c-7f9c-70d2-8fa9-95906c9fab95 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-ae5c-7e96-89de-9f003bc4bfbd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:43.373458Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-8320-712b-8551-2960cd6905cb as a new version with the same body (sha256 2d406465e8eb), then publish 01a2758c-7f9c-70d2-8fa9-95906c9fab95 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-ae5c-7e96-89de-9f003bc4bfbd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-7f9c-70d2-8fa9-95906c9fab95",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-7f9c-70d2-8fa9-95906c9fab95",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:43.858889Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-a207-773f-b403-9cfae588bf93 as a new version with the same body (sha256 716c80b54f21), then publish 01a2758c-874d-77c0-9f43-0feece56204c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b195-7891-9c9e-2a26719f3572",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-874d-77c0-9f43-0feece56204c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-874d-77c0-9f43-0feece56204c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:43.858889Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-a207-773f-b403-9cfae588bf93 as a new version with the same body (sha256 716c80b54f21), then publish 01a2758c-874d-77c0-9f43-0feece56204c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b195-7891-9c9e-2a26719f3572",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-874d-77c0-9f43-0feece56204c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-874d-77c0-9f43-0feece56204c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:44.101463Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-926a-759e-9061-8d95a7f98212 as a new version with the same body (sha256 1e079417fb4d), then publish 01a2758c-87b1-73d5-b64e-01ba9b0b805c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b210-7bf4-b2b4-350451b1d997",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:44.101463Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-926a-759e-9061-8d95a7f98212 as a new version with the same body (sha256 1e079417fb4d), then publish 01a2758c-87b1-73d5-b64e-01ba9b0b805c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b210-7bf4-b2b4-350451b1d997",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-87b1-73d5-b64e-01ba9b0b805c",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-87b1-73d5-b64e-01ba9b0b805c",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:45.889834Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-b177-73b9-9aa4-8ea7f2121b43 as a new version with the same body (sha256 2ad68c5da328), then publish 01a2758c-8b23-7687-ba3e-34985b0683b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b7ed-7192-bc7e-aa5b5d4014a3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b23-7687-ba3e-34985b0683b5",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:45.889834Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-b177-73b9-9aa4-8ea7f2121b43 as a new version with the same body (sha256 2ad68c5da328), then publish 01a2758c-8b23-7687-ba3e-34985b0683b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b7ed-7192-bc7e-aa5b5d4014a3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b23-7687-ba3e-34985b0683b5",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b23-7687-ba3e-34985b0683b5",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:45.879896Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-d065-7443-abe2-37470ac964c9 as a new version with the same body (sha256 afeba072e644), then publish 01a2758c-8b42-706f-8a77-e64789e49499 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b7df-7f31-bbed-8b96bbd5c298",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b42-706f-8a77-e64789e49499",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b42-706f-8a77-e64789e49499",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:45.879896Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-d065-7443-abe2-37470ac964c9 as a new version with the same body (sha256 afeba072e644), then publish 01a2758c-8b42-706f-8a77-e64789e49499 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b7df-7f31-bbed-8b96bbd5c298",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b42-706f-8a77-e64789e49499",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b42-706f-8a77-e64789e49499",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:46.084785Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-499d-778b-942e-56ebf602178f as a new version with the same body (sha256 9cf2821cdd65), then publish 01a2758c-8bde-704a-ab58-7f37721e38e9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b8d7-7435-a26d-8916c05f8094",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8bde-704a-ab58-7f37721e38e9",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:46.084785Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-499d-778b-942e-56ebf602178f as a new version with the same body (sha256 9cf2821cdd65), then publish 01a2758c-8bde-704a-ab58-7f37721e38e9 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-b8d7-7435-a26d-8916c05f8094",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8bde-704a-ab58-7f37721e38e9",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8bde-704a-ab58-7f37721e38e9",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTen requirements. R1 to R4 fix the four surface sets \u2014 785 fr operations over 616 paths, 314 RM decorators, 67 Planka paths, and the active n8n operation tuples with the four named flows. R5 fixes the row schema at nine required keys with no extras. R6 makes the gate executable. R7 keeps the measurement read-only and off PgBouncer. R8 binds the sign-off to a hash. R9 restricts acceptance strings to used rows. R10 records the residual honestly: the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 usage inventory as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the inventory and its evidence must satisfy. Scope: surface enumeration, identity, classification, schema, gate, read-only discipline and sign-off. It was reconstructed retrospectively on 2026-11-26 from the verified gate and the signed SUMMARY, so each acceptance line names a check that actually ran rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:40.601192Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-91d0-723b-9f28-cb3e3f19c495",
      "document_id": "01a22776-91d0-723b-9f28-cb3e3f19c495",
      "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de"
    },
    "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
    "size_bytes": 1480
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:45.982407Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1480,
  "status": "active",
  "title": "Requirements catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:45.982407Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 usage inventory\n\n## Metadata\n\nRetrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.\n\n## Entries\n\nTen requirements. R1 to R4 fix the four surface sets \u2014 785 fr operations over 616 paths, 314 RM decorators, 67 Planka paths, and the active n8n operation tuples with the four named flows. R5 fixes the row schema at nine required keys with no extras. R6 makes the gate executable. R7 keeps the measurement read-only and off PgBouncer. R8 binds the sign-off to a hash. R9 restricts acceptance strings to used rows. R10 records the residual honestly: the samples are dated and a re-measurement is not recoverable.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 usage inventory as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the inventory and its evidence must satisfy. Scope: surface enumeration, identity, classification, schema, gate, read-only discipline and sign-off. It was reconstructed retrospectively on 2026-11-26 from the verified gate and the signed SUMMARY, so each acceptance line names a check that actually ran rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:40.601192Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22776-91d0-723b-9f28-cb3e3f19c495",
      "document_id": "01a22776-91d0-723b-9f28-cb3e3f19c495",
      "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de"
    },
    "sha256": "07c78588e702c9faabaa2d6c89f211bf64470d2122c590cb1622a37918be30de",
    "size_bytes": 1480
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d26-7573-9b0c-e0f60af92003",
  "publish_requested_at": "2026-12-14T17:14:45.982407Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1480,
  "status": "active",
  "title": "Requirements catalog \u2014 usage inventory",
  "unit": null,
  "updated_at": "2026-12-14T17:14:45.982407Z",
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
  "created_at": "2026-12-14T17:14:47.347492Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-c101-7435-92c3-2f6fcdd994a4 as a new version with the same body (sha256 e33688e3db3a), then publish 01a2758c-8b5d-704f-a3eb-3461c35afb7b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-bdb0-7534-96e1-f315783f5d4c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:47.347492Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact output 01a226aa-c101-7435-92c3-2f6fcdd994a4 as a new version with the same body (sha256 e33688e3db3a), then publish 01a2758c-8b5d-704f-a3eb-3461c35afb7b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-bdb0-7534-96e1-f315783f5d4c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b5d-704f-a3eb-3461c35afb7b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b5d-704f-a3eb-3461c35afb7b",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:48.344732Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-6d9c-71a6-b9fd-089bb8c92ea0 as a new version with the same body (sha256 5731a5575437), then publish 01a2758c-94bb-76a7-9b0f-2476d3c23104 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-c193-7857-b480-423456c7b048",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:48.344732Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-6d9c-71a6-b9fd-089bb8c92ea0 as a new version with the same body (sha256 5731a5575437), then publish 01a2758c-94bb-76a7-9b0f-2476d3c23104 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-c193-7857-b480-423456c7b048",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-94bb-76a7-9b0f-2476d3c23104",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-94bb-76a7-9b0f-2476d3c23104",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:51.797217Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-91d0-723b-9f28-cb3e3f19c495 as a new version with the same body (sha256 07c78588e702), then publish 01a2758c-a2b3-704f-90b6-1cd65c116456 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-cf0b-782f-ad70-7bfc8181d8be",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-a2b3-704f-90b6-1cd65c116456",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:14:51.797217Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22776-91d0-723b-9f28-cb3e3f19c495 as a new version with the same body (sha256 07c78588e702), then publish 01a2758c-a2b3-704f-90b6-1cd65c116456 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758c-cf0b-782f-ad70-7bfc8181d8be",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-a2b3-704f-90b6-1cd65c116456",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-a2b3-704f-90b6-1cd65c116456",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "---\nartefact: GW-A9\ntype: closure-review\ncategory: closure-review\nproject: GEMBA-WALK\nversion: 1\nstatus: draft\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 Closure review (GW-A9)\n\n> Draft prepared at S4 (#817). It records the acceptance evidence and the recommendation; the\n> decision is not this session's to make.\n\n## Outcome vs acceptance\n\nThe S4 acceptance parts are met: the instrument is green; every destination is verified; the\naccessibility budgets are met; the performance budgets are met after the soak protocol correction\n(1.059\u00d7). The per-part records are GW-A8 (`07-governance-and-evidence.md` \u00a7Evidence).\n\n## Evidence\n\n| Record | What it proves |\n|---|---|\n| `docs/evidence/walk-gate-audit.md` | the slice-gate audit: 40 destination modules read at `main@8430123a7`; every non-live state matches `apps/web` or is a recorded, sanctioned divergence; #910 and #912 own the gaps |\n| `docs/evidence/walk-a11y.md` | the accessibility budgets met: keyboard path, focus in sheets, 390 px and 200 % zoom, 44 px controls, WCAG 2.2 AA contrast |\n| `docs/evidence/walk-perf.md` | the performance budgets met: shell 36.2 KB, frames p95 16.7 ms, soak 1.059\u00d7 \u2014 first=3786641, last=4011855 B over 702 visits, warm baseline |\n| `docs/evidence/walk-coverage.json` | the coverage record: 56 routes, 0 absent; the P6 gate reads the suite's report to mark them verified |\n\n## Open items\n\n- **Primacy is not claimed \u2014 it is the owner's decision (D-S4-3), and the default stands: the walk remains an alternative client and `apps/web` stays normative.** Closed by the owner's recorded decision.\n- GW-A8 and GW-A9 are unpublished. Closed by the live publish and a hash-equal read-back.\n- #910 and #912 are open follow-ons. Closed by the owning wings' units.\n\n## Decision\n\n`pending` \u2014 the closure requires a distinct seat (the requester cannot approve) and a published,\nhash-equal body. No approval is recorded here.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.536618Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2275d-7b31-765b-abb0-76da467e57c3",
      "document_id": "01a2275d-7b31-765b-abb0-76da467e57c3",
      "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f"
    },
    "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
    "size_bytes": 1970,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:15:12.514938Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1970,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Closure review (GW-A9)",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:15:12.514938Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "---\nartefact: GW-A9\ntype: closure-review\ncategory: closure-review\nproject: GEMBA-WALK\nversion: 1\nstatus: draft\nowner: programme-manager\nreviewer: Architecture Board\nreview_date: 2026-12-03\n---\n\n# GEMBA-WALK \u2014 Closure review (GW-A9)\n\n> Draft prepared at S4 (#817). It records the acceptance evidence and the recommendation; the\n> decision is not this session's to make.\n\n## Outcome vs acceptance\n\nThe S4 acceptance parts are met: the instrument is green; every destination is verified; the\naccessibility budgets are met; the performance budgets are met after the soak protocol correction\n(1.059\u00d7). The per-part records are GW-A8 (`07-governance-and-evidence.md` \u00a7Evidence).\n\n## Evidence\n\n| Record | What it proves |\n|---|---|\n| `docs/evidence/walk-gate-audit.md` | the slice-gate audit: 40 destination modules read at `main@8430123a7`; every non-live state matches `apps/web` or is a recorded, sanctioned divergence; #910 and #912 own the gaps |\n| `docs/evidence/walk-a11y.md` | the accessibility budgets met: keyboard path, focus in sheets, 390 px and 200 % zoom, 44 px controls, WCAG 2.2 AA contrast |\n| `docs/evidence/walk-perf.md` | the performance budgets met: shell 36.2 KB, frames p95 16.7 ms, soak 1.059\u00d7 \u2014 first=3786641, last=4011855 B over 702 visits, warm baseline |\n| `docs/evidence/walk-coverage.json` | the coverage record: 56 routes, 0 absent; the P6 gate reads the suite's report to mark them verified |\n\n## Open items\n\n- **Primacy is not claimed \u2014 it is the owner's decision (D-S4-3), and the default stands: the walk remains an alternative client and `apps/web` stays normative.** Closed by the owner's recorded decision.\n- GW-A8 and GW-A9 are unpublished. Closed by the live publish and a hash-equal read-back.\n- #910 and #912 are open follow-ons. Closed by the owning wings' units.\n\n## Decision\n\n`pending` \u2014 the closure requires a distinct seat (the requester cannot approve) and a published,\nhash-equal body. No approval is recorded here.\n",
  "card_id": null,
  "category": "closure-review",
  "content_hash": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T17:14:34.536618Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
  "kind": "document",
  "meta": {
    "category": "closure-review",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "closure-review",
      "claim_id": "output:01a2275d-7b31-765b-abb0-76da467e57c3",
      "document_id": "01a2275d-7b31-765b-abb0-76da467e57c3",
      "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f"
    },
    "sha256": "e80bd0301cf20898d3d26cdcc25da487d68562d185164d280e3027dac764df7f",
    "size_bytes": 1970,
    "unit": "GEMBA-WALK"
  },
  "parent_document_id": null,
  "project_id": "01a21af4-f064-79b3-b302-7d9d81f9d072",
  "publish_requested_at": "2026-12-14T17:15:12.514938Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1970,
  "status": "active",
  "title": "GEMBA-WALK \u2014 Closure review (GW-A9)",
  "unit": "GEMBA-WALK",
  "updated_at": "2026-12-14T17:15:12.514938Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:15:17.275912Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2275d-7b31-765b-abb0-76da467e57c3 as a new version with the same body (sha256 e80bd0301cf2), then publish 01a2758c-8b02-7562-903e-b28d56ea08bf under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758d-328c-75a5-b01f-af8b715badfc",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b02-7562-903e-b28d56ea08bf",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T17:15:17.275912Z",
  "decisions": [],
  "description": "Re-author the closure-review output 01a2275d-7b31-765b-abb0-76da467e57c3 as a new version with the same body (sha256 e80bd0301cf2), then publish 01a2758c-8b02-7562-903e-b28d56ea08bf under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a2758d-328c-75a5-b01f-af8b715badfc",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a2758c-8b02-7562-903e-b28d56ea08bf",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a2758c-8b02-7562-903e-b28d56ea08bf",
  "version": 1
}
```
