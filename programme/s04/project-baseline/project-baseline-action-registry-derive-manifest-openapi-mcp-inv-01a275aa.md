---
document_id: "01a275aa-693b-74d8-b574-02678e43898d"
version: 1
title: "Project Baseline — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest"
project: "S04"
unit: "artefact:S04:project-baseline:ca0afb9b5f3d90e1"
category: "project-baseline"
published_at: "2026-12-14T17:50:48.997449+00:00"
---

# Project Baseline — Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest

## Scope

The scope baseline for Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest is `project_baseline` row `01a20256-44d0-731d-b345-fffc5f3ac9e8` (kind `scope`, version 1), taken by `conveyor-e2e` at 2026-11-22T08:18:56.640334+00:00 and approved by `conveyor-approver` (approval `01a20256-466e-7670-9a2b-5fad19bc3e08`). Its frozen snapshot for project `01a1d039-0d28-7eb6-a62a-f420e742595c` is frozen=True and records no register entries; it holds 11 WBS nodes: ActionSpec derive crate (deliverable, status open, position 0.0; WSJF business value 8, time criticality 8, risk reduction 13, job size 5); Registry and spec vocabularies (deliverable, status open, position 1.0; WSJF business value 13, time criticality 8, risk reduction 13, job size 8); The 16 internal actions (work_package, status open, position 2.0; WSJF business value 8, time criticality 5, risk reduction 5, job size 8); Invocation path with idempotency and audit (work_package, status open, position 3.0; WSJF business value 13, time criticality 8, risk reduction 13, job size 8); Store transaction helpers (work_package, status open, position 4.0; WSJF business value 5, time criticality 5, risk reduction 8, job size 5); Migration 0003 action registry (work_package, status open, position 5.0; WSJF business value 5, time criticality 5, risk reduction 8, job size 3); Manifest endpoint (work_package, status open, position 6.0; WSJF business value 8, time criticality 5, risk reduction 5, job size 3); MCP endpoint (work_package, status open, position 7.0; WSJF business value 8, time criticality 5, risk reduction 8, job size 5); OpenAPI fold and ingest (work_package, status open, position 8.0; WSJF business value 8, time criticality 5, risk reduction 5, job size 8); Boot assertion and wiring (work_package, status open, position 9.0; WSJF business value 5, time criticality 3, risk reduction 8, job size 3); The gate proofs a-f (work_package, status open, position 10.0; WSJF business value 8, time criticality 8, risk reduction 13, job size 5).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T08:18:56.640334+00:00",
      "id": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
      "kind": "scope",
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
        "register": [],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a20255-94ae-76d9-9cbf-a9fe7eef56cb",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 0.0,
            "risk_reduction": 13,
            "status": "open",
            "time_criticality": 8,
            "title": "ActionSpec derive crate"
          },
          {
            "business_value": 13,
            "id": "01a20255-a3e5-7454-9f11-2ca19de99a6a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 13,
            "status": "open",
            "time_criticality": 8,
            "title": "Registry and spec vocabularies"
          },
          {
            "business_value": 8,
            "id": "01a20255-b2e2-70b9-89e9-e0ad09906d65",
            "job_size": 8,
            "kind": "work_package",
            "parent_id": null,
            "position": 2.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "The 16 internal actions"
          },
          {
            "business_value": 13,
            "id": "01a20255-c415-7518-a1d6-60954194e06f",
            "job_size": 8,
            "kind": "work_package",
            "parent_id": null,
            "position": 3.0,
            "risk_reduction": 13,
            "status": "open",
            "time_criticality": 8,
            "title": "Invocation path with idempotency and audit"
          },
          {
            "business_value": 5,
            "id": "01a20255-d447-7dbe-be52-d911f68c4f72",
            "job_size": 5,
            "kind": "work_package",
            "parent_id": null,
            "position": 4.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Store transaction helpers"
          },
          {
            "business_value": 5,
            "id": "01a20255-e361-73f9-9671-f7378860f15f",
            "job_size": 3,
            "kind": "work_package",
            "parent_id": null,
            "position": 5.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Migration 0003 action registry"
          },
          {
            "business_value": 8,
            "id": "01a20255-f291-77c1-977c-6d0f211a48d1",
            "job_size": 3,
            "kind": "work_package",
            "parent_id": null,
            "position": 6.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "Manifest endpoint"
          },
          {
            "business_value": 8,
            "id": "01a20256-0308-79d7-94e9-1aaccf4311a3",
            "job_size": 5,
            "kind": "work_package",
            "parent_id": null,
            "position": 7.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "MCP endpoint"
          },
          {
            "business_value": 8,
            "id": "01a20256-122d-71bc-a0b0-517791be4f50",
            "job_size": 8,
            "kind": "work_package",
            "parent_id": null,
            "position": 8.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "OpenAPI fold and ingest"
          },
          {
            "business_value": 5,
            "id": "01a20256-20c9-7430-bdff-63db10f7704a",
            "job_size": 3,
            "kind": "work_package",
            "parent_id": null,
            "position": 9.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 3,
            "title": "Boot assertion and wiring"
          },
          {
            "business_value": 8,
            "id": "01a20256-2ff6-7697-95cc-6fa50021a1a0",
            "job_size": 5,
            "kind": "work_package",
            "parent_id": null,
            "position": 10.0,
            "risk_reduction": 13,
            "status": "open",
            "time_criticality": 8,
            "title": "The gate proofs a-f"
          }
        ]
      },
      "taken_at": "2026-11-22T08:18:56.640334+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

There is no schedule baseline for Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest: the record holds no `project_baseline` row of kind `schedule` for project `01a1d039-0d28-7eb6-a62a-f420e742595c`, and no schedule approval is recorded. The project's only baseline row is the scope baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8`, approved through approval `01a20256-466e-7670-9a2b-5fad19bc3e08` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no schedule snapshot exists for this project.


## Cost

There is no cost baseline for Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest: the record holds no `project_baseline` row of kind `cost` for project `01a1d039-0d28-7eb6-a62a-f420e742595c`, and no cost approval is recorded. The project's only baseline row is the scope baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8`, approved through approval `01a20256-466e-7670-9a2b-5fad19bc3e08` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no cost snapshot exists for this project.


## Approval

The baseline approval record for Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest holds 1 `pm` approval row, each on gate `baseline` with status `approved`: `01a20256-466e-7670-9a2b-5fad19bc3e08` — “Approve the scope baseline” for baseline `01a20256-44d0-731d-b345-fffc5f3ac9e8`, gate `baseline`, kind `pm`, status `approved`, approver kind `not recorded`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-22T08:18:56.640334+00:00, updated 2026-11-22T08:19:02.106253+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-22T08:18:56.640334+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a20256-466e-7670-9a2b-5fad19bc3e08",
      "kind": "pm",
      "meta": {
        "baseline_id": "01a20256-44d0-731d-b345-fffc5f3ac9e8",
        "description": "Approve the scope baseline"
      },
      "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-22T08:19:02.106253+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```
