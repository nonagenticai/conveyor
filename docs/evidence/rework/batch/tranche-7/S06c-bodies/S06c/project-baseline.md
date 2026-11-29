# Project Baseline — MCP tasks — a long-running project asks for input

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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:25.312162+00:00",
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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:25.312162+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:27.284859+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:31.387863+00:00",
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
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:27.284859+00:00",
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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:25.312162+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:27.284859+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:31.387863+00:00",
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
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:31.387863+00:00",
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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:25.312162+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:27.284859+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:31.387863+00:00",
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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2290d-4592-7dc3-a4fa-b5bbe07f78a7",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:45:28.923436+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2290d-4d39-7144-b381-0971cc3e4169",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:44:29.357522+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2290d-5d40-7b85-9321-c237f66f0aa3",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:44:33.586339+00:00",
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
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "id": "01a2290d-458a-76bf-9838-2ff7af213a0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:25.312162+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:27.284859+00:00",
      "id": "01a2290d-4d30-76a8-ad4e-329ee389a31a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:27.284859+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:44:31.387863+00:00",
      "id": "01a2290d-5d38-7a2f-a47d-04b550e8cf5d",
      "kind": "cost",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
        "register": [
          {
            "code": "S06c-B4",
            "id": "01a2290d-3dde-784c-8f5d-8a1ce420e58f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Ownership failures are indistinguishable"
          },
          {
            "code": "S06c-B3",
            "id": "01a2290d-3690-7ca2-9eaf-ce18c4d260ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One task-capable action keeps the surface small"
          },
          {
            "code": "S06c-B2",
            "id": "01a2290d-2ec5-7e77-b9a0-4d4b8636962d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A blocked project is answerable through the protocol that started it"
          },
          {
            "code": "S06c-B1",
            "id": "01a2290d-27ea-7425-8d45-7e69a93c7259",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A long-running project becomes a durable task with no second store"
          },
          {
            "code": "S06c-D3",
            "id": "01a2290d-2013-7023-a9d0-39477561ed04",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 populates `statusMessage` and the agent's own task support is a separate plan"
          },
          {
            "code": "S06c-D2",
            "id": "01a2290d-18c2-73a3-96d5-3aadc1450ecf",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b supplies the licence principal the task surface authenticates"
          },
          {
            "code": "S06c-D1",
            "id": "01a2290d-118f-79db-945c-573839d4e52f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06c depends on S04, S05 and S06"
          },
          {
            "code": "S06c-A4",
            "id": "01a2290d-0949-79d0-88d3-57d990012adf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The approval is a sufficient input request"
          },
          {
            "code": "S06c-A3",
            "id": "01a2290d-0172-70c5-90c6-4223b88e871d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "One live execution per project is the right cardinality"
          },
          {
            "code": "S06c-A2",
            "id": "01a2290c-f8fc-7592-b20c-a8d4e6efcdcf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A conforming MCP client accepts polling as the only delivery mechanism"
          },
          {
            "code": "S06c-A1",
            "id": "01a2290c-f19d-7954-bd16-6d4576745494",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S06c"
          },
          {
            "code": "S06c-I3",
            "id": "01a2290c-eb1a-7b45-82e5-2448fff18f7b",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A progress percentage and push delivery are absent by scope, not by omission"
          },
          {
            "code": "S06c-I2",
            "id": "01a2290c-e37b-7bf2-a6e4-eec04facee35",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The gate's first form could never match, and its zero-match run exited green"
          },
          {
            "code": "S06c-I1",
            "id": "01a2290c-dcba-7126-b861-9b485645ceb8",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S06c-R3",
            "id": "01a2290c-d4b8-728a-85b6-56989a2769e9",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing"
          },
          {
            "code": "S06c-R2",
            "id": "01a2290c-cd1b-7e6f-aebd-9afa965f72bc",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The reaper must skip project executions, and its correctness depends on that predicate"
          },
          {
            "code": "S06c-R1",
            "id": "01a2290c-c5b9-7e3c-bf1b-093ac31a5554",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls"
          },
          {
            "code": "U3-EXC-S06c",
            "id": "01a1fbae-6b35-7b52-a47a-43c0bf7199a3",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S06c)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 6,
            "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure"
          }
        ]
      },
      "taken_at": "2026-11-29T20:44:31.387863+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
