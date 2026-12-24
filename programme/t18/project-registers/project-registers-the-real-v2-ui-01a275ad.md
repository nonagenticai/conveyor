---
document_id: "01a275ad-1d9d-72d8-bfa0-03020655ac9d"
version: 1
title: "Project Registers — The real V2 UI"
project: "T18"
unit: "artefact:T18:project-registers:fe6bb235c41242ad"
category: "project-registers"
published_at: "2026-12-14T17:53:50.393207+00:00"
---

# Project Registers — The real V2 UI

## Risks

The Risks register for Project Registers — The real V2 UI holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T18-R1 is recorded as "The stale V2 coverage record cannot be regenerated before the tranche-4 review" with status `open` (severity high, probability high, impact 3, version 1). The recorded description states: docs/evidence/v2-coverage.json is stale: it reports seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1. The Phase-G review and the evidence Gap both record the stale record, so no acceptance claim may rest on it until it is regenerated from apps/web/src/app.rs and the present specs. The recorded response is: regenerate the record from the route table and the specs at the next tranche-4 review and record the check result as evidence The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R5 The V2 coverage record reports exists only from a real route and a present spec; a *Gate is extend naming its owner.. The row identifier is 01a22404-ea59-7191-b5dc-ef8b574593e5, created at 2026-11-28T21:17:11.639191+00:00 and updated at 2026-11-28T21:17:11.639191+00:00.

T18-R2 is recorded as "Tools and the architecture destination remain honest gates with no destination spec" with status `open` (severity high, probability medium, impact 4, version 1). The recorded description states: apps/web/src/app.rs registers /tools and /design/adm, but they render ToolsGate and AdmGate; there is no tools.spec.ts and admin.spec.ts covers /settings/admin rather than the ADM rail. R2 says a gate route is not a destination, so the SPEC_V2 section 12 gate cannot pass while those four coverage rows read extend. The recorded response is: deliver the tools and architecture destinations under T18-4 (issue #565) with their own specs, or record the gate and its owning slice as an accepted limit at the review The recorded owner is the T18 lane under the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are requirements: R2 Every SPEC_V2 §10.5 destination has a real V2 route and screen module; a gate route is not a destination.; R7 A destination whose owning slice is absent renders not yet live, names the missing action or slice, and keeps its route.. The row identifier is 01a22404-f043-7edc-8da2-cfbf76625489, created at 2026-11-28T21:17:13.152583+00:00 and updated at 2026-11-28T21:17:13.152583+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "docs/evidence/v2-coverage.json is stale: it reports seven destination rows as exists and four as extend (Architecture, Improve, Operations, Tools) while build-v2-coverage.py --check exits 1. The Phase-G review and the evidence Gap both record the stale record, so no acceptance claim may rest on it until it is regenerated from apps/web/src/app.rs and the present specs.",
      "code": "T18-R1",
      "created_at": "2026-11-28T21:17:11.639191+00:00",
      "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R5 The V2 coverage record reports exists only from a real route and a present spec; a *Gate is extend naming its owner."
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "high",
      "programme_id": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": "regenerate the record from the route table and the specs at the next tranche-4 review and record the check result as evidence",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review",
      "updated_at": "2026-11-28T21:17:11.639191+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "apps/web/src/app.rs registers /tools and /design/adm, but they render ToolsGate and AdmGate; there is no tools.spec.ts and admin.spec.ts covers /settings/admin rather than the ADM rail. R2 says a gate route is not a destination, so the SPEC_V2 section 12 gate cannot pass while those four coverage rows read extend.",
      "code": "T18-R2",
      "created_at": "2026-11-28T21:17:13.152583+00:00",
      "id": "01a22404-f043-7edc-8da2-cfbf76625489",
      "impact": 4,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [],
        "requirements": [
          "R2 Every SPEC_V2 \u00a710.5 destination has a real V2 route and screen module; a gate route is not a destination.",
          "R7 A destination whose owning slice is absent renders not yet live, names the missing action or slice, and keeps its route."
        ]
      },
      "meta": {
        "owner": "the T18 lane under the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": "deliver the tools and architecture destinations under T18-4 (issue #565) with their own specs, or record the gate and its owning slice as an accepted limit at the review",
      "review_at": "2026-12-15",
      "severity": "high",
      "status": "open",
      "title": "Tools and the architecture destination remain honest gates with no destination spec",
      "updated_at": "2026-11-28T21:17:13.152583+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — The real V2 UI holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T18-I1 is recorded as "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked" with status `open` (version 1). The recorded description states: The project meta.issues are [559, 562, 563, 564, 565, 566]; issues #559, #562, #563, #564 and #629 are closed, #565 and #566 remain open, and #630 is blocked. The Phase-G review names the two open units as the reason the SPEC_V2 section 12 gate is not met. The row identifier is 01a22404-f623-7c47-b324-bfed72ef39dc, created at 2026-11-28T21:17:14.656899+00:00 and updated at 2026-11-28T21:17:14.656899+00:00.

T18-I2 is recorded as "The project row still records measured_status proposed and plan_status draft while construction has advanced" with status `open` (version 1). The recorded description states: The snapshot project row at version 1 records status active with meta.measured_status proposed and meta.plan_status draft, although apps/web already carries the destination routes and specs measured in the evidence output. The review records the contradiction rather than smoothing it. The row identifier is 01a22404-fc0c-70c0-b7de-40bfd889daad, created at 2026-11-28T21:17:16.168862+00:00 and updated at 2026-11-28T21:17:16.168862+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The project meta.issues are [559, 562, 563, 564, 565, 566]; issues #559, #562, #563, #564 and #629 are closed, #565 and #566 remain open, and #630 is blocked. The Phase-G review names the two open units as the reason the SPEC_V2 section 12 gate is not met.",
      "code": "T18-I1",
      "created_at": "2026-11-28T21:17:14.656899+00:00",
      "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked",
      "updated_at": "2026-11-28T21:17:14.656899+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The snapshot project row at version 1 records status active with meta.measured_status proposed and meta.plan_status draft, although apps/web already carries the destination routes and specs measured in the evidence output. The review records the contradiction rather than smoothing it.",
      "code": "T18-I2",
      "created_at": "2026-11-28T21:17:16.168862+00:00",
      "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced",
      "updated_at": "2026-11-28T21:17:16.168862+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — The real V2 UI holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T18-A1 is recorded as "The routes and specs measured in apps/web are T18's delivery" with status `held` (version 1). The recorded description states: The evidence output reads apps/web/src/app.rs and apps/web/e2e on 2026-11-24 and counts the twelve registered paths and eleven specs as T18's construction; the pack assumes those merged files are the T18 units' work because issues #559, #562, #563, #564 and #629 are closed against them. The row identifier is 01a22405-0277-756f-b988-4a49fadfcbb6, created at 2026-11-28T21:17:17.810986+00:00 and updated at 2026-11-28T21:17:17.810986+00:00.

T18-A2 is recorded as "The 2026-11-24 snapshot is the authoritative record for T18" with status `held` (version 1). The recorded description states: The delivery contract judges acceptance against the retained snapshot /tmp/conv526-r2b-snap/data, and this checker refuses any id that appears nowhere in it; the pack therefore assumes the snapshot is complete and current for the project at 2026-11-24. The row identifier is 01a22405-09b8-74d0-8ea2-796edf1b1ca2, created at 2026-11-28T21:17:19.669935+00:00 and updated at 2026-11-28T21:17:19.669935+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The evidence output reads apps/web/src/app.rs and apps/web/e2e on 2026-11-24 and counts the twelve registered paths and eleven specs as T18's construction; the pack assumes those merged files are the T18 units' work because issues #559, #562, #563, #564 and #629 are closed against them.",
      "code": "T18-A1",
      "created_at": "2026-11-28T21:17:17.810986+00:00",
      "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The routes and specs measured in apps/web are T18's delivery",
      "updated_at": "2026-11-28T21:17:17.810986+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The delivery contract judges acceptance against the retained snapshot /tmp/conv526-r2b-snap/data, and this checker refuses any id that appears nowhere in it; the pack therefore assumes the snapshot is complete and current for the project at 2026-11-24.",
      "code": "T18-A2",
      "created_at": "2026-11-28T21:17:19.669935+00:00",
      "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "held",
      "title": "The 2026-11-24 snapshot is the authoritative record for T18",
      "updated_at": "2026-11-28T21:17:19.669935+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — The real V2 UI holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T18-D1 is recorded as "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12" with status `open` (version 1). The recorded description states: meta.depends_on names T0, T1, T2, T3 and P0, and the project brief's Dependencies section adds the acceptance-blocked-by set: each destination's live scenarios wait on its owning slice, and the T12 organisation loop is the final spec. The row identifier is 01a22405-0f74-7990-bdcc-46e5526a8a9d, created at 2026-11-28T21:17:21.133178+00:00 and updated at 2026-11-28T21:17:21.133178+00:00.

T18-D2 is recorded as "The T12 organisation loop gates acceptance through issue #566" with status `open` (version 1). The recorded description states: R9 makes the T12 organisation loop the final destination spec, and the Phase-G review records that the loop has no spec and issue #566 is open and blocked. Acceptance therefore depends on T12 and T18-5 before the SPEC_V2 section 12 gate can be judged. The row identifier is 01a22405-15d2-7382-b544-f502f6729c87, created at 2026-11-28T21:17:22.76413+00:00 and updated at 2026-11-28T21:17:22.76413+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "meta.depends_on names T0, T1, T2, T3 and P0, and the project brief's Dependencies section adds the acceptance-blocked-by set: each destination's live scenarios wait on its owning slice, and the T12 organisation loop is the final spec.",
      "code": "T18-D1",
      "created_at": "2026-11-28T21:17:21.133178+00:00",
      "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12",
      "updated_at": "2026-11-28T21:17:21.133178+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "R9 makes the T12 organisation loop the final destination spec, and the Phase-G review records that the loop has no spec and issue #566 is open and blocked. Acceptance therefore depends on T12 and T18-5 before the SPEC_V2 section 12 gate can be judged.",
      "code": "T18-D2",
      "created_at": "2026-11-28T21:17:22.76413+00:00",
      "id": "01a22405-15d2-7382-b544-f502f6729c87",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The T12 organisation loop gates acceptance through issue #566",
      "updated_at": "2026-11-28T21:17:22.76413+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — The real V2 UI holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

T18-B1 is recorded as "The programme measures the live application instead of the design mock" with status `open` (version 1). The recorded description states: The coverage instrument resolves each SPEC_V2 §10.5 destination against a real route in apps/web/src/app.rs and a present Playwright spec, so exists can no longer be credited from docs/design; Phase A driver D1 and goal G1 record the same correction. The row identifier is 01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1, created at 2026-11-28T21:17:24.353275+00:00 and updated at 2026-11-28T21:17:24.353275+00:00.

T18-B2 is recorded as "Every V2 destination is a route behind one shell with its own spec" with status `open` (version 1). The recorded description states: apps/web registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools behind the single Router, and apps/web/e2e carries the shell plus ten destination specs, so a tenant reaches the destinations from the app rather than a static page. The row identifier is 01a22405-227c-7f20-88af-7efc946a0123, created at 2026-11-28T21:17:26.011091+00:00 and updated at 2026-11-28T21:17:26.011091+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The coverage instrument resolves each SPEC_V2 \u00a710.5 destination against a real route in apps/web/src/app.rs and a present Playwright spec, so exists can no longer be credited from docs/design; Phase A driver D1 and goal G1 record the same correction.",
      "code": "T18-B1",
      "created_at": "2026-11-28T21:17:24.353275+00:00",
      "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The programme measures the live application instead of the design mock",
      "updated_at": "2026-11-28T21:17:24.353275+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "apps/web registers /portfolio, /portfolio/:programme_id, /programme, /organisation, /procedures, /authoring, /plan, /improve, /operations, /execution, /design/adm and /tools behind the single Router, and apps/web/e2e carries the shell plus ten destination specs, so a tenant reaches the destinations from the app rather than a static page.",
      "code": "T18-B2",
      "created_at": "2026-11-28T21:17:26.011091+00:00",
      "id": "01a22405-227c-7f20-88af-7efc946a0123",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "Every V2 destination is a route behind one shell with its own spec",
      "updated_at": "2026-11-28T21:17:26.011091+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — The real V2 UI holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-T18-35c77e is recorded as "The retrospective rework of T18" with status `approved` (version 2). The recorded description states: The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22405-2922-7b24-8caf-9a825acc6f07. The row identifier is 01a22405-dbcd-742b-9b50-19f2c135c77e, created at 2026-11-28T21:18:13.44815+00:00 and updated at 2026-11-28T21:18:17.388743+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22405-2922-7b24-8caf-9a825acc6f07",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-T18-35c77e",
      "created_at": "2026-11-28T21:18:13.44815+00:00",
      "id": "01a22405-dbcd-742b-9b50-19f2c135c77e",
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
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of T18",
      "updated_at": "2026-11-28T21:18:17.388743+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — The real V2 UI registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- T18-R1 (Risks): requirements: R5 The V2 coverage record reports exists only from a real route and a present spec; a *Gate is extend naming its owner..
- T18-R2 (Risks): requirements: R2 Every SPEC_V2 §10.5 destination has a real V2 route and screen module; a gate route is not a destination.; R7 A destination whose owning slice is absent renders not yet live, names the missing action or slice, and keeps its route..
