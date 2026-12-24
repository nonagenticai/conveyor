---
document_id: "01a275ae-8a97-7160-ba7f-752e9994b132"
version: 1
title: "Project Baseline — Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "artefact:S06b:project-baseline:cf3c90bea720fa9c"
category: "project-baseline"
published_at: "2026-12-14T17:57:20.863278+00:00"
---

# Project Baseline — Agent direct interface — the conveyor's own MCP surface

## Scope

This document is the approved project baseline for the agent direct interface project (unit `artefact:S06b:project-baseline:cf3c90bea720fa9c`) of project `01a1d039-0d2a-7ea9-b809-929452f221fd`, titled "Agent direct interface — the conveyor's own MCP surface". The scope baseline is baseline `01a22864-4eb5-7056-99d1-7b7779278a87`, version 1, taken by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) at 2026-11-29T17:39:52.085688+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), with `frozen: true`. The frozen snapshot binds one WBS deliverable, `01a22864-4ea7-7acc-af32-b4e520470682` "The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions", open at position 1.0, and a register of 13 entries: three benefits (S06b-B1, S06b-B2, S06b-B3), two dependencies (S06b-D1, S06b-D2), three assumptions (S06b-A1, S06b-A2, S06b-A3), two issues (S06b-I1, S06b-I2), two risks (S06b-R1, S06b-R2) and the accepted out-of-sequence closure exception U3-EXC-S06b. All three benefits are open; S06b-D1 is met; all three assumptions are held.

The frozen register of the scope baseline records the following entries:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S06b-B3 | benefit | open | — | — | 01a22864-478a-7a0b-a02f-0018e62e913b | Escalation no longer needs a running run |
| S06b-B2 | benefit | open | — | — | 01a22864-401c-7280-8304-00e22e476246 | Machine decisions become attributable |
| S06b-B1 | benefit | open | — | — | 01a22864-37be-727a-b023-3e26aeb152e7 | One agent interface replaces a second signed channel |
| S06b-D2 | dependency | open | — | — | 01a22864-2fee-76da-a7c1-c669a42ef169 | S06b blocks S10's copilot surface and S14's deployed task |
| S06b-D1 | dependency | met | — | — | 01a22864-28ff-7e6e-a11a-a2280c5a99ed | S06b depends on S04, S05 and S06 |
| S06b-A3 | assumption | held | — | — | 01a22864-2119-7089-981d-97e929e7a438 | The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS |
| S06b-A2 | assumption | held | — | — | 01a22864-18b2-717d-add6-8bdccfc8f2c3 | The licences service's introspection endpoint behaves as the S02 contract declares |
| S06b-A1 | assumption | held | — | — | 01a22864-11ad-73dd-9ffa-5fcc5e99792d | The 2026-11-27 rework snapshot is the authoritative record for S06b |
| S06b-I2 | issue | open | low | — | 01a22864-0a4d-7d13-9b17-90f8fded5487 | The agent app's own importer is not executed in this repository |
| S06b-I1 | issue | open | medium | — | 01a22864-0211-72e8-a73a-5e7e57ae938e | The record claimed built but carried no charter, baseline, contract or Phase-G review |
| S06b-R2 | risk | open | medium | 3 | 01a22863-fb1a-74b9-a138-2a08ba09e569 | Licence introspection is on the request path, so a licences outage refuses every machine call |
| S06b-R1 | risk | open | medium | 3 | 01a22863-f44b-700d-b994-15210acf3230 | The deployed agent-app task is S14's gate, so the consumer path is proven locally only |
| U3-EXC-S06b | issue | accepted | P0 | — | 01a1fbae-0aa8-7b68-b46e-fbc98b445bc2 | Out-of-sequence closure accepted as a retrospective exception (S06b) |

The frozen WBS of the scope baseline records the following deliverable:

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-4ea7-7acc-af32-b4e520470682 | deliverable | open | 1.0 | — | 8 | 10 | 8 | 13 | The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions |

Source record — scope baseline (`msp.json#/project_baselines`):

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "id": "01a22864-4eb5-7056-99d1-7b7779278a87",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:52.085688+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "id": "01a22864-4eb5-7056-99d1-7b7779278a87",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:52.085688+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "id": "01a22864-550d-7d28-8e99-973813c8b112",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:53.713102+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "id": "01a22864-631b-7678-a072-e7de0914bb60",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:57.309745+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline is baseline `01a22864-550d-7d28-8e99-973813c8b112`, version 1, taken by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) at 2026-11-29T17:39:53.713102+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot carries the same 13 register entries and the single open WBS deliverable `01a22864-4ea7-7acc-af32-b4e520470682` at position 1.0, with time_criticality 13 and job_size 8. The snapshot records no calendar dates, planned start or finish, or separate milestone rows: the schedule position is expressed only through WBS position 1.0 and the deliverable's time-criticality and job-size scores. The schedule baseline was taken at 2026-11-29T17:39:53.713102+00:00, after the scope baseline at 2026-11-29T17:39:52.085688+00:00 and before the cost baseline at 2026-11-29T17:39:57.309745+00:00. Its approval request `01a22864-5515-7a55-a33a-ca224b7ba994` was created at 2026-11-29T17:39:53.713102+00:00 and reached approved at 2026-11-29T17:39:55.569255+00:00.

The schedule baseline record is:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-550d-7d28-8e99-973813c8b112 | schedule | 1 | 2026-11-29T17:39:53.713102+00:00 | 2026-11-29T17:39:53.713102+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

The frozen register and WBS carried by the schedule snapshot are:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S06b-B3 | benefit | open | — | — | 01a22864-478a-7a0b-a02f-0018e62e913b | Escalation no longer needs a running run |
| S06b-B2 | benefit | open | — | — | 01a22864-401c-7280-8304-00e22e476246 | Machine decisions become attributable |
| S06b-B1 | benefit | open | — | — | 01a22864-37be-727a-b023-3e26aeb152e7 | One agent interface replaces a second signed channel |
| S06b-D2 | dependency | open | — | — | 01a22864-2fee-76da-a7c1-c669a42ef169 | S06b blocks S10's copilot surface and S14's deployed task |
| S06b-D1 | dependency | met | — | — | 01a22864-28ff-7e6e-a11a-a2280c5a99ed | S06b depends on S04, S05 and S06 |
| S06b-A3 | assumption | held | — | — | 01a22864-2119-7089-981d-97e929e7a438 | The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS |
| S06b-A2 | assumption | held | — | — | 01a22864-18b2-717d-add6-8bdccfc8f2c3 | The licences service's introspection endpoint behaves as the S02 contract declares |
| S06b-A1 | assumption | held | — | — | 01a22864-11ad-73dd-9ffa-5fcc5e99792d | The 2026-11-27 rework snapshot is the authoritative record for S06b |
| S06b-I2 | issue | open | low | — | 01a22864-0a4d-7d13-9b17-90f8fded5487 | The agent app's own importer is not executed in this repository |
| S06b-I1 | issue | open | medium | — | 01a22864-0211-72e8-a73a-5e7e57ae938e | The record claimed built but carried no charter, baseline, contract or Phase-G review |
| S06b-R2 | risk | open | medium | 3 | 01a22863-fb1a-74b9-a138-2a08ba09e569 | Licence introspection is on the request path, so a licences outage refuses every machine call |
| S06b-R1 | risk | open | medium | 3 | 01a22863-f44b-700d-b994-15210acf3230 | The deployed agent-app task is S14's gate, so the consumer path is proven locally only |
| U3-EXC-S06b | issue | accepted | P0 | — | 01a1fbae-0aa8-7b68-b46e-fbc98b445bc2 | Out-of-sequence closure accepted as a retrospective exception (S06b) |

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-4ea7-7acc-af32-b4e520470682 | deliverable | open | 1.0 | — | 8 | 10 | 8 | 13 | The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions |

Source record — schedule baseline (`msp.json#/project_baselines`):

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "id": "01a22864-550d-7d28-8e99-973813c8b112",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:53.713102+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "id": "01a22864-4eb5-7056-99d1-7b7779278a87",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:52.085688+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "id": "01a22864-550d-7d28-8e99-973813c8b112",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:53.713102+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "id": "01a22864-631b-7678-a072-e7de0914bb60",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:57.309745+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline is baseline `01a22864-631b-7678-a072-e7de0914bb60`, version 1, taken by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) at 2026-11-29T17:39:57.309745+00:00 and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot holds the same 13 register entries and the WBS deliverable `01a22864-4ea7-7acc-af32-b4e520470682`. The snapshot records no monetary amounts, currency figures or budget lines; the quantified value and cost attributes it does carry are the deliverable's business_value 10, risk_reduction 8, job_size 8 and time_criticality 13, together with register risks S06b-R1 (impact 3, severity medium) and S06b-R2 (impact 3, severity medium). The cost baseline was taken at 2026-11-29T17:39:57.309745+00:00 and its approval request `01a22864-6326-7155-8764-99fb1ead9e85` was approved at 2026-11-29T17:39:59.107301+00:00.

The cost baseline record is:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-631b-7678-a072-e7de0914bb60 | cost | 1 | 2026-11-29T17:39:57.309745+00:00 | 2026-11-29T17:39:57.309745+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

The frozen register carried by the cost snapshot is:

| Code | Kind | Status | Severity | Impact | Id | Title |
| --- | --- | --- | --- | --- | --- | --- |
| S06b-B3 | benefit | open | — | — | 01a22864-478a-7a0b-a02f-0018e62e913b | Escalation no longer needs a running run |
| S06b-B2 | benefit | open | — | — | 01a22864-401c-7280-8304-00e22e476246 | Machine decisions become attributable |
| S06b-B1 | benefit | open | — | — | 01a22864-37be-727a-b023-3e26aeb152e7 | One agent interface replaces a second signed channel |
| S06b-D2 | dependency | open | — | — | 01a22864-2fee-76da-a7c1-c669a42ef169 | S06b blocks S10's copilot surface and S14's deployed task |
| S06b-D1 | dependency | met | — | — | 01a22864-28ff-7e6e-a11a-a2280c5a99ed | S06b depends on S04, S05 and S06 |
| S06b-A3 | assumption | held | — | — | 01a22864-2119-7089-981d-97e929e7a438 | The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS |
| S06b-A2 | assumption | held | — | — | 01a22864-18b2-717d-add6-8bdccfc8f2c3 | The licences service's introspection endpoint behaves as the S02 contract declares |
| S06b-A1 | assumption | held | — | — | 01a22864-11ad-73dd-9ffa-5fcc5e99792d | The 2026-11-27 rework snapshot is the authoritative record for S06b |
| S06b-I2 | issue | open | low | — | 01a22864-0a4d-7d13-9b17-90f8fded5487 | The agent app's own importer is not executed in this repository |
| S06b-I1 | issue | open | medium | — | 01a22864-0211-72e8-a73a-5e7e57ae938e | The record claimed built but carried no charter, baseline, contract or Phase-G review |
| S06b-R2 | risk | open | medium | 3 | 01a22863-fb1a-74b9-a138-2a08ba09e569 | Licence introspection is on the request path, so a licences outage refuses every machine call |
| S06b-R1 | risk | open | medium | 3 | 01a22863-f44b-700d-b994-15210acf3230 | The deployed agent-app task is S14's gate, so the consumer path is proven locally only |
| U3-EXC-S06b | issue | accepted | P0 | — | 01a1fbae-0aa8-7b68-b46e-fbc98b445bc2 | Out-of-sequence closure accepted as a retrospective exception (S06b) |

| Id | Kind | Status | Position | Parent | Job size | Business value | Risk reduction | Time criticality | Title |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-4ea7-7acc-af32-b4e520470682 | deliverable | open | 1.0 | — | 8 | 10 | 8 | 13 | The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions |

Source record — cost baseline (`msp.json#/project_baselines`):

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "id": "01a22864-631b-7678-a072-e7de0914bb60",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:57.309745+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "id": "01a22864-4eb5-7056-99d1-7b7779278a87",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:52.085688+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "id": "01a22864-550d-7d28-8e99-973813c8b112",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:53.713102+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "id": "01a22864-631b-7678-a072-e7de0914bb60",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:57.309745+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

Three PM baseline-gate approvals authorise the three frozen baselines of project `01a1d039-0d2a-7ea9-b809-929452f221fd`: `01a22864-4ebc-7b79-894e-2587510ab61e` for the scope baseline, `01a22864-5515-7a55-a33a-ca224b7ba994` for the schedule baseline and `01a22864-6326-7155-8764-99fb1ead9e85` for the cost baseline. All three are kind `pm`, gate `baseline`, status `approved`, version 2 and required_decisions 1, with approver_kind `human` and gate_policy floor 1 from source `default`. Each was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`; `card_id`, `run_id` and `expires_at` are null on all three. The three baselines themselves are version 1, approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), and were taken by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) on 2026-11-29T17:39:52.085688+00:00, 2026-11-29T17:39:53.713102+00:00 and 2026-11-29T17:39:57.309745+00:00 respectively.

The three baseline-gate approvals are:

| Id | Kind | Gate | Status | Version | Required decisions | Approver kind | Description | Baseline id | Gate policy floor | Gate policy source | Requested by | Created at | Updated at | Card id | Run id | Expires at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-4ebc-7b79-894e-2587510ab61e | pm | baseline | approved | 2 | 1 | human | Approve the scope baseline | 01a22864-4eb5-7056-99d1-7b7779278a87 | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T17:39:52.085688+00:00 | 2026-11-29T17:40:50.964408+00:00 | — | — | — |
| 01a22864-5515-7a55-a33a-ca224b7ba994 | pm | baseline | approved | 2 | 1 | human | Approve the schedule baseline | 01a22864-550d-7d28-8e99-973813c8b112 | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T17:39:53.713102+00:00 | 2026-11-29T17:39:55.569255+00:00 | — | — | — |
| 01a22864-6326-7155-8764-99fb1ead9e85 | pm | baseline | approved | 2 | 1 | human | Approve the cost baseline | 01a22864-631b-7678-a072-e7de0914bb60 | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T17:39:57.309745+00:00 | 2026-11-29T17:39:59.107301+00:00 | — | — | — |

The three approved baseline records are:

| Id | Kind | Version | Created at | Taken at | Taken by | Taken by name | Approved by | Approved by name |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22864-4eb5-7056-99d1-7b7779278a87 | scope | 1 | 2026-11-29T17:39:52.085688+00:00 | 2026-11-29T17:39:52.085688+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| 01a22864-550d-7d28-8e99-973813c8b112 | schedule | 1 | 2026-11-29T17:39:53.713102+00:00 | 2026-11-29T17:39:53.713102+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| 01a22864-631b-7678-a072-e7de0914bb60 | cost | 1 | 2026-11-29T17:39:57.309745+00:00 | 2026-11-29T17:39:57.309745+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

Source record — approvals (`work.json#/approvals`):

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22864-4ebc-7b79-894e-2587510ab61e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22864-4eb5-7056-99d1-7b7779278a87",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:40:50.964408+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22864-5515-7a55-a33a-ca224b7ba994",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22864-550d-7d28-8e99-973813c8b112",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:39:55.569255+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22864-6326-7155-8764-99fb1ead9e85",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22864-631b-7678-a072-e7de0914bb60",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:39:59.107301+00:00",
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
      "created_at": "2026-11-29T17:39:52.085688+00:00",
      "id": "01a22864-4eb5-7056-99d1-7b7779278a87",
      "kind": "scope",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:52.085688+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:53.713102+00:00",
      "id": "01a22864-550d-7d28-8e99-973813c8b112",
      "kind": "schedule",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:53.713102+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:39:57.309745+00:00",
      "id": "01a22864-631b-7678-a072-e7de0914bb60",
      "kind": "cost",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
        "register": [
          {
            "code": "S06b-B3",
            "id": "01a22864-478a-7a0b-a02f-0018e62e913b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Escalation no longer needs a running run"
          },
          {
            "code": "S06b-B2",
            "id": "01a22864-401c-7280-8304-00e22e476246",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Machine decisions become attributable"
          },
          {
            "code": "S06b-B1",
            "id": "01a22864-37be-727a-b023-3e26aeb152e7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One agent interface replaces a second signed channel"
          },
          {
            "code": "S06b-D2",
            "id": "01a22864-2fee-76da-a7c1-c669a42ef169",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b blocks S10's copilot surface and S14's deployed task"
          },
          {
            "code": "S06b-D1",
            "id": "01a22864-28ff-7e6e-a11a-a2280c5a99ed",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06b depends on S04, S05 and S06"
          },
          {
            "code": "S06b-A3",
            "id": "01a22864-2119-7089-981d-97e929e7a438",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The agent principal's tool list is the compiled MCP_DEFAULT_ACTIONS"
          },
          {
            "code": "S06b-A2",
            "id": "01a22864-18b2-717d-add6-8bdccfc8f2c3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The licences service's introspection endpoint behaves as the S02 contract declares"
          },
          {
            "code": "S06b-A1",
            "id": "01a22864-11ad-73dd-9ffa-5fcc5e99792d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S06b"
          },
          {
            "code": "S06b-I2",
            "id": "01a22864-0a4d-7d13-9b17-90f8fded5487",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent app's own importer is not executed in this repository"
          },
          {
            "code": "S06b-I1",
            "id": "01a22864-0211-72e8-a73a-5e7e57ae938e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record claimed built but carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06b-R2",
            "id": "01a22863-fb1a-74b9-a138-2a08ba09e569",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Licence introspection is on the request path, so a licences outage refuses every machine call"
          },
          {
            "code": "S06b-R1",
            "id": "01a22863-f44b-700d-b994-15210acf3230",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The deployed agent-app task is S14's gate, so the consumer path is proven locally only"
          },
          {
            "code": "U3-EXC-S06b",
            "id": "01a1fbae-0aa8-7b68-b46e-fbc98b445bc2",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06b)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22864-4ea7-7acc-af32-b4e520470682",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 13,
            "title": "The conveyor's own /mcp as the agent interface \u2014 one wire, one principal, attributable decisions"
          }
        ]
      },
      "taken_at": "2026-11-29T17:39:57.309745+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
