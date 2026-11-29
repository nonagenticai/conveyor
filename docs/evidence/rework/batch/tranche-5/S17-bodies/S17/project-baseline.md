# Project Baseline — Native benchmark harness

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

The record the section derives from, or an explicit absence.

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

## Approval

The record the section derives from, or an explicit absence.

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
