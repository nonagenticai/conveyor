---
document_id: "01a275ad-1f73-768c-83e5-e9550b3f549a"
version: 1
title: "Project Baseline — Decision forums (meetings)"
project: "T19"
unit: "artefact:T19:project-baseline:8281fa9654b1bf21"
category: "project-baseline"
published_at: "2026-12-14T17:54:05.659587+00:00"
---

# Project Baseline — Decision forums (meetings)

## Scope

Project Baseline — Decision forums (meetings) freezes the scope of project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1`. The scope baseline is record 01a22409-6dad-7538-a24b-d1fd6de54b87 (kind `scope`, version 1), taken at 2026-11-28T21:22:07.391408+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1. Its snapshot is sealed (`frozen`: true) and contains 12 register entries (3 benefits, 2 dependencies, 2 assumptions, 3 issues, 2 risks) plus 1 WBS deliverable. The deliverable is "The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes" at position 1.0 with status `open`. The same sealed snapshot is carried by the scope, schedule and cost baseline records (01a22409-6dad-7538-a24b-d1fd6de54b87, 01a22409-7320-7ed3-a911-502eea20c52f, 01a22409-7e93-711f-8252-510376c51159); the tables below list every register entry and the deliverable attributes.

### Register entries

| Code | Kind | Status | Severity | Impact | Title | ID |
| --- | --- | --- | --- | --- | --- | --- |
| T19-B3 | benefit | baselined |  |  | Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room | 01a22409-6786-703c-ae60-770276d432b1 |
| T19-B2 | benefit | baselined |  |  | A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free | 01a22409-617f-7a82-a588-3d3752d57f4a |
| T19-B1 | benefit | baselined |  |  | Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store | 01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5 |
| T19-D2 | dependency | satisfied |  |  | P0 supplies the acceptance instrument and the ledger discipline the re-close stands on | 01a22409-562c-7e3d-b555-d857b0f1ab7a |
| T19-D1 | dependency | satisfied |  |  | T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference | 01a22409-50e8-7f7e-9918-4c40826fc2bf |
| T19-A2 | assumption | open |  |  | The consistent verdict stands without a waiver because the record shows no refused gate | 01a22409-4b10-7357-8b00-1a9ecad2d7b4 |
| T19-A1 | assumption | open |  |  | The 2026-11-24 rework snapshot is the authoritative record for T19 | 01a22409-4519-75e1-b0e9-b74554a0a68b |
| T19-I3 | issue | open | medium |  | The live owner-seat gate has no record at the rework head | 01a22409-3f74-7e55-8cdd-8ad432f5fdc9 |
| T19-I2 | issue | open | medium |  | The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them | 01a22409-3993-7021-b60a-f03d4c90f993 |
| T19-I1 | issue | open | high |  | No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head | 01a22409-3415-7222-9caf-d2396b40cf98 |
| T19-R2 | risk | open | high | 4 | A meeting_position row could be read as a decision, creating the second decision store R-12 forbids | 01a22409-2d90-7837-a72c-19ce7a88a95d |
| T19-R1 | risk | open | high | 4 | The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven | 01a22409-2795-74a9-803b-8f432d0a0b42 |

### WBS deliverable

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22409-6da8-70d9-abd5-9d4681a008a4 | deliverable | The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes | open | 1.0 |  | 10 | 13 | 10 | 8 |

### Scope baseline record and section source records

Primary scope baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:07.391408+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:07.391408+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "id": "01a22409-7320-7ed3-a911-502eea20c52f",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:08.794054+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "id": "01a22409-7e93-711f-8252-510376c51159",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:11.72399+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule perspective of project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` is frozen in the schedule baseline. The schedule baseline is record 01a22409-7320-7ed3-a911-502eea20c52f (kind `schedule`, version 1), taken at 2026-11-28T21:22:08.794054+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1. The sealed snapshot carries the same 12 register entries and the one WBS deliverable as the scope baseline. The deliverable "The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes" is `open` with job size 13, time criticality 8, business value 10 and risk reduction 10, positioned at 1.0 with no parent deliverable (`parent_id`: None). The snapshot records no separate start or finish dates; its only dated fact is the baseline timestamp 2026-11-28T21:22:08.794054+00:00. Dependencies, issues and risks that bear on scheduling are listed below.

- T19-D2 (dependency, status `satisfied`, severity none, impact None): P0 supplies the acceptance instrument and the ledger discipline the re-close stands on
- T19-D1 (dependency, status `satisfied`, severity none, impact None): T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference
- T19-I3 (issue, status `open`, severity medium, impact None): The live owner-seat gate has no record at the rework head
- T19-I2 (issue, status `open`, severity medium, impact None): The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them
- T19-I1 (issue, status `open`, severity high, impact None): No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head
- T19-R2 (risk, status `open`, severity high, impact 4): A meeting_position row could be read as a decision, creating the second decision store R-12 forbids
- T19-R1 (risk, status `open`, severity high, impact 4): The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven

### WBS scheduling attributes

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22409-6da8-70d9-abd5-9d4681a008a4 | deliverable | The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes | open | 1.0 |  | 10 | 13 | 10 | 8 |

### Schedule baseline record and section source records

Primary schedule baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "id": "01a22409-7320-7ed3-a911-502eea20c52f",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:08.794054+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:07.391408+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "id": "01a22409-7320-7ed3-a911-502eea20c52f",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:08.794054+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "id": "01a22409-7e93-711f-8252-510376c51159",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:11.72399+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost perspective of project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` is frozen in the cost baseline. The cost baseline is record 01a22409-7e93-711f-8252-510376c51159 (kind `cost`, version 1), taken at 2026-11-28T21:22:11.72399+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1. The sealed snapshot holds the same 12 register entries and one WBS deliverable. The estimation attributes on record for "The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes" are business value 10, job size 13, risk reduction 10 and time criticality 8. The snapshot contains no monetary cost lines or currency amounts; the numeric impact values on the register appear only on risks.

- T19-R2 (severity high, impact 4, status `open`): A meeting_position row could be read as a decision, creating the second decision store R-12 forbids
- T19-R1 (severity high, impact 4, status `open`): The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven

### WBS estimation attributes

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22409-6da8-70d9-abd5-9d4681a008a4 | deliverable | The decision-forums slice — meetings as the decision forum over cards, approvals, positions and governed minutes | open | 1.0 |  | 10 | 13 | 10 | 8 |

### Cost baseline record and section source records

Primary cost baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "id": "01a22409-7e93-711f-8252-510376c51159",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:11.72399+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:07.391408+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "id": "01a22409-7320-7ed3-a911-502eea20c52f",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:08.794054+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "id": "01a22409-7e93-711f-8252-510376c51159",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:11.72399+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

Project `01a20c80-b9b8-7214-abc6-f2c4f75a1fc1` carries 3 approval records from `work.json#/approvals`, one for each baseline kind. All three are `pm` records on the `baseline` gate with status `approved`, version 2 and required_decisions 1; their gate-policy floor is 1 with source `default` and approver_kind `human`. Each approval has a null card_id, expires_at and run_id, and links back to its baseline through meta.baseline_id. The corresponding baseline rows record conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) as approved_by. The records are:

- `Approve the scope baseline` — approval 01a22409-6db0-71fc-9ee5-bdc0ea3cf34c on baseline 01a22409-6dad-7538-a24b-d1fd6de54b87 is `approved` at version 2, requested by 01a1e607-17d9-77d3-98d3-a43a87c4633d at 2026-11-28T21:22:07.391408+00:00 and updated at 2026-11-28T21:22:49.620522+00:00 with required_decisions 1 and approver_kind `human`.
- `Approve the schedule baseline` — approval 01a22409-7323-7a8e-8f1f-b353585957f0 on baseline 01a22409-7320-7ed3-a911-502eea20c52f is `approved` at version 2, requested by 01a1e607-17d9-77d3-98d3-a43a87c4633d at 2026-11-28T21:22:08.794054+00:00 and updated at 2026-11-28T21:22:10.193628+00:00 with required_decisions 1 and approver_kind `human`.
- `Approve the cost baseline` — approval 01a22409-7e95-7652-ab2c-363376fc01b5 on baseline 01a22409-7e93-711f-8252-510376c51159 is `approved` at version 2, requested by 01a1e607-17d9-77d3-98d3-a43a87c4633d at 2026-11-28T21:22:11.72399+00:00 and updated at 2026-11-28T21:22:13.327346+00:00 with required_decisions 1 and approver_kind `human`.

### Approval records

| Approval ID | Description | Baseline ID | Gate | Kind | Status | Version | Required decisions | Approver kind | Gate policy | Requested by | Created at | Updated at | Card ID | Expires at | Run ID |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22409-6db0-71fc-9ee5-bdc0ea3cf34c | Approve the scope baseline | 01a22409-6dad-7538-a24b-d1fd6de54b87 | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T21:22:07.391408+00:00 | 2026-11-28T21:22:49.620522+00:00 |  |  |  |
| 01a22409-7323-7a8e-8f1f-b353585957f0 | Approve the schedule baseline | 01a22409-7320-7ed3-a911-502eea20c52f | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T21:22:08.794054+00:00 | 2026-11-28T21:22:10.193628+00:00 |  |  |  |
| 01a22409-7e95-7652-ab2c-363376fc01b5 | Approve the cost baseline | 01a22409-7e93-711f-8252-510376c51159 | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T21:22:11.72399+00:00 | 2026-11-28T21:22:13.327346+00:00 |  |  |  |

### Approval and baseline section source records

Approval records (work.json#/approvals, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22409-6db0-71fc-9ee5-bdc0ea3cf34c",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:22:49.620522+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22409-7323-7a8e-8f1f-b353585957f0",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22409-7320-7ed3-a911-502eea20c52f",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:22:10.193628+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22409-7e95-7652-ab2c-363376fc01b5",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22409-7e93-711f-8252-510376c51159",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:22:13.327346+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:07.391408+00:00",
      "id": "01a22409-6dad-7538-a24b-d1fd6de54b87",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:07.391408+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:08.794054+00:00",
      "id": "01a22409-7320-7ed3-a911-502eea20c52f",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:08.794054+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:22:11.72399+00:00",
      "id": "01a22409-7e93-711f-8252-510376c51159",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a22409-6786-703c-ae60-770276d432b1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a22409-617f-7a82-a588-3d3752d57f4a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a22409-5c0e-7fad-b0ec-1a8bbb4c06e5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a22409-562c-7e3d-b555-d857b0f1ab7a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a22409-50e8-7f7e-9918-4c40826fc2bf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a22409-4b10-7357-8b00-1a9ecad2d7b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a22409-4519-75e1-b0e9-b74554a0a68b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a22409-3f74-7e55-8cdd-8ad432f5fdc9",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a22409-3993-7021-b60a-f03d4c90f993",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a22409-3415-7222-9caf-d2396b40cf98",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a22409-2d90-7837-a72c-19ce7a88a95d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a22409-2795-74a9-803b-8f432d0a0b42",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22409-6da8-70d9-abd5-9d4681a008a4",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The decision-forums slice \u2014 meetings as the decision forum over cards, approvals, positions and governed minutes"
          }
        ]
      },
      "taken_at": "2026-11-28T21:22:11.72399+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
