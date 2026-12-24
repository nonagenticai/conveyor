---
document_id: "01a275aa-6add-7513-a635-ddb94ff21b28"
version: 1
title: "Project Baseline — PM job"
project: "T3"
unit: "artefact:T3:project-baseline:99654df06037ebac"
category: "project-baseline"
published_at: "2026-12-14T17:50:48.897778+00:00"
---

# Project Baseline — PM job

## Scope

The scope baseline for PM job is `project_baseline` row `01a2052e-061f-7570-b780-d94101449bef` (kind `scope`, version 1), taken by `georgiedekker` at 2026-11-22T21:33:51.996499+00:00 and approved by `conveyor-approver` (approval `01a2052e-0621-78fd-b0ef-8af02b8bc715`). Its frozen snapshot for project `01a1d039-0d33-7915-8833-75f4dc31cc07` is frozen=True and records 1 register entry: U3-EXC-T3 (issue Out-of-sequence closure accepted as a retrospective exception (T3), status accepted); it holds 5 WBS nodes: The PM request-to-plan path: pm.plan writes the WBS and the scope baseline (deliverable, status open, position 1.0; WSJF business value 8, time criticality 8, risk reduction 5, job size 3); Dual control on every PM gate: charter, baseline and change are approved by a distinct approver (deliverable, status open, position 2.0; WSJF business value 9, time criticality 7, risk reduction 6, job size 3); A baseline change travels as a change request with its impact and its own gate (deliverable, status open, position 3.0; WSJF business value 9, time criticality 6, risk reduction 6, job size 2); Closure against the frozen baseline: close_request, a distinct decision and projects.close (deliverable, status open, position 4.0; WSJF business value 7, time criticality 5, risk reduction 4, job size 2); The T3 acceptance record: the manifest's checks execute against the live rows (deliverable, status open, position 5.0; WSJF business value 5, time criticality 4, risk reduction 4, job size 2).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T21:33:51.996499+00:00",
      "id": "01a2052e-061f-7570-b780-d94101449bef",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
        "register": [
          {
            "code": "U3-EXC-T3",
            "id": "01a1fbac-ed8b-722c-8f3b-b18903d65469",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T3)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2052e-0605-7fd3-8b63-bb60459e94a5",
            "job_size": 3,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 8,
            "title": "The PM request-to-plan path: pm.plan writes the WBS and the scope baseline"
          },
          {
            "business_value": 9,
            "id": "01a2052e-060d-74d0-8270-5529fbbeb7ac",
            "job_size": 3,
            "kind": "deliverable",
            "parent_id": null,
            "position": 2.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "Dual control on every PM gate: charter, baseline and change are approved by a distinct approver"
          },
          {
            "business_value": 9,
            "id": "01a2052e-060e-7a0a-9dad-ed21a8575972",
            "job_size": 2,
            "kind": "deliverable",
            "parent_id": null,
            "position": 3.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A baseline change travels as a change request with its impact and its own gate"
          },
          {
            "business_value": 7,
            "id": "01a2052e-0610-7f85-bf2e-b05abb925a81",
            "job_size": 2,
            "kind": "deliverable",
            "parent_id": null,
            "position": 4.0,
            "risk_reduction": 4,
            "status": "open",
            "time_criticality": 5,
            "title": "Closure against the frozen baseline: close_request, a distinct decision and projects.close"
          },
          {
            "business_value": 5,
            "id": "01a2052e-0613-70eb-9281-aa76f69290e1",
            "job_size": 2,
            "kind": "deliverable",
            "parent_id": null,
            "position": 5.0,
            "risk_reduction": 4,
            "status": "open",
            "time_criticality": 4,
            "title": "The T3 acceptance record: the manifest's checks execute against the live rows"
          }
        ]
      },
      "taken_at": "2026-11-22T21:33:51.996499+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

There is no schedule baseline for PM job: the record holds no `project_baseline` row of kind `schedule` for project `01a1d039-0d33-7915-8833-75f4dc31cc07`, and no schedule approval is recorded. The project's only baseline row is the scope baseline `01a2052e-061f-7570-b780-d94101449bef`, approved through approval `01a2052e-0621-78fd-b0ef-8af02b8bc715` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no schedule snapshot exists for this project.


## Cost

There is no cost baseline for PM job: the record holds no `project_baseline` row of kind `cost` for project `01a1d039-0d33-7915-8833-75f4dc31cc07`, and no cost approval is recorded. The project's only baseline row is the scope baseline `01a2052e-061f-7570-b780-d94101449bef`, approved through approval `01a2052e-0621-78fd-b0ef-8af02b8bc715` (gate `baseline`, status `approved`, “Approve the scope baseline”), so no cost snapshot exists for this project.


## Approval

The baseline approval record for PM job holds 1 `pm` approval row, each on gate `baseline` with status `approved`: `01a2052e-0621-78fd-b0ef-8af02b8bc715` — “Approve the scope baseline” for baseline `01a2052e-061f-7570-b780-d94101449bef`, gate `baseline`, kind `pm`, status `approved`, approver kind `not recorded`, requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, required decisions 1, version 2, created 2026-11-22T21:33:51.996499+00:00, updated 2026-11-22T21:33:56.470093+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-22T21:33:51.996499+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2052e-0621-78fd-b0ef-8af02b8bc715",
      "kind": "pm",
      "meta": {
        "baseline_id": "01a2052e-061f-7570-b780-d94101449bef",
        "description": "Approve the scope baseline"
      },
      "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-22T21:33:56.470093+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```
