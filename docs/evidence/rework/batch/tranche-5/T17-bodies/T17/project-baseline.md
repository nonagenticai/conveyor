# Project Baseline — Tenant asset authoring

## Scope

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "id": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "kind": "scope",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:13.179038+00:00",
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
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "id": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "kind": "scope",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:13.179038+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "id": "01a2284a-256f-76a8-9614-07f95ae6a720",
      "kind": "schedule",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:16.955709+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
      "kind": "cost",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:24.718445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "id": "01a2284a-256f-76a8-9614-07f95ae6a720",
      "kind": "schedule",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:16.955709+00:00",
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
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "id": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "kind": "scope",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:13.179038+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "id": "01a2284a-256f-76a8-9614-07f95ae6a720",
      "kind": "schedule",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:16.955709+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
      "kind": "cost",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:24.718445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
      "kind": "cost",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:24.718445+00:00",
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
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "id": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "kind": "scope",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:13.179038+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "id": "01a2284a-256f-76a8-9614-07f95ae6a720",
      "kind": "schedule",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:16.955709+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
      "kind": "cost",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:24.718445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2284a-1839-78fc-8904-ecafc30a8a07",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2284a-1761-72a8-b337-e2df06a3722f",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:12:35.805+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2284a-2648-7639-9cdb-0cd567ca5dfc",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2284a-256f-76a8-9614-07f95ae6a720",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:11:20.548343+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2284a-448a-72c2-8588-f4aaad4b538e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:11:28.238065+00:00",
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
      "created_at": "2026-11-29T17:11:13.179038+00:00",
      "id": "01a2284a-1761-72a8-b337-e2df06a3722f",
      "kind": "scope",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:13.179038+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:16.955709+00:00",
      "id": "01a2284a-256f-76a8-9614-07f95ae6a720",
      "kind": "schedule",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:16.955709+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:11:24.718445+00:00",
      "id": "01a2284a-43b6-7b7c-805c-9eef6bbd6033",
      "kind": "cost",
      "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d38-7db1-b685-d76bd4cebf47",
        "register": [
          {
            "code": "T17-B1",
            "id": "01a2284a-0922-73af-8fd1-6962e9fbb031",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One reviewed catalogue per tenant with no self-publication and no tool-grant widening"
          },
          {
            "code": "T17-D1",
            "id": "01a22849-fd29-7e3e-9ea8-36db9705937e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T17 depends on T16, T3 and P0"
          },
          {
            "code": "T17-A1",
            "id": "01a22849-f12b-721b-8b7f-b0ecfd832495",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for T17"
          },
          {
            "code": "T17-I1",
            "id": "01a22849-e4f8-7d48-a2aa-0f6291717b97",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set"
          },
          {
            "code": "T17-R2",
            "id": "01a22849-d8e5-7b85-baa1-ef8fa5f1668e",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The live procedure/policy ingestion is T16's capability, not T17's"
          },
          {
            "code": "T17-R1",
            "id": "01a22849-cca5-7e81-bfc5-9dc0f433f634",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The dependency order is refused at the draft attempt, not at publish"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a2284a-1614-71be-aa06-7397a4c3393d",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 5,
            "status": "open",
            "time_criticality": 5,
            "title": "T17 tenant asset authoring \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:11:24.718445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
