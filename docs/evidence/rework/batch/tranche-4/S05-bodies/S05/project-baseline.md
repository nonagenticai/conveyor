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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:16.020813+00:00",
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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:16.020813+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:17.602686+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "id": "01a223e8-ac21-798a-a421-725b8a4d236c",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:20.69712+00:00",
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
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:17.602686+00:00",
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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:16.020813+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:17.602686+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "id": "01a223e8-ac21-798a-a421-725b8a4d236c",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:20.69712+00:00",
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
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "id": "01a223e8-ac21-798a-a421-725b8a4d236c",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:20.69712+00:00",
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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:16.020813+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:17.602686+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "id": "01a223e8-ac21-798a-a421-725b8a4d236c",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:20.69712+00:00",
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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223e8-99e9-7b7f-9c00-963fb5c4f4e0",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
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
      "updated_at": "2026-11-28T20:46:51.496158+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223e8-a013-760c-a38e-ade084f857ed",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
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
      "updated_at": "2026-11-28T20:46:19.174192+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223e8-ac23-7a82-be72-6f2397943029",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223e8-ac21-798a-a421-725b8a4d236c",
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
      "updated_at": "2026-11-28T20:46:22.299045+00:00",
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
      "created_at": "2026-11-28T20:46:16.020813+00:00",
      "id": "01a223e8-99e6-7865-bb53-d76573b3dc95",
      "kind": "scope",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:16.020813+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:17.602686+00:00",
      "id": "01a223e8-a00f-71f5-8287-a18d40ee268c",
      "kind": "schedule",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:17.602686+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:46:20.69712+00:00",
      "id": "01a223e8-ac21-798a-a421-725b8a4d236c",
      "kind": "cost",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
        "register": [
          {
            "code": "S05-B3",
            "id": "01a223e8-9355-7ac7-a953-738f572afc46",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "realized",
            "title": "The re-close is decidable from the acceptance instrument's P0 checks"
          },
          {
            "code": "S05-B2",
            "id": "01a223e8-8d1b-7dee-9f5a-14aec268319e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One comment store and one membership model replace the Planka and fr duplication"
          },
          {
            "code": "S05-B1",
            "id": "01a223e8-8780-7f0e-9d95-2ba1b7dd818d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 board\u2194project lookup flows become one foreign-key read through the project_type matrix"
          },
          {
            "code": "S05-D2",
            "id": "01a223e8-81dd-7cd3-8bb8-502c89bbc0e4",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch"
          },
          {
            "code": "S05-D1",
            "id": "01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S05 is blocked by S03, S04 and S02"
          },
          {
            "code": "S05-A2",
            "id": "01a223e8-75ab-740b-9311-518ec8c10f06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The live Planka database is test data and never gate evidence"
          },
          {
            "code": "S05-A1",
            "id": "01a223e8-6f93-73df-8d6f-45c1730a41f1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S05"
          },
          {
            "code": "S05-I2",
            "id": "01a223e8-6a22-70d2-b80e-575b0733c940",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified"
          },
          {
            "code": "S05-I1",
            "id": "01a223e8-6418-7f9e-90e7-daf27133b4d8",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception"
          },
          {
            "code": "S05-R2",
            "id": "01a223e8-5e27-7d84-b26c-82615f7b9047",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter says planned while the project meta says built"
          },
          {
            "code": "S05-R1",
            "id": "01a223e8-5851-7198-a7ad-b7fe2a66761b",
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
            "id": "01a223e8-99e0-73dc-8e5c-196b876e2c5e",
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
      "taken_at": "2026-11-28T20:46:20.69712+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
