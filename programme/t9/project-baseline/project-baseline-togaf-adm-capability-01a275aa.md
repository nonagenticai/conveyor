---
document_id: "01a275aa-6735-7216-bff7-c06773f767c2"
version: 1
title: "Project Baseline — TOGAF ADM capability"
project: "T9"
unit: "artefact:T9:project-baseline:d10bc1d2a950590d"
category: "project-baseline"
published_at: "2026-12-14T17:50:47.832342+00:00"
---

# Project Baseline — TOGAF ADM capability

## Scope

The scope baseline for TOGAF ADM capability is `project_baseline` row `01a20280-71de-7b06-9086-ae0158bfd36f` (kind `scope`, version 1), taken by `conveyor-e2e` at 2026-11-22T09:05:00.383623+00:00 and approved by `conveyor-approver` (approval `01a20280-7305-7fe4-b40c-998a13c392fc`). Its frozen snapshot for project `01a1d039-0d35-7bd1-945d-cea12c5dfd6d` is frozen=True and records 1 register entry: U3-EXC-T9 (issue Out-of-sequence closure accepted as a retrospective exception (T9), status accepted); it holds 1 WBS node: The TOGAF ADM capability — eleven tables, 26 actions, phase gates, contracts and compliance (BV 13 / TC 8 / RR 13 / size 13: the capability every delivery design gate and T10/T12 depend on; risk reduction is the highest input because the gates and waivers are the programme's control surface; size is large at eleven tables and 26 actions) (deliverable, status open, position 1.0; WSJF business value 13, time criticality 8, risk reduction 13, job size 13).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:05:00.383623+00:00",
      "id": "01a20280-71de-7b06-9086-ae0158bfd36f",
      "kind": "scope",
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
        "register": [
          {
            "code": "U3-EXC-T9",
            "id": "01a1fbad-cb5e-7418-841d-9b0f9552632e",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T9)"
          }
        ],
        "wbs": [
          {
            "business_value": 13,
            "id": "01a20280-6f4b-77f0-87af-4e4a98414be5",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 13,
            "status": "open",
            "time_criticality": 8,
            "title": "The TOGAF ADM capability \u2014 eleven tables, 26 actions, phase gates, contracts and compliance (BV 13 / TC 8 / RR 13 / size 13: the capability every delivery design gate and T10/T12 depend on; risk reduction is the highest input because the gates and waivers are the programme's control surface; size is large at eleven tables and 26 actions)"
          }
        ]
      },
      "taken_at": "2026-11-22T09:05:00.383623+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

There is no schedule baseline for TOGAF ADM capability: the record holds no `project_baseline` row of kind `schedule` for project `01a1d039-0d35-7bd1-945d-cea12c5dfd6d`, and no schedule approval is recorded. The project's only baseline row is the scope baseline `01a20280-71de-7b06-9086-ae0158bfd36f`, approved through approval `01a20280-7305-7fe4-b40c-998a13c392fc` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no schedule snapshot exists for this project.


## Cost

There is no cost baseline for TOGAF ADM capability: the record holds no `project_baseline` row of kind `cost` for project `01a1d039-0d35-7bd1-945d-cea12c5dfd6d`, and no cost approval is recorded. The project's only baseline row is the scope baseline `01a20280-71de-7b06-9086-ae0158bfd36f`, approved through approval `01a20280-7305-7fe4-b40c-998a13c392fc` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no cost snapshot exists for this project.


## Approval

The baseline approval record for TOGAF ADM capability holds 1 `pm` approval row, each on gate `baseline` with status `approved`: `01a20280-7305-7fe4-b40c-998a13c392fc` — “Approve the scope baseline” for baseline `01a20280-71de-7b06-9086-ae0158bfd36f`, gate `baseline`, kind `pm`, status `approved`, approver kind `not recorded`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-22T09:05:00.383623+00:00, updated 2026-11-22T09:43:21.961187+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-22T09:05:00.383623+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a20280-7305-7fe4-b40c-998a13c392fc",
      "kind": "pm",
      "meta": {
        "baseline_id": "01a20280-71de-7b06-9086-ae0158bfd36f",
        "description": "Approve the scope baseline"
      },
      "project_id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-22T09:43:21.961187+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```
