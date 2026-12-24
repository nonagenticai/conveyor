---
document_id: "01a275b0-5bf2-76c6-9966-75b0a63cb168"
version: 1
title: "Project Baseline — Organisational memory"
project: "T8"
unit: "artefact:T8:project-baseline:70d1dfb166268566"
category: "project-baseline"
published_at: "2026-12-14T17:59:05.675414+00:00"
---

# Project Baseline — Organisational memory

## Scope

The scope baseline for Organisational memory is `project_baseline` row `01a22bb1-f1ef-73f9-9329-610cb0e37da5` (kind `scope`, version 1), taken by `conveyor-e2e` at 2026-11-30T09:03:30.991926+00:00 and approved by `conveyor-approver` (approval `01a22bb1-f2c6-708b-b0d7-1e7d4d42e002`). Its frozen snapshot for project `01a1d039-0d35-76bb-a22e-be49e3e95d16` is frozen=True and records 5 register entries: T8-B1 (benefit The programme keeps what its runs taught it, with provenance, status open), T8-D1 (dependency T8 depends on T5 and P0, status open), T8-A1 (assumption The promotion's reviewer is a person, not a service identity, status open), T8-I1 (issue Incident-reference lessons are a typed 422 until T7's table exists, status open), T8-R1 (risk A lesson could be promoted without its references being truly independent, status open); it holds 1 WBS node: The organisational memory is delivered and re-closed through its gate — a lesson needs two independent references and a person's review before it can become doctrine (deliverable, status open, position 1.0; WSJF business value 8, time criticality 5, risk reduction 7, job size 5).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "kind": "scope",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:30.991926+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "kind": "scope",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:30.991926+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
      "kind": "schedule",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:34.757646+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
      "kind": "cost",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:42.437224+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

The schedule baseline for Organisational memory is `project_baseline` row `01a22bb2-0010-77f3-824a-f6e5186d4d51` (kind `schedule`, version 1), taken by `conveyor-e2e` at 2026-11-30T09:03:34.757646+00:00 and approved by `conveyor-approver` (approval `01a22bb2-00ef-756e-a726-8775b09877e0`). Its frozen snapshot for project `01a1d039-0d35-76bb-a22e-be49e3e95d16` is frozen=True and records 5 register entries: T8-B1 (benefit The programme keeps what its runs taught it, with provenance, status open), T8-D1 (dependency T8 depends on T5 and P0, status open), T8-A1 (assumption The promotion's reviewer is a person, not a service identity, status open), T8-I1 (issue Incident-reference lessons are a typed 422 until T7's table exists, status open), T8-R1 (risk A lesson could be promoted without its references being truly independent, status open); it holds 1 WBS node: The organisational memory is delivered and re-closed through its gate — a lesson needs two independent references and a person's review before it can become doctrine (deliverable, status open, position 1.0; WSJF business value 8, time criticality 5, risk reduction 7, job size 5).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
      "kind": "schedule",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:34.757646+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "kind": "scope",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:30.991926+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
      "kind": "schedule",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:34.757646+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
      "kind": "cost",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:42.437224+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Cost

The cost baseline for Organisational memory is `project_baseline` row `01a22bb2-1ded-795c-8a1c-44dfcd227391` (kind `cost`, version 1), taken by `conveyor-e2e` at 2026-11-30T09:03:42.437224+00:00 and approved by `conveyor-approver` (approval `01a22bb2-1ec9-7a74-8e82-ae80c3c9c7d3`). Its frozen snapshot for project `01a1d039-0d35-76bb-a22e-be49e3e95d16` is frozen=True and records 5 register entries: T8-B1 (benefit The programme keeps what its runs taught it, with provenance, status open), T8-D1 (dependency T8 depends on T5 and P0, status open), T8-A1 (assumption The promotion's reviewer is a person, not a service identity, status open), T8-I1 (issue Incident-reference lessons are a typed 422 until T7's table exists, status open), T8-R1 (risk A lesson could be promoted without its references being truly independent, status open); it holds 1 WBS node: The organisational memory is delivered and re-closed through its gate — a lesson needs two independent references and a person's review before it can become doctrine (deliverable, status open, position 1.0; WSJF business value 8, time criticality 5, risk reduction 7, job size 5).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
      "kind": "cost",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:42.437224+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "kind": "scope",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:30.991926+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
      "kind": "schedule",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:34.757646+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
      "kind": "cost",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:42.437224+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Approval

The baseline approval record for Organisational memory holds 3 `pm` approval rows, each on gate `baseline` with status `approved`: `01a22bb1-f2c6-708b-b0d7-1e7d4d42e002` — “Approve the scope baseline” for baseline `01a22bb1-f1ef-73f9-9329-610cb0e37da5`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T09:03:30.991926+00:00, updated 2026-11-30T09:05:06.681095+00:00; `01a22bb2-00ef-756e-a726-8775b09877e0` — “Approve the schedule baseline” for baseline `01a22bb2-0010-77f3-824a-f6e5186d4d51`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T09:03:34.757646+00:00, updated 2026-11-30T09:03:38.290809+00:00; `01a22bb2-1ec9-7a74-8e82-ae80c3c9c7d3` — “Approve the cost baseline” for baseline `01a22bb2-1ded-795c-8a1c-44dfcd227391`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T09:03:42.437224+00:00, updated 2026-11-30T09:03:45.929915+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22bb1-f2c6-708b-b0d7-1e7d4d42e002",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T09:05:06.681095+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22bb2-00ef-756e-a726-8775b09877e0",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T09:03:38.290809+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22bb2-1ec9-7a74-8e82-ae80c3c9c7d3",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T09:03:45.929915+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:30.991926+00:00",
      "id": "01a22bb1-f1ef-73f9-9329-610cb0e37da5",
      "kind": "scope",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:30.991926+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:34.757646+00:00",
      "id": "01a22bb2-0010-77f3-824a-f6e5186d4d51",
      "kind": "schedule",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:34.757646+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T09:03:42.437224+00:00",
      "id": "01a22bb2-1ded-795c-8a1c-44dfcd227391",
      "kind": "cost",
      "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d35-76bb-a22e-be49e3e95d16",
        "register": [
          {
            "code": "T8-B1",
            "id": "01a22bb1-e37b-7773-b283-b9ca125dfa72",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme keeps what its runs taught it, with provenance"
          },
          {
            "code": "T8-D1",
            "id": "01a22bb1-d72b-7dba-9511-b7b53342685c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T8 depends on T5 and P0"
          },
          {
            "code": "T8-A1",
            "id": "01a22bb1-cb2d-7faa-ac54-4418bdbea617",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The promotion's reviewer is a person, not a service identity"
          },
          {
            "code": "T8-I1",
            "id": "01a22bb1-bf16-73d2-a4d1-113090365869",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Incident-reference lessons are a typed 422 until T7's table exists"
          },
          {
            "code": "T8-R1",
            "id": "01a22bb1-b335-7baa-8596-cd8edf6feeec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A lesson could be promoted without its references being truly independent"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22bb1-f0a7-7844-b62f-33a44a447fa7",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 5,
            "title": "The organisational memory is delivered and re-closed through its gate \u2014 a lesson needs two independent references and a person's review before it can become doctrine"
          }
        ]
      },
      "taken_at": "2026-11-30T09:03:42.437224+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
