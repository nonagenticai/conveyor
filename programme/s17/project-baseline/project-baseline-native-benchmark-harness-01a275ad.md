---
document_id: "01a275ad-d269-7541-a1a1-4c50a11ed28f"
version: 1
title: "Project Baseline — Native benchmark harness"
project: "S17"
unit: "artefact:S17:project-baseline:8ac3786984849173"
category: "project-baseline"
published_at: "2026-12-14T17:55:29.593945+00:00"
---

# Project Baseline — Native benchmark harness

## Scope

This scope baseline records the frozen project scope for Native benchmark harness (project_id `01a1d039-0d30-794f-bd53-c72986b18e60`), taken at 2026-11-29T17:02:21.872881+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The snapshot is version 1 with `frozen` set to true. It binds one deliverable, "S17 native benchmark harness — the retrospective active record" (`01a22841-faaf-715e-ad41-95d7530f342d`), a deliverable at position 1.0 with status `open`, business value 6, job size 8, risk reduction 8 and time criticality 8. The scope register carries 6 entries (1 assumption, 1 benefit, 1 dependency, 1 issue, 2 risks), reproduced in the table below with their codes, statuses, severities, impacts and record identifiers; the complete scope baseline record follows in JSON.

| Code | Kind | Status | Severity | Impact | Title | Id |
|---|---|---|---|---|---|---|
| S17-B1 | benefit | open | — | — | One measurement loop in Rust replaces the Python harness and makes a run's number publishable | `01a22841-edd6-711c-862e-7ed0f350914a` |
| S17-D1 | dependency | open | — | — | S17 depends on S02, S03, S04 and S09 | `01a22841-e1e1-7704-ab93-aa43ded3bc7c` |
| S17-A1 | assumption | open | — | — | The 2026-11-27 rework snapshot is the authoritative record for S17 | `01a22841-d5e6-71b4-92a8-989b7aa146c4` |
| S17-I1 | issue | closed | high | — | The record claimed built and closed but carried no lifecycle set or Phase-G review | `01a22841-ca25-7e58-b3fd-754d6946605d` |
| S17-R2 | risk | open | medium | 2 | The live sandbox proof depends on the compute-1 grading node and a digest-pinned image | `01a22841-be49-7a5a-87a2-b93c7a398797` |
| S17-R1 | risk | open | medium | 3 | The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable | `01a22841-b298-7b0d-b751-68ea456b2d54` |

| Deliverable | Kind | Position | Status | Business value | Job size | Risk reduction | Time criticality | Id |
|---|---|---|---|---|---|---|---|---|
| S17 native benchmark harness — the retrospective active record | deliverable | 1.0 | open | 6 | 8 | 8 | 8 | `01a22841-faaf-715e-ad41-95d7530f342d` |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:02:21.872881+00:00",
      "id": "01a22841-fc18-7876-b1bc-67b5de75c319",
      "kind": "scope",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:21.872881+00:00",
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
      "created_at": "2026-11-29T17:02:21.872881+00:00",
      "id": "01a22841-fc18-7876-b1bc-67b5de75c319",
      "kind": "scope",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:21.872881+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:02:25.636266+00:00",
      "id": "01a22842-0a3d-784a-aeb2-4491dc683775",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:25.636266+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:02:33.504245+00:00",
      "id": "01a22842-28db-7b54-8e7a-92af027d15c2",
      "kind": "cost",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:33.504245+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

This schedule baseline is the schedule record of the frozen snapshot for Native benchmark harness (project_id `01a1d039-0d30-794f-bd53-c72986b18e60`). It was taken at 2026-11-29T17:02:25.636266+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), is version 1 and has `frozen` set to true. The snapshot schedules one deliverable, "S17 native benchmark harness — the retrospective active record" (`01a22841-faaf-715e-ad41-95d7530f342d`), at position 1.0 with status `open`, business value 6, job size 8, risk reduction 8 and time criticality 8. The register carried with the schedule has 6 entries: 1 closed (S17-I1); 5 open (S17-B1, S17-D1, S17-A1, S17-R2, S17-R1). The schedule baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:02:25.636266+00:00",
      "id": "01a22842-0a3d-784a-aeb2-4491dc683775",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:25.636266+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

This cost baseline is the cost record of the frozen snapshot for Native benchmark harness (project_id `01a1d039-0d30-794f-bd53-c72986b18e60`), taken at 2026-11-29T17:02:33.504245+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), version 1 with `frozen` set to true. The record carries no monetary amounts; its quantitative cost view is the single deliverable "S17 native benchmark harness — the retrospective active record" (`01a22841-faaf-715e-ad41-95d7530f342d`) at position 1.0 with status `open`, business value 6, job size 8, risk reduction 8 and time criticality 8. The register risk entries borne by the cost view are: S17-R2 (medium severity, impact 2): The live sandbox proof depends on the compute-1 grading node and a digest-pinned image; S17-R1 (medium severity, impact 3): The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable. The cost baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:02:33.504245+00:00",
      "id": "01a22842-28db-7b54-8e7a-92af027d15c2",
      "kind": "cost",
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
        "register": [
          {
            "code": "S17-B1",
            "id": "01a22841-edd6-711c-862e-7ed0f350914a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One measurement loop in Rust replaces the Python harness and makes a run's number publishable"
          },
          {
            "code": "S17-D1",
            "id": "01a22841-e1e1-7704-ab93-aa43ded3bc7c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 depends on S02, S03, S04 and S09"
          },
          {
            "code": "S17-A1",
            "id": "01a22841-d5e6-71b4-92a8-989b7aa146c4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S17"
          },
          {
            "code": "S17-I1",
            "id": "01a22841-ca25-7e58-b3fd-754d6946605d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built and closed but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S17-R2",
            "id": "01a22841-be49-7a5a-87a2-b93c7a398797",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live sandbox proof depends on the compute-1 grading node and a digest-pinned image"
          },
          {
            "code": "S17-R1",
            "id": "01a22841-b298-7b0d-b751-68ea456b2d54",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The conveyor arm is refused until S18, so the comparison the programme ultimately wants is not yet measurable"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22841-faaf-715e-ad41-95d7530f342d",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S17 native benchmark harness \u2014 the retrospective active record"
          }
        ]
      },
      "taken_at": "2026-11-29T17:02:33.504245+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The baseline gate for Native benchmark harness (project_id `01a1d039-0d30-794f-bd53-c72986b18e60`) records 3 approval cards from `work.json#/approvals`, one each for the scope, schedule and cost baselines. Approve the scope baseline (card `01a22841-fd0d-76af-91db-07b20760ec12`, gate `baseline`, baseline `01a22841-fc18-7876-b1bc-67b5de75c319`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T17:02:21.872881+00:00, last updated 2026-11-29T17:03:42.063654+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the schedule baseline (card `01a22842-0b1f-73b0-ba2b-a98b9f2d0e53`, gate `baseline`, baseline `01a22842-0a3d-784a-aeb2-4491dc683775`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T17:02:25.636266+00:00, last updated 2026-11-29T17:02:29.235462+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the cost baseline (card `01a22842-29b3-7c98-9af9-e1ff30248124`, gate `baseline`, baseline `01a22842-28db-7b54-8e7a-92af027d15c2`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T17:02:33.504245+00:00, last updated 2026-11-29T17:02:37.141161+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`. The three baseline records themselves each carry `approved_by` conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), confirming the approved state of the frozen snapshot. The approval records follow in JSON.

| Description | Gate | Baseline id | Card id | Status | Approver kind | Requested by | Created | Updated | Version |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | baseline | `01a22841-fc18-7876-b1bc-67b5de75c319` | `01a22841-fd0d-76af-91db-07b20760ec12` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T17:02:21.872881+00:00 | 2026-11-29T17:03:42.063654+00:00 | 2 |
| Approve the schedule baseline | baseline | `01a22842-0a3d-784a-aeb2-4491dc683775` | `01a22842-0b1f-73b0-ba2b-a98b9f2d0e53` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T17:02:25.636266+00:00 | 2026-11-29T17:02:29.235462+00:00 | 2 |
| Approve the cost baseline | baseline | `01a22842-28db-7b54-8e7a-92af027d15c2` | `01a22842-29b3-7c98-9af9-e1ff30248124` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T17:02:33.504245+00:00 | 2026-11-29T17:02:37.141161+00:00 | 2 |

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T17:02:21.872881+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22841-fd0d-76af-91db-07b20760ec12",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22841-fc18-7876-b1bc-67b5de75c319",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:03:42.063654+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:02:25.636266+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22842-0b1f-73b0-ba2b-a98b9f2d0e53",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22842-0a3d-784a-aeb2-4491dc683775",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:02:29.235462+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:02:33.504245+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22842-29b3-7c98-9af9-e1ff30248124",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22842-28db-7b54-8e7a-92af027d15c2",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-794f-bd53-c72986b18e60",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:02:37.141161+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

## Links

This record is grounded in two live sources recorded with the baseline: `msp.json#/project_baselines` for the frozen scope, schedule and cost snapshots and `work.json#/approvals` for the three baseline gate cards. The standard artefact key is `artefact:S17:project-baseline:8ac3786984849173` with unit `artefact:S17:project-baseline:8ac3786984849173`, and the project identifier linking the baseline rows and approval cards is `01a1d039-0d30-794f-bd53-c72986b18e60`. The three baseline record identifiers are scope `01a22841-fc18-7876-b1bc-67b5de75c319`, schedule `01a22842-0a3d-784a-aeb2-4491dc683775` and cost `01a22842-28db-7b54-8e7a-92af027d15c2`.
