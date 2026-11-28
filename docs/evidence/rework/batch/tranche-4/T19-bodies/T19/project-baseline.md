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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "id": "01a223db-8b65-7329-840a-25ba70410348",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.346905+00:00",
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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "id": "01a223db-8b65-7329-840a-25ba70410348",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.346905+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "id": "01a223db-8c03-79dd-8d44-351f81d7f485",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.506995+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.872716+00:00",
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
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "id": "01a223db-8c03-79dd-8d44-351f81d7f485",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.506995+00:00",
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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "id": "01a223db-8b65-7329-840a-25ba70410348",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.346905+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "id": "01a223db-8c03-79dd-8d44-351f81d7f485",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.506995+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.872716+00:00",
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
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.872716+00:00",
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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "id": "01a223db-8b65-7329-840a-25ba70410348",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.346905+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "id": "01a223db-8c03-79dd-8d44-351f81d7f485",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.506995+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.872716+00:00",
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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223db-8b67-7759-85fd-fd142c5815b1",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223db-8b65-7329-840a-25ba70410348",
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
      "updated_at": "2026-11-28T20:32:11.362673+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223db-8c06-70bc-baa4-c4f8cfbb4964",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223db-8c03-79dd-8d44-351f81d7f485",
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
      "updated_at": "2026-11-28T20:32:00.669694+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223db-8d73-7453-84db-6fae2d6a1867",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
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
      "updated_at": "2026-11-28T20:32:01.024178+00:00",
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
      "created_at": "2026-11-28T20:32:00.346905+00:00",
      "id": "01a223db-8b65-7329-840a-25ba70410348",
      "kind": "scope",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.346905+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.506995+00:00",
      "id": "01a223db-8c03-79dd-8d44-351f81d7f485",
      "kind": "schedule",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.506995+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:32:00.872716+00:00",
      "id": "01a223db-8d70-7aaf-a8bb-3961f5786350",
      "kind": "cost",
      "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "register": [
          {
            "code": "T19-B3",
            "id": "01a223db-8ac3-7806-b912-55042c14f678",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Minutes, commitments and metering are recorded on the typed rows, so the deliberation outlives the room"
          },
          {
            "code": "T19-B2",
            "id": "01a223db-8a29-726a-bacb-bf8d658a1dd0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "A meeting is a card under the existing DoD and WIP limits, so forums inherit the board's governance for free"
          },
          {
            "code": "T19-B1",
            "id": "01a223db-8993-778b-ba77-e43cba540fe1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every decision is one approval_decision row per qualifying seat with via='meeting', so no decision escapes the governed store"
          },
          {
            "code": "T19-D2",
            "id": "01a223db-88fa-7a13-8156-85a14a75b286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the acceptance instrument and the ledger discipline the re-close stands on"
          },
          {
            "code": "T19-D1",
            "id": "01a223db-8866-76e9-a535-30f342d11c97",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T1, T2 and T3 supply the approval, card, governed-asset and dependency primitives the meetings reference"
          },
          {
            "code": "T19-A2",
            "id": "01a223db-87d2-7926-b080-154c6dee811b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The consistent verdict stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T19-A1",
            "id": "01a223db-873a-7a45-a14f-0788b70fd915",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for T19"
          },
          {
            "code": "T19-I3",
            "id": "01a223db-86a6-7ce8-ae79-165e2b913dde",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The live owner-seat gate has no record at the rework head"
          },
          {
            "code": "T19-I2",
            "id": "01a223db-8613-7aea-8a5d-69e63b56c8ec",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The tranche-4 authorisation postdates the contract reviews, so the governance acts precede the tranche that authorised them"
          },
          {
            "code": "T19-I1",
            "id": "01a223db-855c-76db-b9da-af4136b864c6",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "No receipt exists for acceptance/programme/T19.toml, the eight meetings suites or meetings.spec.ts at the rework head"
          },
          {
            "code": "T19-R2",
            "id": "01a223db-84c7-7442-8eff-a5c928bb1256",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A meeting_position row could be read as a decision, creating the second decision store R-12 forbids"
          },
          {
            "code": "T19-R1",
            "id": "01a223db-842f-78d4-bf73-456a6b122492",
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
            "id": "01a223db-8b61-729f-9de8-0ce545fa00ff",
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
      "taken_at": "2026-11-28T20:32:00.872716+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
