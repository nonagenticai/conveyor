# Project Baseline — Agent direct interface — the conveyor's own MCP surface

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
