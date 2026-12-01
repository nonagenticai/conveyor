# Project Baseline — Control plane — claims, runs, approvals, andon, comms and notifications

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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "id": "01a2282d-7925-7975-959d-de33a644da65",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:39:57.60964+00:00",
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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "id": "01a2282d-7925-7975-959d-de33a644da65",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:39:57.60964+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:01.398763+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:08.977875+00:00",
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
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:01.398763+00:00",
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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "id": "01a2282d-7925-7975-959d-de33a644da65",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:39:57.60964+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:01.398763+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:08.977875+00:00",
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
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:08.977875+00:00",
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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "id": "01a2282d-7925-7975-959d-de33a644da65",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:39:57.60964+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:01.398763+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:08.977875+00:00",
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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2282d-79fd-7197-81df-cc108f1523b6",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2282d-7925-7975-959d-de33a644da65",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:41:12.724364+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2282d-87f9-779c-b431-b1a5246031dd",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:40:04.919781+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2282d-a567-7428-9ee7-0743abe0661e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:40:12.389633+00:00",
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
      "created_at": "2026-11-29T16:39:57.60964+00:00",
      "id": "01a2282d-7925-7975-959d-de33a644da65",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:39:57.60964+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:01.398763+00:00",
      "id": "01a2282d-8723-71d4-aa8e-18af45b648b7",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:01.398763+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:40:08.977875+00:00",
      "id": "01a2282d-a494-7b8c-8c36-e8100d2138a7",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
        "register": [
          {
            "code": "S06-B3",
            "id": "01a2282d-6a98-7abf-9182-243249642d64",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The close decision is decidable from the acceptance instrument's property set"
          },
          {
            "code": "S06-B2",
            "id": "01a2282d-5e61-7684-aa9b-17f4d10b4901",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Eleven fr timers become one idempotent job runner and three timers are deleted"
          },
          {
            "code": "S06-B1",
            "id": "01a2282d-5221-7021-a0d2-c81ca5c1aa7d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One claim statement and a monotonic fence replace competing claim paths"
          },
          {
            "code": "S06-D2",
            "id": "01a2282d-45d7-7679-9f4e-444e844f0841",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here"
          },
          {
            "code": "S06-D1",
            "id": "01a2282d-39a8-7db5-9a4c-965784d7bf1e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06 is blocked by S03, S04 and S05"
          },
          {
            "code": "S06-A3",
            "id": "01a2282d-2dbe-7ca1-8691-3e1fed3524e6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Telegram is the first channel and the signed mcp transport belongs to S06a"
          },
          {
            "code": "S06-A2",
            "id": "01a2282d-21dd-7311-9d98-4202b3b83a14",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S03, S04, S05 and S02 primitives exist as the plan declares them"
          },
          {
            "code": "S06-A1",
            "id": "01a2282d-15e8-7b64-9cc1-29fbc86ce643",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06"
          },
          {
            "code": "S06-I2",
            "id": "01a2282d-0a00-785b-bf14-de057aef5516",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load"
          },
          {
            "code": "S06-I1",
            "id": "01a2282c-fddb-769f-b7b5-9ba20995a8df",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The record claims built but carries no Phase-G compliance review or acceptance run"
          },
          {
            "code": "S06-R2",
            "id": "01a2282c-f1e6-7caa-b0eb-734d5c7756e6",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved"
          },
          {
            "code": "S06-R1",
            "id": "01a2282c-e601-75ec-acfd-4e7a8c180fef",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties have no recorded run, so the built claim is unproven"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a2282d-77ad-7071-83f8-c5015a5f0c60",
            "job_size": 6,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The control plane \u2014 claims, runs, approvals, andon, comms and notifications"
          }
        ]
      },
      "taken_at": "2026-11-29T16:40:08.977875+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
