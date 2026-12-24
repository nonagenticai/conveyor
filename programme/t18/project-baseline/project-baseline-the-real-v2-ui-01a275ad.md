---
document_id: "01a275ad-1f43-74e6-ae8a-0414a3a295d3"
version: 1
title: "Project Baseline — The real V2 UI"
project: "T18"
unit: "artefact:T18:project-baseline:89450b6357c89807"
category: "project-baseline"
published_at: "2026-12-14T17:54:05.502196+00:00"
---

# Project Baseline — The real V2 UI

## Scope

This scope baseline records the frozen project scope for The real V2 UI (project_id `01a20c80-b734-748a-b299-879ea19be681`), taken at 2026-11-28T21:17:27.693098+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The snapshot is version 1 with `frozen` set to true. It binds one deliverable, "T18 The real V2 UI — the route-and-spec delivery of every V2 destination" (`01a22405-291a-72f4-9829-d62d4702c217`), a deliverable at position 1.0 with status `open`, business value 9, job size 5, risk reduction 10 and time criticality 7. The scope register carries 10 entries (2 assumptions, 2 benefits, 2 dependencys, 2 issues, 2 risks), reproduced in the table below with their codes, statuses, severities, impacts and record identifiers; the complete scope baseline record follows in JSON.

| Code | Kind | Status | Severity | Impact | Title | Id |
|---|---|---|---|---|---|---|
| T18-B2 | benefit | open | — | — | Every V2 destination is a route behind one shell with its own spec | `01a22405-227c-7f20-88af-7efc946a0123` |
| T18-B1 | benefit | open | — | — | The programme measures the live application instead of the design mock | `01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1` |
| T18-D2 | dependency | open | — | — | The T12 organisation loop gates acceptance through issue #566 | `01a22405-15d2-7382-b544-f502f6729c87` |
| T18-D1 | dependency | open | — | — | Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12 | `01a22405-0f74-7990-bdcc-46e5526a8a9d` |
| T18-A2 | assumption | held | — | — | The 2026-11-24 snapshot is the authoritative record for T18 | `01a22405-09b8-74d0-8ea2-796edf1b1ca2` |
| T18-A1 | assumption | held | — | — | The routes and specs measured in apps/web are T18's delivery | `01a22405-0277-756f-b988-4a49fadfcbb6` |
| T18-I2 | issue | open | — | — | The project row still records measured_status proposed and plan_status draft while construction has advanced | `01a22404-fc0c-70c0-b7de-40bfd889daad` |
| T18-I1 | issue | open | — | — | T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked | `01a22404-f623-7c47-b324-bfed72ef39dc` |
| T18-R2 | risk | open | high | 4 | Tools and the architecture destination remain honest gates with no destination spec | `01a22404-f043-7edc-8da2-cfbf76625489` |
| T18-R1 | risk | open | high | 3 | The stale V2 coverage record cannot be regenerated before the tranche-4 review | `01a22404-ea59-7191-b5dc-ef8b574593e5` |

| Deliverable | Kind | Position | Status | Business value | Job size | Risk reduction | Time criticality | Id |
|---|---|---|---|---|---|---|---|---|
| T18 The real V2 UI — the route-and-spec delivery of every V2 destination | deliverable | 1.0 | open | 9 | 5 | 10 | 7 | `01a22405-291a-72f4-9829-d62d4702c217` |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:17:27.693098+00:00",
      "id": "01a22405-2922-7b24-8caf-9a825acc6f07",
      "kind": "scope",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:27.693098+00:00",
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
      "created_at": "2026-11-28T21:17:27.693098+00:00",
      "id": "01a22405-2922-7b24-8caf-9a825acc6f07",
      "kind": "scope",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:27.693098+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:17:29.264918+00:00",
      "id": "01a22405-2f37-7ded-a18d-06631580189c",
      "kind": "schedule",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:29.264918+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:17:32.406846+00:00",
      "id": "01a22405-3b80-7828-8ab7-d54f8f9ffcaa",
      "kind": "cost",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:32.406846+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

This schedule baseline is the schedule record of the frozen snapshot for The real V2 UI (project_id `01a20c80-b734-748a-b299-879ea19be681`). It was taken at 2026-11-28T21:17:29.264918+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), is version 1 and has `frozen` set to true. The snapshot schedules one deliverable, "T18 The real V2 UI — the route-and-spec delivery of every V2 destination" (`01a22405-291a-72f4-9829-d62d4702c217`), at position 1.0 with status `open`, business value 9, job size 5, risk reduction 10 and time criticality 7. The register carried with the schedule has 10 entries: 2 held (T18-A2, T18-A1); 8 open (T18-B2, T18-B1, T18-D2, T18-D1, T18-I2, T18-I1, T18-R2, T18-R1). The schedule baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:17:29.264918+00:00",
      "id": "01a22405-2f37-7ded-a18d-06631580189c",
      "kind": "schedule",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:29.264918+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

This cost baseline is the cost record of the frozen snapshot for The real V2 UI (project_id `01a20c80-b734-748a-b299-879ea19be681`), taken at 2026-11-28T21:17:32.406846+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), version 1 with `frozen` set to true. The record carries no monetary amounts; its quantitative cost view is the single deliverable "T18 The real V2 UI — the route-and-spec delivery of every V2 destination" (`01a22405-291a-72f4-9829-d62d4702c217`) at position 1.0 with status `open`, business value 9, job size 5, risk reduction 10 and time criticality 7. The register risk entries borne by the cost view are: T18-R2 (high severity, impact 4): Tools and the architecture destination remain honest gates with no destination spec; T18-R1 (high severity, impact 3): The stale V2 coverage record cannot be regenerated before the tranche-4 review. The cost baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:17:32.406846+00:00",
      "id": "01a22405-3b80-7828-8ab7-d54f8f9ffcaa",
      "kind": "cost",
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "snapshot": {
        "frozen": true,
        "project_id": "01a20c80-b734-748a-b299-879ea19be681",
        "register": [
          {
            "code": "T18-B2",
            "id": "01a22405-227c-7f20-88af-7efc946a0123",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every V2 destination is a route behind one shell with its own spec"
          },
          {
            "code": "T18-B1",
            "id": "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The programme measures the live application instead of the design mock"
          },
          {
            "code": "T18-D2",
            "id": "01a22405-15d2-7382-b544-f502f6729c87",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The T12 organisation loop gates acceptance through issue #566"
          },
          {
            "code": "T18-D1",
            "id": "01a22405-0f74-7990-bdcc-46e5526a8a9d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Construction is blocked by T0, T1, T2, T3 and P0; acceptance by the owning slices and T12"
          },
          {
            "code": "T18-A2",
            "id": "01a22405-09b8-74d0-8ea2-796edf1b1ca2",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for T18"
          },
          {
            "code": "T18-A1",
            "id": "01a22405-0277-756f-b988-4a49fadfcbb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The routes and specs measured in apps/web are T18's delivery"
          },
          {
            "code": "T18-I2",
            "id": "01a22404-fc0c-70c0-b7de-40bfd889daad",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The project row still records measured_status proposed and plan_status draft while construction has advanced"
          },
          {
            "code": "T18-I1",
            "id": "01a22404-f623-7c47-b324-bfed72ef39dc",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "T18-4 (issue #565) and T18-5 (issue #566) are open and T18-3c (issue #630) is blocked"
          },
          {
            "code": "T18-R2",
            "id": "01a22404-f043-7edc-8da2-cfbf76625489",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Tools and the architecture destination remain honest gates with no destination spec"
          },
          {
            "code": "T18-R1",
            "id": "01a22404-ea59-7191-b5dc-ef8b574593e5",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The stale V2 coverage record cannot be regenerated before the tranche-4 review"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22405-291a-72f4-9829-d62d4702c217",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 7,
            "title": "T18 The real V2 UI \u2014 the route-and-spec delivery of every V2 destination"
          }
        ]
      },
      "taken_at": "2026-11-28T21:17:32.406846+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The baseline gate for The real V2 UI (project_id `01a20c80-b734-748a-b299-879ea19be681`) records 3 approval cards from `work.json#/approvals`, one each for the scope, schedule and cost baselines. Approve the scope baseline (card `01a22405-2926-77f9-9003-d119139f2133`, gate `baseline`, baseline `01a22405-2922-7b24-8caf-9a825acc6f07`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-28T21:17:27.693098+00:00, last updated 2026-11-28T21:18:10.143764+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the schedule baseline (card `01a22405-2f3a-7096-8264-87355410c31c`, gate `baseline`, baseline `01a22405-2f37-7ded-a18d-06631580189c`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-28T21:17:29.264918+00:00, last updated 2026-11-28T21:17:30.804983+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the cost baseline (card `01a22405-3b84-79c4-b2f3-d498f05468d7`, gate `baseline`, baseline `01a22405-3b80-7828-8ab7-d54f8f9ffcaa`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-28T21:17:32.406846+00:00, last updated 2026-11-28T21:17:34.079169+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`. The three baseline records themselves each carry `approved_by` conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), confirming the approved state of the frozen snapshot. The approval records follow in JSON.

| Description | Gate | Baseline id | Card id | Status | Approver kind | Requested by | Created | Updated | Version |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | baseline | `01a22405-2922-7b24-8caf-9a825acc6f07` | `01a22405-2926-77f9-9003-d119139f2133` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-28T21:17:27.693098+00:00 | 2026-11-28T21:18:10.143764+00:00 | 2 |
| Approve the schedule baseline | baseline | `01a22405-2f37-7ded-a18d-06631580189c` | `01a22405-2f3a-7096-8264-87355410c31c` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-28T21:17:29.264918+00:00 | 2026-11-28T21:17:30.804983+00:00 | 2 |
| Approve the cost baseline | baseline | `01a22405-3b80-7828-8ab7-d54f8f9ffcaa` | `01a22405-3b84-79c4-b2f3-d498f05468d7` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-28T21:17:32.406846+00:00 | 2026-11-28T21:17:34.079169+00:00 | 2 |

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-28T21:17:27.693098+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22405-2926-77f9-9003-d119139f2133",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22405-2922-7b24-8caf-9a825acc6f07",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:18:10.143764+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T21:17:29.264918+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22405-2f3a-7096-8264-87355410c31c",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22405-2f37-7ded-a18d-06631580189c",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:17:30.804983+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T21:17:32.406846+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22405-3b84-79c4-b2f3-d498f05468d7",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22405-3b80-7828-8ab7-d54f8f9ffcaa",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a20c80-b734-748a-b299-879ea19be681",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T21:17:34.079169+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

## Links

This record is grounded in two live sources recorded with the baseline: `msp.json#/project_baselines` for the frozen scope, schedule and cost snapshots and `work.json#/approvals` for the three baseline gate cards. The standard artefact key is `artefact:T18:project-baseline:89450b6357c89807` with unit `artefact:T18:project-baseline:89450b6357c89807`, and the project identifier linking the baseline rows and approval cards is `01a20c80-b734-748a-b299-879ea19be681`. The three baseline record identifiers are scope `01a22405-2922-7b24-8caf-9a825acc6f07`, schedule `01a22405-2f37-7ded-a18d-06631580189c` and cost `01a22405-3b80-7828-8ab7-d54f8f9ffcaa`.
