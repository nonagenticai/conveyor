---
document_id: "01a275af-2624-7274-a472-f6ff9e665855"
version: 1
title: "Project Baseline — Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "artefact:S06d:project-baseline:76a5b6dc33cd0682"
category: "project-baseline"
published_at: "2026-12-14T17:58:23.368559+00:00"
---

# Project Baseline — Interaction connector standard — web, Telegram, MCP first

## Scope

This document records the project baseline for the unit identified by the natural key artefact:S06d:project-baseline:76a5b6dc33cd0682, covering Interaction connector standard — web, Telegram, MCP first. The scope baseline is row 01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d (kind scope, version 1, project 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f), taken at 2026-11-29T21:22:04.937519+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The snapshot is frozen: true, with project_id 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f, 15 register entries (3 benefits, 2 dependencies, 3 assumptions, 4 issues and 3 risks) and 1 WBS deliverable. The single WBS deliverable is "The interaction connector standard — one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix" (01a2292f-c019-735e-a8c0-709b2193be0a, kind deliverable, parent_id null, position 1.0, status open), scored business_value 7, risk_reduction 7, time_criticality 6 and job_size 8. The register is grouped by kind as follows. Benefits (3): S06d-B3 (open): The machine floor and human-only eval gates are enforced structurally; S06d-B2 (open): One approval resolves once across every channel, with the loss recorded; S06d-B1 (open): The next connector is one registry entry instead of a new subsystem. Dependencies (2): S06d-D2 (open): The standard is a prerequisite for every later interaction connector; S06d-D1 (met): S06d depends on S02, S04, S05, S06, S06b and S06c. Assumptions (3): S06d-A3 (held): The tenant-admin grant matrix cannot widen the computed machine floor; S06d-A2 (held): The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries; S06d-A1 (held): The 2026-11-28 rework snapshot is the authoritative record for S06d. Issues (4): S06d-I3 (open, severity low): The full workspace suite was not repeated end-to-end after the five-failure fix; S06d-I2 (open, severity medium): Nine mandatory records were never published for S06d; S06d-I1 (open, severity medium): The project row is closed with no closure review and an empty closure-outputs declaration; U3-EXC-S06d (accepted, severity P0): Out-of-sequence closure accepted as a retrospective exception (S06d). Risks (3): S06d-R3 (open, severity medium, impact 4): Migration 0038 lifts FORCE RLS on membership for the service-identity backfill; S06d-R2 (open, severity medium, impact 3): A webhook sender can replay a command when a business refusal is read as a server failure; S06d-R1 (open, severity low, impact 2): The close sweep's notification half can lose a closure notice.

### Register

| Code | Kind | Status | Severity | Impact | Title |
| --- | --- | --- | --- | --- | --- |
| S06d-B3 | benefit | open | null | null | The machine floor and human-only eval gates are enforced structurally |
| S06d-B2 | benefit | open | null | null | One approval resolves once across every channel, with the loss recorded |
| S06d-B1 | benefit | open | null | null | The next connector is one registry entry instead of a new subsystem |
| S06d-D2 | dependency | open | null | null | The standard is a prerequisite for every later interaction connector |
| S06d-D1 | dependency | met | null | null | S06d depends on S02, S04, S05, S06, S06b and S06c |
| S06d-A3 | assumption | held | null | null | The tenant-admin grant matrix cannot widen the computed machine floor |
| S06d-A2 | assumption | held | null | null | The gate result at 99ed39f plus the five-failure fix is the build state the tree still carries |
| S06d-A1 | assumption | held | null | null | The 2026-11-28 rework snapshot is the authoritative record for S06d |
| S06d-I3 | issue | open | low | null | The full workspace suite was not repeated end-to-end after the five-failure fix |
| S06d-I2 | issue | open | medium | null | Nine mandatory records were never published for S06d |
| S06d-I1 | issue | open | medium | null | The project row is closed with no closure review and an empty closure-outputs declaration |
| S06d-R3 | risk | open | medium | 4 | Migration 0038 lifts FORCE RLS on membership for the service-identity backfill |
| S06d-R2 | risk | open | medium | 3 | A webhook sender can replay a command when a business refusal is read as a server failure |
| S06d-R1 | risk | open | low | 2 | The close sweep's notification half can lose a closure notice |
| U3-EXC-S06d | issue | accepted | P0 | null | Out-of-sequence closure accepted as a retrospective exception (S06d) |

### Work breakdown structure

| Id | Kind | Title | Status | Position | Job size | Business value | Risk reduction | Time criticality | Parent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a2292f-c019-735e-a8c0-709b2193be0a | deliverable | The interaction connector standard — one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix | open | 1.0 | 8 | 7 | 7 | 6 | null |

### Scope baseline record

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

### All project baseline rows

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

The schedule baseline for this project is row 01a2292f-c821-7eba-a2ea-bc488c90df25 (kind schedule, version 1, project 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f), taken at 2026-11-29T21:22:06.95091+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The frozen snapshot (frozen: true) carries the same 15 register entries (3 benefits, 2 dependencies, 3 assumptions, 4 issues and 3 risks) and the same single WBS deliverable "The interaction connector standard — one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix" (01a2292f-c019-735e-a8c0-709b2193be0a) with status open, position 1.0, job_size 8, business_value 7, risk_reduction 7 and time_criticality 6. The schedule record therefore fixes that deliverable and the 15 register assessments as the scheduling baseline for the project.

### Schedule baseline record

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

### All project baseline rows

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

The cost baseline for this project is row 01a2292f-d80c-72f9-892d-52a062a23d1f (kind cost, version 1, project 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f), taken at 2026-11-29T21:22:11.062278+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. Its frozen snapshot (frozen: true) holds the same 15 register entries (3 benefits, 2 dependencies, 3 assumptions, 4 issues and 3 risks) and the same single WBS deliverable "The interaction connector standard — one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix" (01a2292f-c019-735e-a8c0-709b2193be0a) with business_value 7, risk_reduction 7, time_criticality 6, job_size 8, position 1.0 and status open. Those scoring fields and the 15 register entries (3 benefits, 2 dependencies, 3 assumptions, 4 issues and 3 risks) are the values frozen in this cost baseline snapshot.

### Cost baseline record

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

### All project baseline rows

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

This document records the project baseline for the unit identified by the natural key artefact:S06d:project-baseline:76a5b6dc33cd0682, covering Interaction connector standard — web, Telegram, MCP first. The approval section holds 3 gate approval records from work.json#/approvals: row 01a2292f-c02b-7436-bdeb-08afc1f36619 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the scope baseline" for baseline 01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T21:22:04.937519+00:00, updated 2026-11-29T21:23:12.407481+00:00; row 01a2292f-c832-7f24-a250-0bc2b350c938 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the schedule baseline" for baseline 01a2292f-c821-7eba-a2ea-bc488c90df25, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T21:22:06.95091+00:00, updated 2026-11-29T21:22:08.864343+00:00; row 01a2292f-d813-7070-84d7-61dca0eff881 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the cost baseline" for baseline 01a2292f-d80c-72f9-892d-52a062a23d1f, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T21:22:11.062278+00:00, updated 2026-11-29T21:22:12.743016+00:00. The accompanying baseline block repeats the 3 frozen baseline rows these approvals cover: scope baseline 01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d; schedule baseline 01a2292f-c821-7eba-a2ea-bc488c90df25; cost baseline 01a2292f-d80c-72f9-892d-52a062a23d1f. All three gates are in status approved with version 2, required_decisions 1 and approver_kind human.

### Approval records

| Id | Gate | Kind | Description | Baseline id | Status | Required decisions | Version | Approver kind | Policy floor | Policy source | Requested by | Card id | Expires at | Run id | Created at | Updated at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a2292f-c02b-7436-bdeb-08afc1f36619 | baseline | pm | Approve the scope baseline | 01a2292f-c023-7ff3-93b3-6a2e6b2d0f9d | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T21:22:04.937519+00:00 | 2026-11-29T21:23:12.407481+00:00 |
| 01a2292f-c832-7f24-a250-0bc2b350c938 | baseline | pm | Approve the schedule baseline | 01a2292f-c821-7eba-a2ea-bc488c90df25 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T21:22:06.95091+00:00 | 2026-11-29T21:22:08.864343+00:00 |
| 01a2292f-d813-7070-84d7-61dca0eff881 | baseline | pm | Approve the cost baseline | 01a2292f-d80c-72f9-892d-52a062a23d1f | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T21:22:11.062278+00:00 | 2026-11-29T21:22:12.743016+00:00 |

### Approval gate records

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

### All project baseline rows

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
