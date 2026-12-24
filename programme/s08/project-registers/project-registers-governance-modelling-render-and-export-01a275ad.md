---
document_id: "01a275ad-c07c-708e-a646-fb8efe2ff744"
version: 1
title: "Project Registers — Governance, modelling, render and export"
project: "S08"
unit: "artefact:S08:project-registers:fb8b47220c7f61ec"
category: "project-registers"
published_at: "2026-12-14T17:55:12.041297+00:00"
---

# Project Registers — Governance, modelling, render and export

## Risks

The Risks register for Project Registers — Governance, modelling, render and export holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S08-R1 is recorded as "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven" with status `open` (severity medium, probability medium, impact 3, version 1). The recorded description states: The slice plan's open question 5 records the ArchiMate XMI flavour as the Open Group 3.2 exchange format and the Archi 5.10 round-trip as a manual check. The automated xmi_roundtrip test proves the canonical multiset, the re-export equality and the unsupported[] reporting for the checked-in fixtures, but it does not run a third-party Archi import. Until a manual Archi round-trip is recorded, the interoperability claim rests on the format subset and the codec's own tests. The recorded response is: Run one manual Archi 5.10 import and re-export against the S08 profile, record the document and the observed unsupported constructs, and re-read this risk on that evidence. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D4 XMI is profile-scoped with stated guarantees. requirements: R6 XMI round-trip; R4 golden render. The row identifier is 01a22836-8a11-7a6b-8f31-2df3f14f2ae2, created at 2026-11-29T16:49:52.372511+00:00 and updated at 2026-11-29T16:49:52.372511+00:00.

S08-R2 is recorded as "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live" with status `open` (severity medium, probability medium, impact 2, version 1). The recorded description states: The §7.2 completion record measured zero rows in RM's architecture and UML tables, so the ArchiMate and UML profiles were derived from the 61-concept registry, fr's render map and the standard rather than from live consumer data. The fit is argued from three consumers and the registry, not measured against a populated RM estate. A future RM import could surface a kind the profile defers; the profile is versioned, so adding a kind is a data change with a ruleset bump only when a rule's meaning changes. The recorded response is: If RM's modelling tables become populated, re-run the three-consumer extract and record the kinds actually seen; add an in-profile kind rather than widen the renderer silently. The recorded owner is the programme architect (conveyor-e2e). The review date is recorded as 2026-12-15. Links recorded on the row are decisions: D2 Profiles are curated and versioned. requirements: R5 Profile rejection; R4 golden render. The row identifier is 01a22836-95e3-7849-8ae4-06c35dc1dd13, created at 2026-11-29T16:49:55.39071+00:00 and updated at 2026-11-29T16:49:55.39071+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The slice plan's open question 5 records the ArchiMate XMI flavour as the Open Group 3.2 exchange format and the Archi 5.10 round-trip as a manual check. The automated xmi_roundtrip test proves the canonical multiset, the re-export equality and the unsupported[] reporting for the checked-in fixtures, but it does not run a third-party Archi import. Until a manual Archi round-trip is recorded, the interoperability claim rests on the format subset and the codec's own tests.",
      "code": "S08-R1",
      "created_at": "2026-11-29T16:49:52.372511+00:00",
      "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
      "impact": 3,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D4 XMI is profile-scoped with stated guarantees"
        ],
        "requirements": [
          "R6 XMI round-trip",
          "R4 golden render"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": "Run one manual Archi 5.10 import and re-export against the S08 profile, record the document and the observed unsupported constructs, and re-read this risk on that evidence.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven",
      "updated_at": "2026-11-29T16:49:52.372511+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "The \u00a77.2 completion record measured zero rows in RM's architecture and UML tables, so the ArchiMate and UML profiles were derived from the 61-concept registry, fr's render map and the standard rather than from live consumer data. The fit is argued from three consumers and the registry, not measured against a populated RM estate. A future RM import could surface a kind the profile defers; the profile is versioned, so adding a kind is a data change with a ruleset bump only when a rule's meaning changes.",
      "code": "S08-R2",
      "created_at": "2026-11-29T16:49:55.39071+00:00",
      "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
      "impact": 2,
      "kind": "risk",
      "links": {
        "cards": [],
        "decisions": [
          "D2 Profiles are curated and versioned"
        ],
        "requirements": [
          "R5 Profile rejection",
          "R4 golden render"
        ]
      },
      "meta": {
        "owner": "the programme architect (conveyor-e2e)"
      },
      "owner_job_id": null,
      "probability": "medium",
      "programme_id": null,
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": "If RM's modelling tables become populated, re-run the three-consumer extract and record the kinds actually seen; add an in-profile kind rather than widen the renderer silently.",
      "review_at": "2026-12-15",
      "severity": "medium",
      "status": "open",
      "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live",
      "updated_at": "2026-11-29T16:49:55.39071+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Issues

The Issues register for Project Registers — Governance, modelling, render and export holds 2 recorded items from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

U3-EXC-S08 is recorded as "Out-of-sequence closure accepted as a retrospective exception (S08)" with status `accepted` (severity P0, version 1). The recorded description states: Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates. The row identifier is 01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040, created at 2026-11-21T01:17:21.578675+00:00 and updated at 2026-11-21T01:17:21.578675+00:00.

S08-I1 is recorded as "The record claimed built but carried no lifecycle set or Phase-G review" with status `closed` (severity high, version 1). The recorded description states: At the 2026-11-27 rework snapshot the S08 project row is closed at version 8 with no baseline, charter, contract, Phase A–D artefact set, Phase-G review or gate receipt. The product is built and measured on 2026-11-08, but the record's closure rested on the build claim alone. This pack supplies the missing lifecycle set and the Phase-G review retrospectively; the receipt at a fresh snapshot is the acceptance the closure names. The recorded response is: Supplied by this rework: the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract, the Phase-G review, the outputs and the closure review; re-verified by verify-project.py --project S08 at a fresh snapshot. The row identifier is 01a22836-a1ec-7d49-b74b-a2273bb7974d, created at 2026-11-29T16:49:58.476459+00:00 and updated at 2026-11-29T16:49:58.476459+00:00.

All 2 items keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 2,
  "rows": [
    {
      "baseline_ref": null,
      "body": "Closed in an unauthorised tranche before the tranche review; accepted by the delegate as a retrospective exception under the standing delegation. The project is reworked in its batch and re-closed through the gates.",
      "code": "U3-EXC-S08",
      "created_at": "2026-11-21T01:17:21.578675+00:00",
      "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": null,
      "review_at": null,
      "severity": "P0",
      "status": "accepted",
      "title": "Out-of-sequence closure accepted as a retrospective exception (S08)",
      "updated_at": "2026-11-21T01:17:21.578675+00:00",
      "version": 1
    },
    {
      "baseline_ref": null,
      "body": "At the 2026-11-27 rework snapshot the S08 project row is closed at version 8 with no baseline, charter, contract, Phase A\u2013D artefact set, Phase-G review or gate receipt. The product is built and measured on 2026-11-08, but the record's closure rested on the build claim alone. This pack supplies the missing lifecycle set and the Phase-G review retrospectively; the receipt at a fresh snapshot is the acceptance the closure names.",
      "code": "S08-I1",
      "created_at": "2026-11-29T16:49:58.476459+00:00",
      "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": "Supplied by this rework: the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract, the Phase-G review, the outputs and the closure review; re-verified by verify-project.py --project S08 at a fresh snapshot.",
      "review_at": null,
      "severity": "high",
      "status": "closed",
      "title": "The record claimed built but carried no lifecycle set or Phase-G review",
      "updated_at": "2026-11-29T16:49:58.476459+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Assumptions

The Assumptions register for Project Registers — Governance, modelling, render and export holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S08-A1 is recorded as "The 2026-11-27 rework snapshot is the authoritative record for S08" with status `open` (version 1). The recorded description states: The rework reads the project row, the plan and the §7.2 completion record at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous S08 approval or publication exists outside it. The assumption is stated so a later reader can challenge it: if a contemporaneous record is found, the retrospective review must be re-read against it rather than silently overwritten. The row identifier is 01a22836-adfc-73ef-ae4c-1bf88ce7ab71, created at 2026-11-29T16:50:01.573746+00:00 and updated at 2026-11-29T16:50:01.573746+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The rework reads the project row, the plan and the \u00a77.2 completion record at the 2026-11-27 snapshot. It assumes that snapshot is the authoritative lifecycle state and that no contemporaneous S08 approval or publication exists outside it. The assumption is stated so a later reader can challenge it: if a contemporaneous record is found, the retrospective review must be re-read against it rather than silently overwritten.",
      "code": "S08-A1",
      "created_at": "2026-11-29T16:50:01.573746+00:00",
      "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "The 2026-11-27 rework snapshot is the authoritative record for S08",
      "updated_at": "2026-11-29T16:50:01.573746+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Dependencies

The Dependencies register for Project Registers — Governance, modelling, render and export holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S08-D1 is recorded as "S08 depends on S03, S04 and S07" with status `open` (version 1). The recorded description states: S08 builds on S03's governed_asset, revision, catalogue_entry, trace_link, programme and project spine with RLS and outbox; on S04's ActionSpec registry, invocation route and OpenAPI/MCP projection; and on S07's outline/outline_node plus the principles.*/decisions.* actions. The dependency is one-way: S08 consumes those surfaces and ships no duplicate of them. The row identifier is 01a22836-b9d5-79ba-b29c-fc9a0f4db33f, created at 2026-11-29T16:50:04.599328+00:00 and updated at 2026-11-29T16:50:04.599328+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "S08 builds on S03's governed_asset, revision, catalogue_entry, trace_link, programme and project spine with RLS and outbox; on S04's ActionSpec registry, invocation route and OpenAPI/MCP projection; and on S07's outline/outline_node plus the principles.*/decisions.* actions. The dependency is one-way: S08 consumes those surfaces and ships no duplicate of them.",
      "code": "S08-D1",
      "created_at": "2026-11-29T16:50:04.599328+00:00",
      "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "S08 depends on S03, S04 and S07",
      "updated_at": "2026-11-29T16:50:04.599328+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Benefits

The Benefits register for Project Registers — Governance, modelling, render and export holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

S08-B1 is recorded as "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures" with status `open` (version 1). The recorded description states: The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D3/G3 record the benefit: one model shape with language as the discriminator, one renderer producing SVG, PNG and PDF from the same parse, and byte-identical output keyed on content_hash, view, format and renderer version. The benefit is declared in the record and carried by the golden and model_profile tests; the manual Archi round-trip remains the one open interoperability item. The row identifier is 01a22836-c594-7d66-8158-9f8efa7242aa, created at 2026-11-29T16:50:07.607508+00:00 and updated at 2026-11-29T16:50:07.607508+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": null,
      "body": "The charter's mandate and the Driver/Goal/Objective Catalog's D1/G1 and D3/G3 record the benefit: one model shape with language as the discriminator, one renderer producing SVG, PNG and PDF from the same parse, and byte-identical output keyed on content_hash, view, format and renderer version. The benefit is declared in the record and carried by the golden and model_profile tests; the manual Archi round-trip remains the one open interoperability item.",
      "code": "S08-B1",
      "created_at": "2026-11-29T16:50:07.607508+00:00",
      "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "open",
      "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures",
      "updated_at": "2026-11-29T16:50:07.607508+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Changes

The Changes register for Project Registers — Governance, modelling, render and export holds 1 recorded item from `msp.json#/register_items`, each with its own code, identifier, status and timestamps. The entries are reproduced in full in the structured record below, and their substance is summarised here.

CH-S08-54f66c is recorded as "The retrospective rework of S08" with status `approved` (version 2). The recorded description states: The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline. The recorded approver identifier is 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The recorded impact metadata reads scope: the retrospective rework's record acts. The baseline reference is 01a22836-d36f-7194-a561-1cc7b0e74d21. The row identifier is 01a22838-31fd-72ce-8ae3-e8b2a254f66c, created at 2026-11-29T16:51:40.64221+00:00 and updated at 2026-11-29T16:51:48.671276+00:00.

All 1 item keep their identifiers, codes, statuses, links and timestamps in the structured record that follows, and none of those facts is altered here.

```json
{
  "category": "project-registers",
  "count": 1,
  "rows": [
    {
      "baseline_ref": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "body": "The retrospective MSP/TOGAF/SAFe rework changed this project's record: its artefacts were re-versioned with documents and links, its register was written, and its schedule and cost baselines were taken. This change records that rework against the frozen scope baseline.",
      "code": "CH-S08-54f66c",
      "created_at": "2026-11-29T16:51:40.64221+00:00",
      "id": "01a22838-31fd-72ce-8ae3-e8b2a254f66c",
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
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "The retrospective rework of S08",
      "updated_at": "2026-11-29T16:51:48.671276+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Links

The recorded rows of the Project Registers — Governance, modelling, render and export registers carry the following cross-references to cards, decisions and requirements, as stored on each item. These links are taken directly from the register rows and name only the references the record itself holds.

- S08-R1 (Risks): decisions: D4 XMI is profile-scoped with stated guarantees. requirements: R6 XMI round-trip; R4 golden render.
- S08-R2 (Risks): decisions: D2 Profiles are curated and versioned. requirements: R5 Profile rejection; R4 golden render.
