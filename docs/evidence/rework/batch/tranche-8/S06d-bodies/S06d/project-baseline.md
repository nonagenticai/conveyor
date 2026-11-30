# Project Baseline — Interaction connector standard — web, Telegram, MCP first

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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:04.937519+00:00",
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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:04.937519+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:06.95091+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:11.062278+00:00",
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
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:06.95091+00:00",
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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:04.937519+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:06.95091+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:11.062278+00:00",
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
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:11.062278+00:00",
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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:04.937519+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:06.95091+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:11.062278+00:00",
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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2292f-c02b-7436-bdeb-08afc1f36619",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:23:12.407481+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2292f-c832-7f24-a250-0bc2b350c938",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:22:08.864343+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2292f-d813-7070-84d7-61dca0eff881",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:22:12.743016+00:00",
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
      "created_at": "2026-11-29T21:22:04.937519+00:00",
      "id": "01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:04.937519+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:06.95091+00:00",
      "id": "01a2292f-c821-7eba-a2ea-bc488c90df25",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:06.95091+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:22:11.062278+00:00",
      "id": "01a2292f-d80c-72f9-892d-52a062a23d1f",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f",
        "register": [
          {
            "code": "S06d-B3",
            "id": "01a2292f-b918-7a3c-9c73-f1ee3a70fea7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The machine floor and human-only eval gates are enforced structurally"
          },
          {
            "code": "S06d-B2",
            "id": "01a2292f-b221-706e-b848-413d9b04f071",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One approval resolves once across every channel, with the loss recorded"
          },
          {
            "code": "S06d-B1",
            "id": "01a2292f-aac1-77c1-b79f-c215e5d90698",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The next connector is one registry entry instead of a new subsystem"
          },
          {
            "code": "S06d-D2",
            "id": "01a2292f-a264-7476-9681-57fd5cc1c08c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The standard is a prerequisite for every later interaction connector"
          },
          {
            "code": "S06d-D1",
            "id": "01a2292f-9ba8-7565-bedd-93e631119e7e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S06d depends on S02, S04, S05, S06, S06b and S06c"
          },
          {
            "code": "S06d-A3",
            "id": "01a2292f-93b5-72ba-af71-f80ce26d80b4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant-admin grant matrix cannot widen the computed machine floor"
          },
          {
            "code": "S06d-A2",
            "id": "01a2292f-8bef-7065-84f7-e9af8fc4ee06",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries"
          },
          {
            "code": "S06d-A1",
            "id": "01a2292f-844a-7910-afc4-55a61ce085a4",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06d"
          },
          {
            "code": "S06d-I3",
            "id": "01a2292f-7cb5-7453-bf05-65441e0b2646",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The full workspace suite was not repeated end-to-end after the five-failure fix"
          },
          {
            "code": "S06d-I2",
            "id": "01a2292f-7473-7b49-965a-3c5b90f66cdc",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Nine mandatory records were never published for S06d"
          },
          {
            "code": "S06d-I1",
            "id": "01a2292f-6cdd-7dc1-94ad-00e5d0e1ee32",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The project row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S06d-R3",
            "id": "01a2292f-64ec-75b0-93c2-5379d5e46701",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Migration 0038 lifts FORCE RLS on membership for the service-identity backfill"
          },
          {
            "code": "S06d-R2",
            "id": "01a2292f-5ceb-7b03-9e9a-713f8df5ea93",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A webhook sender can replay a command when a business refusal is read as a server failure"
          },
          {
            "code": "S06d-R1",
            "id": "01a2292f-553c-7fbc-a1fb-d907aa78c5b3",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The close sweep's notification half can lose a closure notice"
          },
          {
            "code": "U3-EXC-S06d",
            "id": "01a1fbae-a8fd-7e16-bc53-596d036f3a54",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06d)"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a2292f-c019-735e-a8c0-709b2193be0a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The interaction connector standard \u2014 one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix"
          }
        ]
      },
      "taken_at": "2026-11-29T21:22:11.062278+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
