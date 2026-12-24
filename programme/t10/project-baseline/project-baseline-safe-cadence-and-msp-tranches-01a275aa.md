---
document_id: "01a275aa-abe3-70cb-9539-d0125e0cd285"
version: 1
title: "Project Baseline — SAFe cadence and MSP tranches"
project: "T10"
unit: "artefact:T10:project-baseline:a5fc2429d305c79b"
category: "project-baseline"
published_at: "2026-12-14T17:51:06.754882+00:00"
---

# Project Baseline — SAFe cadence and MSP tranches

## Scope

The scope baseline for SAFe cadence and MSP tranches is `project_baseline` row `01a20289-7be3-7e47-afe0-f6b1f82f1892` (kind `scope`, version 1), taken by `conveyor-e2e` at 2026-11-22T09:14:52.60631+00:00 and approved by `conveyor-approver` (approval `01a20289-7d0e-7f76-87e9-f4ffd042a582`). Its frozen snapshot for project `01a1d039-0d36-70c1-a5e8-f50956c5e3f9` is frozen=True and records 1 register entry: U3-EXC-T10 (issue Out-of-sequence closure accepted as a retrospective exception (T10), status accepted); it holds 1 WBS node: SAFe cadence and MSP tranches — WSJF materialisation, demo evidence, retro lessons, tranche review and benefit realisation (deliverable, status open, position 1.0; WSJF business value 8, time criticality 7, risk reduction 8, job size 8).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:14:52.60631+00:00",
      "id": "01a20289-7be3-7e47-afe0-f6b1f82f1892",
      "kind": "scope",
      "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
        "register": [
          {
            "code": "U3-EXC-T10",
            "id": "01a1fbad-6dd5-75d9-83dc-c490d72c7375",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T10)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a20289-78c8-70b5-98ce-784f39be9408",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "SAFe cadence and MSP tranches \u2014 WSJF materialisation, demo evidence, retro lessons, tranche review and benefit realisation"
          }
        ]
      },
      "taken_at": "2026-11-22T09:14:52.60631+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

There is no schedule baseline for SAFe cadence and MSP tranches: the record holds no `project_baseline` row of kind `schedule` for project `01a1d039-0d36-70c1-a5e8-f50956c5e3f9`, and no schedule approval is recorded. The project's only baseline row is the scope baseline `01a20289-7be3-7e47-afe0-f6b1f82f1892`, approved through approval `01a20289-7d0e-7f76-87e9-f4ffd042a582` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no schedule snapshot exists for this project.


## Cost

There is no cost baseline for SAFe cadence and MSP tranches: the record holds no `project_baseline` row of kind `cost` for project `01a1d039-0d36-70c1-a5e8-f50956c5e3f9`, and no cost approval is recorded. The project's only baseline row is the scope baseline `01a20289-7be3-7e47-afe0-f6b1f82f1892`, approved through approval `01a20289-7d0e-7f76-87e9-f4ffd042a582` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no cost snapshot exists for this project.


## Approval

The baseline approval record for SAFe cadence and MSP tranches holds 1 `pm` approval row, each on gate `baseline` with status `approved`: `01a20289-7d0e-7f76-87e9-f4ffd042a582` — “Approve the scope baseline” for baseline `01a20289-7be3-7e47-afe0-f6b1f82f1892`, gate `baseline`, kind `pm`, status `approved`, approver kind `not recorded`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-22T09:14:52.60631+00:00, updated 2026-11-22T09:44:21.811703+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-22T09:14:52.60631+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a20289-7d0e-7f76-87e9-f4ffd042a582",
      "kind": "pm",
      "meta": {
        "baseline_id": "01a20289-7be3-7e47-afe0-f6b1f82f1892",
        "description": "Approve the scope baseline"
      },
      "project_id": "01a1d039-0d36-70c1-a5e8-f50956c5e3f9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-22T09:44:21.811703+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```
