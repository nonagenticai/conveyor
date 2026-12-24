---
document_id: "01a275ab-a8c2-7175-9355-9ea61510e819"
version: 1
title: "Project Baseline — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "artefact:S05:project-baseline:39d24cda9c02938d"
category: "project-baseline"
published_at: "2026-12-14T17:52:13.527030+00:00"
---

# Project Baseline — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Scope

This document is the approved project baseline for the Board slice (unit `artefact:S05:project-baseline:39d24cda9c02938d`) of project `01a1d039-0d29-796d-967b-1e819a4dd40a`, titled "Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE". The scope baseline is baseline `01a223e8-99e6-7865-bb53-d76573b3dc95`, version 1, taken by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) at 2026-11-28T20:46:16.020813+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), with `frozen: true`. The frozen snapshot binds one WBS deliverable, `01a223e8-99e0-73dc-8e5c-196b876e2c5e` "The board slice — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE", open at position 1.0, and a register of 12 entries: three benefits (S05-B1, S05-B2, S05-B3), two dependencies (S05-D1, S05-D2), two assumptions (S05-A1, S05-A2), two issues (S05-I1, S05-I2), two risks (S05-R1, S05-R2) and the accepted out-of-sequence closure exception U3-EXC-S05. S05-B3 is the only realized benefit; S05-D1 is satisfied; both assumptions are held.

The frozen register of the scope baseline records the following entries:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S05-B3 | benefit | realized | — | — | 01a223e8-9355-7ac7-a953-738f572afc46 | The re-close is decidable from the acceptance instrument's P0 checks |
| S05-B2 | benefit | open | — | — | 01a223e8-8d1b-7dee-9f5a-14aec268319e | One comment store and one membership model replace the Planka and fr duplication |
| S05-B1 | benefit | open | — | — | 01a223e8-8780-7f0e-9d95-2ba1b7dd818d | The 280 board↔project lookup flows become one foreign-key read through the project_type matrix |
| S05-D2 | dependency | open | — | — | 01a223e8-81dd-7cd3-8bb8-502c89bbc0e4 | S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch |
| S05-D1 | dependency | satisfied | — | — | 01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c | S05 is blocked by S03, S04 and S02 |
| S05-A2 | assumption | held | — | — | 01a223e8-75ab-740b-9311-518ec8c10f06 | The live Planka database is test data and never gate evidence |
| S05-A1 | assumption | held | — | — | 01a223e8-6f93-73df-8d6f-45c1730a41f1 | The 2026-11-24 rework snapshot is the authoritative record for S05 |
| S05-I2 | issue | open | medium | — | 01a223e8-6a22-70d2-b80e-575b0733c940 | The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified |
| S05-I1 | issue | open | high | — | 01a223e8-6418-7f9e-90e7-daf27133b4d8 | The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception |
| S05-R2 | risk | open | medium | 3 | 01a223e8-5e27-7d84-b26c-82615f7b9047 | The plan frontmatter says planned while the project meta says built |
| S05-R1 | risk | open | high | 4 | 01a223e8-5851-7198-a7ad-b7fe2a66761b | The six gate properties have no recorded run, so the built claim is unproven |
| U3-EXC-S05 | issue | accepted | P0 | — | 01a1fbad-0be3-7557-9402-cfb405a3147c | Out-of-sequence closure accepted as a retrospective exception (S05) |

The frozen WBS of the scope baseline records the following deliverable:

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-99e0-73dc-8e5c-196b876e2c5e | deliverable | open | 1.0 | — | 5 | 10 | 10 | 8 | The board slice — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE |

Source record — scope baseline (`msp.json#/project_baselines`):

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

Source record — all baselines for the project (`msp.json#/project_baselines`):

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

The schedule baseline is baseline `01a223e8-a00f-71f5-8287-a18d40ee268c`, version 1, taken by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) at 2026-11-28T20:46:17.602686+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot carries the same 12 register entries and the single open WBS deliverable `01a223e8-99e0-73dc-8e5c-196b876e2c5e` at position 1.0, with time_criticality 8 and job_size 5. The snapshot records no calendar dates, planned start or finish, or separate milestone rows: the schedule position is expressed only through WBS position 1.0 and the deliverable's time-criticality and job-size scores. The schedule baseline was taken at 2026-11-28T20:46:17.602686+00:00, after the scope baseline at 2026-11-28T20:46:16.020813+00:00 and before the cost baseline at 2026-11-28T20:46:20.69712+00:00. Its approval request `01a223e8-a013-760c-a38e-ade084f857ed` was created at 2026-11-28T20:46:17.602686+00:00 and reached approved at 2026-11-28T20:46:19.174192+00:00.

The schedule baseline record is:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-a00f-71f5-8287-a18d40ee268c | schedule | 1 | 2026-11-28T20:46:17.602686+00:00 | 2026-11-28T20:46:17.602686+00:00 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | conveyor-e2e | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

The frozen register and WBS carried by the schedule snapshot are:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S05-B3 | benefit | realized | — | — | 01a223e8-9355-7ac7-a953-738f572afc46 | The re-close is decidable from the acceptance instrument's P0 checks |
| S05-B2 | benefit | open | — | — | 01a223e8-8d1b-7dee-9f5a-14aec268319e | One comment store and one membership model replace the Planka and fr duplication |
| S05-B1 | benefit | open | — | — | 01a223e8-8780-7f0e-9d95-2ba1b7dd818d | The 280 board↔project lookup flows become one foreign-key read through the project_type matrix |
| S05-D2 | dependency | open | — | — | 01a223e8-81dd-7cd3-8bb8-502c89bbc0e4 | S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch |
| S05-D1 | dependency | satisfied | — | — | 01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c | S05 is blocked by S03, S04 and S02 |
| S05-A2 | assumption | held | — | — | 01a223e8-75ab-740b-9311-518ec8c10f06 | The live Planka database is test data and never gate evidence |
| S05-A1 | assumption | held | — | — | 01a223e8-6f93-73df-8d6f-45c1730a41f1 | The 2026-11-24 rework snapshot is the authoritative record for S05 |
| S05-I2 | issue | open | medium | — | 01a223e8-6a22-70d2-b80e-575b0733c940 | The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified |
| S05-I1 | issue | open | high | — | 01a223e8-6418-7f9e-90e7-daf27133b4d8 | The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception |
| S05-R2 | risk | open | medium | 3 | 01a223e8-5e27-7d84-b26c-82615f7b9047 | The plan frontmatter says planned while the project meta says built |
| S05-R1 | risk | open | high | 4 | 01a223e8-5851-7198-a7ad-b7fe2a66761b | The six gate properties have no recorded run, so the built claim is unproven |
| U3-EXC-S05 | issue | accepted | P0 | — | 01a1fbad-0be3-7557-9402-cfb405a3147c | Out-of-sequence closure accepted as a retrospective exception (S05) |

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-99e0-73dc-8e5c-196b876e2c5e | deliverable | open | 1.0 | — | 5 | 10 | 10 | 8 | The board slice — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE |

Source record — schedule baseline (`msp.json#/project_baselines`):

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

Source record — all baselines for the project (`msp.json#/project_baselines`):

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

The cost baseline is baseline `01a223e8-ac21-798a-a421-725b8a4d236c`, version 1, taken by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) at 2026-11-28T20:46:20.69712+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot holds the same 12 register entries and the WBS deliverable `01a223e8-99e0-73dc-8e5c-196b876e2c5e`. The snapshot records no monetary amounts, currency figures or budget lines; the quantified value and cost attributes it does carry are the deliverable's business_value 10, risk_reduction 10, job_size 5 and time_criticality 8, together with register risks S05-R1 (impact 4, severity high) and S05-R2 (impact 3, severity medium). The cost baseline was taken at 2026-11-28T20:46:20.69712+00:00 and its approval request `01a223e8-ac23-7a82-be72-6f2397943029` was approved at 2026-11-28T20:46:22.299045+00:00.

The cost baseline record is:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-ac21-798a-a421-725b8a4d236c | cost | 1 | 2026-11-28T20:46:20.69712+00:00 | 2026-11-28T20:46:20.69712+00:00 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | conveyor-e2e | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

The frozen register carried by the cost snapshot is:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S05-B3 | benefit | realized | — | — | 01a223e8-9355-7ac7-a953-738f572afc46 | The re-close is decidable from the acceptance instrument's P0 checks |
| S05-B2 | benefit | open | — | — | 01a223e8-8d1b-7dee-9f5a-14aec268319e | One comment store and one membership model replace the Planka and fr duplication |
| S05-B1 | benefit | open | — | — | 01a223e8-8780-7f0e-9d95-2ba1b7dd818d | The 280 board↔project lookup flows become one foreign-key read through the project_type matrix |
| S05-D2 | dependency | open | — | — | 01a223e8-81dd-7cd3-8bb8-502c89bbc0e4 | S12 and S06 consume the board surface; S05 never writes claims, assignee or stopwatch |
| S05-D1 | dependency | satisfied | — | — | 01a223e8-7ba8-74c1-bdd5-ecc1d626ee9c | S05 is blocked by S03, S04 and S02 |
| S05-A2 | assumption | held | — | — | 01a223e8-75ab-740b-9311-518ec8c10f06 | The live Planka database is test data and never gate evidence |
| S05-A1 | assumption | held | — | — | 01a223e8-6f93-73df-8d6f-45c1730a41f1 | The 2026-11-24 rework snapshot is the authoritative record for S05 |
| S05-I2 | issue | open | medium | — | 01a223e8-6a22-70d2-b80e-575b0733c940 | The Planka fork is absent, so the per-event envelope and List.type transitions stay unverified |
| S05-I1 | issue | open | high | — | 01a223e8-6418-7f9e-90e7-daf27133b4d8 | The close preceded tranche 4's authorisation by three days and rests only on an accepted P0 exception |
| S05-R2 | risk | open | medium | 3 | 01a223e8-5e27-7d84-b26c-82615f7b9047 | The plan frontmatter says planned while the project meta says built |
| S05-R1 | risk | open | high | 4 | 01a223e8-5851-7198-a7ad-b7fe2a66761b | The six gate properties have no recorded run, so the built claim is unproven |
| U3-EXC-S05 | issue | accepted | P0 | — | 01a1fbad-0be3-7557-9402-cfb405a3147c | Out-of-sequence closure accepted as a retrospective exception (S05) |

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-99e0-73dc-8e5c-196b876e2c5e | deliverable | open | 1.0 | — | 5 | 10 | 10 | 8 | The board slice — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks and SSE |

Source record — cost baseline (`msp.json#/project_baselines`):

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

Source record — all baselines for the project (`msp.json#/project_baselines`):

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

Three PM baseline-gate approvals authorise the three frozen baselines of project `01a1d039-0d29-796d-967b-1e819a4dd40a`: `01a223e8-99e9-7b7f-9c00-963fb5c4f4e0` for the scope baseline, `01a223e8-a013-760c-a38e-ade084f857ed` for the schedule baseline and `01a223e8-ac23-7a82-be72-6f2397943029` for the cost baseline. All three are kind `pm`, gate `baseline`, status `approved`, version 2 and required_decisions 1, with approver_kind `human` and gate_policy floor 1 from source `default`. Each was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`; `card_id`, `run_id` and `expires_at` are null on all three. The three baselines themselves are version 1, approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), and were taken by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) on 2026-11-28T20:46:16.020813+00:00, 2026-11-28T20:46:17.602686+00:00 and 2026-11-28T20:46:20.69712+00:00 respectively.

The three baseline-gate approvals are:

| Id | Kind | Gate | Status | Version | Required decisions | Approver kind | Description | Baseline id | Gate policy floor | Gate policy source | Requested by | Created at | Updated at | Card id | Run id | Expires at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-99e9-7b7f-9c00-963fb5c4f4e0 | pm | baseline | approved | 2 | 1 | human | Approve the scope baseline | 01a223e8-99e6-7865-bb53-d76573b3dc95 | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:46:16.020813+00:00 | 2026-11-28T20:46:51.496158+00:00 | — | — | — |
| 01a223e8-a013-760c-a38e-ade084f857ed | pm | baseline | approved | 2 | 1 | human | Approve the schedule baseline | 01a223e8-a00f-71f5-8287-a18d40ee268c | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:46:17.602686+00:00 | 2026-11-28T20:46:19.174192+00:00 | — | — | — |
| 01a223e8-ac23-7a82-be72-6f2397943029 | pm | baseline | approved | 2 | 1 | human | Approve the cost baseline | 01a223e8-ac21-798a-a421-725b8a4d236c | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:46:20.69712+00:00 | 2026-11-28T20:46:22.299045+00:00 | — | — | — |

The three approved baseline records are:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223e8-99e6-7865-bb53-d76573b3dc95 | scope | 1 | 2026-11-28T20:46:16.020813+00:00 | 2026-11-28T20:46:16.020813+00:00 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | conveyor-e2e | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| 01a223e8-a00f-71f5-8287-a18d40ee268c | schedule | 1 | 2026-11-28T20:46:17.602686+00:00 | 2026-11-28T20:46:17.602686+00:00 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | conveyor-e2e | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| 01a223e8-ac21-798a-a421-725b8a4d236c | cost | 1 | 2026-11-28T20:46:20.69712+00:00 | 2026-11-28T20:46:20.69712+00:00 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | conveyor-e2e | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

Source record — approvals (`work.json#/approvals`):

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

Source record — approved baselines (`msp.json#/project_baselines`):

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
