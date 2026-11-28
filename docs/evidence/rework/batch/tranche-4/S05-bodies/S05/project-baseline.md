# Project Baseline — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.531783+00:00",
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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.531783+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.751205+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:01.089276+00:00",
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
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.751205+00:00",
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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.531783+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.751205+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:01.089276+00:00",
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
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:01.089276+00:00",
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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.531783+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.751205+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:01.089276+00:00",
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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d5-2383-7715-91f4-b2479c9479ce",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:25:10.459086+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d5-245c-7f5d-b38f-4f19a396c240",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:25:00.921986+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d5-25ae-7cdc-b42e-039b8cf1b5b2",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:25:01.246661+00:00",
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
      "created_at": "2026-11-28T20:25:00.531783+00:00",
      "id": "01a223d5-2380-7cb7-a66f-b4a88b3a66d8",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.531783+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:00.751205+00:00",
      "id": "01a223d5-2459-7f02-b3e5-d1ea7bdb4b6f",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:00.751205+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:25:01.089276+00:00",
      "id": "01a223d5-25ac-754f-a711-e12c5f15aaf3",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223d5-22cf-796b-94d8-0ff5201742be",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223d5-21f6-7c1e-9bc4-bed45952ed2b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223d5-2128-76dc-89b5-5fd3cad59816",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223d5-2083-7eb3-9ce8-e6904688d747",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223d5-1fe8-7248-ad60-a19e362fff44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223d5-1ef9-77f2-9ac9-44e845212d1a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223d5-1e49-7230-b8fc-ded95758e29f",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223d5-1d66-77b9-83dc-7e7cd4e8cbc1",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223d5-1cb1-7136-a912-58a4b9d733c9",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223d5-1c13-7976-93af-c14f8c96cf90",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223d5-1b76-7323-ae9b-828e6cff1a33",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The six gate properties have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S05",
            "id": "01a1fbad-0be3-7557-9402-cfb405a3147c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S05)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d5-237c-75f8-89bd-74b85995af8c",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The board slice \u2014 projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE"
          }
        ]
      },
      "taken_at": "2026-11-28T20:25:01.089276+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
