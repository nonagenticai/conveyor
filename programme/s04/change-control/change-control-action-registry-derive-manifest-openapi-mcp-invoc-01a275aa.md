---
document_id: "01a275aa-3295-75e9-b485-e89089ee4a6c"
version: 1
title: "Change Control — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest"
project: "S04"
unit: "artefact:S04:change-control:0f68c8e6085c01f6"
category: "change-control"
published_at: "2026-12-14T17:50:34.399004+00:00"
---

# Change Control — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest

## Change requests

Change request `U5-CHG-S04` (record `01a20257-2b24-748f-81b2-0f3edd40e95b`), titled "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change", is held with status `accepted`, kind `change` and version `1`. It is pinned to baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8` in project `01a1d039-0d28-7eb6-a62a-f420e742595c`, created at `2026-11-22T08:19:55.959914+00:00` and updated at `2026-11-22T08:19:55.959914+00:00`. The recorded body reads: "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526." The metadata names the change request as "the retrospective rework of S04 under #526". Linked references: issue #526; delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

Change request `(no code)` (record `01a2054b-3f86-7959-b2ad-f1edc5b0bb55`), titled "Accept the S04 deliverables with their evidence", is held with status `approved`, kind `change` and version `1`. It is pinned to baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8` in project `01a1d039-0d28-7eb6-a62a-f420e742595c`, created at `2026-11-22T22:05:47.263546+00:00` and updated at `2026-11-22T22:05:47.397288+00:00`. The recorded body reads: "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline."

```json
{
  "category": "change-control",
  "count": 2,
  "rows": [
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526.",
      "code": "U5-CHG-S04",
      "created_at": "2026-11-22T08:19:55.959914+00:00",
      "id": "01a20257-2b24-748f-81b2-0f3edd40e95b",
      "impact": null,
      "kind": "change",
      "links": [
        {
          "kind": "issue",
          "number": 526
        },
        {
          "id": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "kind": "delegation"
        }
      ],
      "meta": {
        "change_request": "the retrospective rework of S04 under #526",
        "decision": {
          "decided_at": "2026-11-21",
          "decided_by": "the programme owner's standing delegation",
          "decision": "accepted",
          "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "record": "#526"
        },
        "impact": {
          "cost": "no separate cost baseline",
          "quality": "every owned finding executed or waived; manifest re-run at the closing head",
          "schedule": "no change to the delivery tranche",
          "scope": "the record and declared outputs are rebuilt and republished"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "accepted",
      "title": "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change",
      "updated_at": "2026-11-22T08:19:55.959914+00:00",
      "version": 1
    },
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline.",
      "code": "",
      "created_at": "2026-11-22T22:05:47.263546+00:00",
      "id": "01a2054b-3f86-7959-b2ad-f1edc5b0bb55",
      "impact": null,
      "kind": "change",
      "links": [],
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "S04 deliverables 1-2: status accepted, evidence refs; no scope change"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "Accept the S04 deliverables with their evidence",
      "updated_at": "2026-11-22T22:05:47.397288+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```

## Impact

The declared impact of record `01a20257-2b24-748f-81b2-0f3edd40e95b` (U5-CHG-S04, "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change") is cost: no separate cost baseline; quality: every owned finding executed or waived; manifest re-run at the closing head; schedule: no change to the delivery tranche; scope: the record and declared outputs are rebuilt and republished. The decision metadata records decision `accepted`, decided at `2026-11-21`, decided by the programme owner's standing delegation, citing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and record `#526`. The recorded change body states: "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526." Linked references: issue #526; delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

The declared impact of record `01a2054b-3f86-7959-b2ad-f1edc5b0bb55` ((no code), "Accept the S04 deliverables with their evidence") is scope: S04 deliverables 1-2: status accepted, evidence refs; no scope change. The change is approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`. The recorded change body states: "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline."

```json
{
  "category": "change-control",
  "count": 2,
  "rows": [
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526.",
      "code": "U5-CHG-S04",
      "created_at": "2026-11-22T08:19:55.959914+00:00",
      "id": "01a20257-2b24-748f-81b2-0f3edd40e95b",
      "impact": {
        "cost": "no separate cost baseline",
        "quality": "every owned finding executed or waived; manifest re-run at the closing head",
        "schedule": "no change to the delivery tranche",
        "scope": "the record and declared outputs are rebuilt and republished"
      },
      "kind": "change",
      "links": [
        {
          "kind": "issue",
          "number": 526
        },
        {
          "id": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "kind": "delegation"
        }
      ],
      "meta": {
        "change_request": "the retrospective rework of S04 under #526",
        "decision": {
          "decided_at": "2026-11-21",
          "decided_by": "the programme owner's standing delegation",
          "decision": "accepted",
          "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "record": "#526"
        },
        "impact": {
          "cost": "no separate cost baseline",
          "quality": "every owned finding executed or waived; manifest re-run at the closing head",
          "schedule": "no change to the delivery tranche",
          "scope": "the record and declared outputs are rebuilt and republished"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "accepted",
      "title": "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change",
      "updated_at": "2026-11-22T08:19:55.959914+00:00",
      "version": 1
    },
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline.",
      "code": "",
      "created_at": "2026-11-22T22:05:47.263546+00:00",
      "id": "01a2054b-3f86-7959-b2ad-f1edc5b0bb55",
      "impact": {
        "scope": "S04 deliverables 1-2: status accepted, evidence refs; no scope change"
      },
      "kind": "change",
      "links": [],
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "S04 deliverables 1-2: status accepted, evidence refs; no scope change"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "Accept the S04 deliverables with their evidence",
      "updated_at": "2026-11-22T22:05:47.397288+00:00",
      "version": 1
    }
  ],
  "source": "computed:change_impact"
}
```

## Decisions

The decision recorded for `U5-CHG-S04` (record `01a20257-2b24-748f-81b2-0f3edd40e95b`, "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change") is `accepted` against baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8` at version `1`, updated `2026-11-22T08:19:55.959914+00:00`. The decision metadata records decision `accepted`, decided at `2026-11-21`, decided by the programme owner's standing delegation, citing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and record `#526`. The change request is identified as "the retrospective rework of S04 under #526". The change body states: "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526."

The decision recorded for `(no code)` (record `01a2054b-3f86-7959-b2ad-f1edc5b0bb55`, "Accept the S04 deliverables with their evidence") is `approved` against baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8` at version `1`, updated `2026-11-22T22:05:47.397288+00:00`. The approver recorded in the metadata is `01a1e8a7-8b23-76a9-9114-aafb95f7a545`. The change body states: "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline."

```json
{
  "category": "change-control",
  "count": 2,
  "rows": [
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "Change request: rebuild S04's record under the owner's 2026-11-21 scope change (#526). The delivered action registry is recorded with its charter, SoAW, scope baseline, A-D artefacts, Phase-G review, closure and SAFe rows. Impact: scope - the record and declared outputs are rebuilt and republished; schedule - no change to the delivery tranche; cost - no separate cost baseline; quality - every owned finding is executed or waived and the acceptance manifest is re-run at the closing head. Decision: accepted by the programme owner's standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, recorded in #526.",
      "code": "U5-CHG-S04",
      "created_at": "2026-11-22T08:19:55.959914+00:00",
      "id": "01a20257-2b24-748f-81b2-0f3edd40e95b",
      "impact": null,
      "kind": "change",
      "links": [
        {
          "kind": "issue",
          "number": 526
        },
        {
          "id": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "kind": "delegation"
        }
      ],
      "meta": {
        "change_request": "the retrospective rework of S04 under #526",
        "decision": {
          "decided_at": "2026-11-21",
          "decided_by": "the programme owner's standing delegation",
          "decision": "accepted",
          "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
          "record": "#526"
        },
        "impact": {
          "cost": "no separate cost baseline",
          "quality": "every owned finding executed or waived; manifest re-run at the closing head",
          "schedule": "no change to the delivery tranche",
          "scope": "the record and declared outputs are rebuilt and republished"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "accepted",
      "title": "Retrospective MSP/TOGAF/SAFe rework of S04 under the #526 scope change",
      "updated_at": "2026-11-22T08:19:55.959914+00:00",
      "version": 1
    },
    {
      "baseline_ref": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "body": "The ActionSpec derive crate and the registry and spec vocabularies are complete (crates/actions-derive, the 549-action registry and the served-spec lock). This change authorises recording their acceptance and evidence on the WBS rows under the frozen scope baseline.",
      "code": "",
      "created_at": "2026-11-22T22:05:47.263546+00:00",
      "id": "01a2054b-3f86-7959-b2ad-f1edc5b0bb55",
      "impact": null,
      "kind": "change",
      "links": [],
      "meta": {
        "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "impact": {
          "scope": "S04 deliverables 1-2: status accepted, evidence refs; no scope change"
        }
      },
      "owner_job_id": null,
      "probability": null,
      "programme_id": null,
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "response": null,
      "review_at": null,
      "severity": null,
      "status": "approved",
      "title": "Accept the S04 deliverables with their evidence",
      "updated_at": "2026-11-22T22:05:47.397288+00:00",
      "version": 1
    }
  ],
  "source": "msp.json#/register_items"
}
```
