# Project Baseline — Decision forums (meetings)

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
