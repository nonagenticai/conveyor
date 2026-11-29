# Project Baseline — The real V2 UI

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

The record the section derives from, or an explicit absence.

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

## Approval

The record the section derives from, or an explicit absence.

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
