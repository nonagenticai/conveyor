---
document_id: "01a275b0-57b4-717f-a43c-e3926cdd514d"
version: 1
title: "Project Baseline — Development project"
project: "T6"
unit: "artefact:T6:project-baseline:9f2618cb79e7c637"
category: "project-baseline"
published_at: "2026-12-14T17:59:05.100875+00:00"
---

# Project Baseline — Development project

## Scope

The scope baseline for Development project is `project_baseline` row `01a22ba6-1875-7512-a137-dda6f97d9f25` (kind `scope`, version 1), taken by `conveyor-e2e` at 2026-11-30T08:50:34.426426+00:00 and approved by `conveyor-approver` (approval `01a22ba6-1944-7c30-9f8b-0527b8884681`). Its frozen snapshot for project `01a1d039-0d34-7973-8989-0b83246fc888` is frozen=True and records 6 register entries: T6-B1 (benefit B3 Self-development: the conveyor changes itself with rollback, status open), T6-D1 (dependency T6 depends on T5, T13 and P0, status open), T6-A1 (assumption The tenant auto-merge policy row is authoritative, status open), T6-I1 (issue The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier, status open), T6-R2 (risk The rollback behaviour is proved for one migration boundary only, status open), T6-R1 (risk A gate could exist in code and still be bypassed by a hand merge, status open); it holds 1 WBS node: The governed development chain is delivered and re-closed through its gate — one row records every step, the refusals are tests, and the rollback is exercised (deliverable, status open, position 1.0; WSJF business value 9, time criticality 6, risk reduction 8, job size 8).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "kind": "scope",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:34.426426+00:00",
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
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "kind": "scope",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:34.426426+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
      "kind": "schedule",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:38.090747+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
      "kind": "cost",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:45.76056+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Schedule

The schedule baseline for Development project is `project_baseline` row `01a22ba6-2619-78ca-86c2-1b8a0dfd331a` (kind `schedule`, version 1), taken by `conveyor-e2e` at 2026-11-30T08:50:38.090747+00:00 and approved by `conveyor-approver` (approval `01a22ba6-26f3-7cd4-bdf3-3f1936c6a5fa`). Its frozen snapshot for project `01a1d039-0d34-7973-8989-0b83246fc888` is frozen=True and records 6 register entries: T6-B1 (benefit B3 Self-development: the conveyor changes itself with rollback, status open), T6-D1 (dependency T6 depends on T5, T13 and P0, status open), T6-A1 (assumption The tenant auto-merge policy row is authoritative, status open), T6-I1 (issue The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier, status open), T6-R2 (risk The rollback behaviour is proved for one migration boundary only, status open), T6-R1 (risk A gate could exist in code and still be bypassed by a hand merge, status open); it holds 1 WBS node: The governed development chain is delivered and re-closed through its gate — one row records every step, the refusals are tests, and the rollback is exercised (deliverable, status open, position 1.0; WSJF business value 9, time criticality 6, risk reduction 8, job size 8).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
      "kind": "schedule",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:38.090747+00:00",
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
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "kind": "scope",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:34.426426+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
      "kind": "schedule",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:38.090747+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
      "kind": "cost",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:45.76056+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Cost

The cost baseline for Development project is `project_baseline` row `01a22ba6-4406-7832-8aa5-8195bc0f9b49` (kind `cost`, version 1), taken by `conveyor-e2e` at 2026-11-30T08:50:45.76056+00:00 and approved by `conveyor-approver` (approval `01a22ba6-44da-7594-be5c-f9ebeaab616c`). Its frozen snapshot for project `01a1d039-0d34-7973-8989-0b83246fc888` is frozen=True and records 6 register entries: T6-B1 (benefit B3 Self-development: the conveyor changes itself with rollback, status open), T6-D1 (dependency T6 depends on T5, T13 and P0, status open), T6-A1 (assumption The tenant auto-merge policy row is authoritative, status open), T6-I1 (issue The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier, status open), T6-R2 (risk The rollback behaviour is proved for one migration boundary only, status open), T6-R1 (risk A gate could exist in code and still be bypassed by a hand merge, status open); it holds 1 WBS node: The governed development chain is delivered and re-closed through its gate — one row records every step, the refusals are tests, and the rollback is exercised (deliverable, status open, position 1.0; WSJF business value 9, time criticality 6, risk reduction 8, job size 8).

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
      "kind": "cost",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:45.76056+00:00",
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
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "kind": "scope",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:34.426426+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
      "kind": "schedule",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:38.090747+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
      "kind": "cost",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:45.76056+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```


## Approval

The baseline approval record for Development project holds 3 `pm` approval rows, each on gate `baseline` with status `approved`: `01a22ba6-1944-7c30-9f8b-0527b8884681` — “Approve the scope baseline” for baseline `01a22ba6-1875-7512-a137-dda6f97d9f25`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T08:50:34.426426+00:00, updated 2026-11-30T08:52:09.191169+00:00; `01a22ba6-26f3-7cd4-bdf3-3f1936c6a5fa` — “Approve the schedule baseline” for baseline `01a22ba6-2619-78ca-86c2-1b8a0dfd331a`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T08:50:38.090747+00:00, updated 2026-11-30T08:50:41.566106+00:00; `01a22ba6-44da-7594-be5c-f9ebeaab616c` — “Approve the cost baseline” for baseline `01a22ba6-4406-7832-8aa5-8195bc0f9b49`, gate `baseline`, kind `pm`, status `approved`, approver kind `human`, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, required decisions 1, version 2, created 2026-11-30T08:50:45.76056+00:00, updated 2026-11-30T08:50:49.147162+00:00. Every approval row listed is approved, and each names the baseline it approves in its `baseline_id` metadata field.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22ba6-1944-7c30-9f8b-0527b8884681",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:52:09.191169+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22ba6-26f3-7cd4-bdf3-3f1936c6a5fa",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:50:41.566106+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22ba6-44da-7594-be5c-f9ebeaab616c",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:50:49.147162+00:00",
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
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "id": "01a22ba6-1875-7512-a137-dda6f97d9f25",
      "kind": "scope",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:34.426426+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:38.090747+00:00",
      "id": "01a22ba6-2619-78ca-86c2-1b8a0dfd331a",
      "kind": "schedule",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:38.090747+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:50:45.76056+00:00",
      "id": "01a22ba6-4406-7832-8aa5-8195bc0f9b49",
      "kind": "cost",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
        "register": [
          {
            "code": "T6-B1",
            "id": "01a22ba6-0aaa-73a8-80fc-018ca39451e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "B3 Self-development: the conveyor changes itself with rollback"
          },
          {
            "code": "T6-D1",
            "id": "01a22ba5-fec1-7a33-909c-eaeaa676f014",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "T6 depends on T5, T13 and P0"
          },
          {
            "code": "T6-A1",
            "id": "01a22ba5-f2b5-73d4-95c4-c69b18fdb3b1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The tenant auto-merge policy row is authoritative"
          },
          {
            "code": "T6-I1",
            "id": "01a22ba5-e694-7f34-90db-35bcdaf50d21",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The deploy applier gap: the live rollback ran through the deployment repository, not conveyor's applier"
          },
          {
            "code": "T6-R2",
            "id": "01a22ba5-daf8-7138-b479-f98a79187be4",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The rollback behaviour is proved for one migration boundary only"
          },
          {
            "code": "T6-R1",
            "id": "01a22ba5-cf31-7b6d-b549-404e6c6c6636",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A gate could exist in code and still be bypassed by a hand merge"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised"
          }
        ]
      },
      "taken_at": "2026-11-30T08:50:45.76056+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
