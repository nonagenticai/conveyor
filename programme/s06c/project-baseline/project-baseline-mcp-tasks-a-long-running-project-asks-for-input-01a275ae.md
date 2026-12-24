---
document_id: "01a275ae-f3bc-7601-a6ed-0087f9029021"
version: 1
title: "Project Baseline — MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "artefact:S06c:project-baseline:a82a3982e3e92a6a"
category: "project-baseline"
published_at: "2026-12-14T17:57:54.282589+00:00"
---

# Project Baseline — MCP tasks — a long-running project asks for input

## Scope

This document records the frozen scope baseline of the project S06c, MCP tasks — a long-running project asks for input (project `01a1d039-0d2b-7542-9574-e961ffd1b597`). The scope baseline is row `01a2290d-458a-76bf-9838-2ff7af213a0f` (kind `scope`, version 1), taken at `2026-11-29T20:44:25.312162+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d2b-7542-9574-e961ffd1b597` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T20:44:25.312162+00:00` and its snapshot is frozen. The snapshot carries one WBS deliverable and a register of 18 entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues, 3 risks). The deliverable `01a2290d-4578-7a89-8922-10c0a0cacdbd` is "A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure" (kind `deliverable`, status `open`, position 1.0), scored job_size 8, business_value 8, risk_reduction 6 and time_criticality 6. The scope snapshot carries the register rows listed below; all identifiers, codes, statuses, severities and impacts are reproduced as the snapshot holds them.

**Work breakdown structure (scope baseline snapshot)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a2290d-4578-7a89-8922-10c0a0cacdbd | A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure | deliverable | open | null | 1.0 | 8 | 8 | 6 | 6 |

**Scope register (18 entries: 4 benefits, 3 dependencies, 4 assumptions, 4 issues, 3 risks)**

| code | kind | status | severity | impact | id | title |
|---|---|---|---|---|---|---|
| S06c-B4 | benefit | open | — | — | 01a2290d-3dde-784c-8f5d-8a1ce420e58f | Ownership failures are indistinguishable |
| S06c-B3 | benefit | open | — | — | 01a2290d-3690-7ca2-9eaf-ce18c4d260ec | One task-capable action keeps the surface small |
| S06c-B2 | benefit | open | — | — | 01a2290d-2ec5-7e77-b9a0-4d4b8636962d | A blocked project is answerable through the protocol that started it |
| S06c-B1 | benefit | open | — | — | 01a2290d-27ea-7425-8d45-7e69a93c7259 | A long-running project becomes a durable task with no second store |
| S06c-D3 | dependency | open | — | — | 01a2290d-2013-7023-a9d0-39477561ed04 | S13 populates `statusMessage` and the agent's own task support is a separate plan |
| S06c-D2 | dependency | open | — | — | 01a2290d-18c2-73a3-96d5-3aadc1450ecf | S06b supplies the licence principal the task surface authenticates |
| S06c-D1 | dependency | open | — | — | 01a2290d-118f-79db-945c-573839d4e52f | S06c depends on S04, S05 and S06 |
| S06c-A4 | assumption | open | — | — | 01a2290d-0949-79d0-88d3-57d990012adf | The approval is a sufficient input request |
| S06c-A3 | assumption | open | — | — | 01a2290d-0172-70c5-90c6-4223b88e871d | One live execution per project is the right cardinality |
| S06c-A2 | assumption | open | — | — | 01a2290c-f8fc-7592-b20c-a8d4e6efcdcf | A conforming MCP client accepts polling as the only delivery mechanism |
| S06c-A1 | assumption | open | — | — | 01a2290c-f19d-7954-bd16-6d4576745494 | The 2026-11-28 rework snapshot is the authoritative record for S06c |
| S06c-I3 | issue | open | P2 | — | 01a2290c-eb1a-7b45-82e5-2448fff18f7b | A progress percentage and push delivery are absent by scope, not by omission |
| S06c-I2 | issue | open | P2 | — | 01a2290c-e37b-7bf2-a6e4-eec04facee35 | The gate's first form could never match, and its zero-match run exited green |
| S06c-I1 | issue | open | P1 | — | 01a2290c-dcba-7126-b861-9b485645ceb8 | The record claimed built while carrying no charter, baseline, contract or Phase-G review |
| S06c-R3 | risk | open | medium | 3 | 01a2290c-d4b8-728a-85b6-56989a2769e9 | The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing |
| S06c-R2 | risk | open | medium | 4 | 01a2290c-cd1b-7e6f-aebd-9afa965f72bc | The reaper must skip project executions, and its correctness depends on that predicate |
| S06c-R1 | risk | open | medium | 3 | 01a2290c-c5b9-7e3c-bf1b-093ac31a5554 | The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls |
| U3-EXC-S06c | issue | accepted | P0 | — | 01a1fbae-6b35-7b52-a47a-43c0bf7199a3 | Out-of-sequence closure accepted as a retrospective exception (S06c) |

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

The schedule baseline for S06c, MCP tasks — a long-running project asks for input is the frozen record described here. The schedule baseline is row `01a2290d-4d30-76a8-ad4e-329ee389a31a` (kind `schedule`, version 1), taken at `2026-11-29T20:44:27.284859+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d2b-7542-9574-e961ffd1b597` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T20:44:27.284859+00:00` and its snapshot is frozen. The frozen snapshot is identical across the three baselines: it holds the same 18 register entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues, 3 risks) and the single deliverable `01a2290d-4578-7a89-8922-10c0a0cacdbd` at status `open` and position 1.0. The record states no calendar start, finish or milestone dates and no dated predecessor links; the timing that is recorded is the sequence in which the three baselines were taken on 2026-11-29 — scope at `2026-11-29T20:44:25.312162+00:00`, schedule at `2026-11-29T20:44:27.284859+00:00` and cost at `2026-11-29T20:44:31.387863+00:00` — together with the approval updates recorded on each baseline gate. The schedule baseline row's own timestamp is `2026-11-29T20:44:27.284859+00:00`, and its snapshot reproduces the deliverable `01a2290d-4578-7a89-8922-10c0a0cacdbd` — "A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure" — with the same scoring fields (job_size 8, business_value 8, risk_reduction 6, time_criticality 6) and the register entries carrying the project's declared dependencies, assumptions, issues and risks.

**Baselines in the project baseline set**

| kind | baseline id | version | taken_at / created_at | taken_by | taken_by_name | approved_by | approved_by_name |
|---|---|---|---|---|---|---|---|
| scope | 01a2290d-458a-76bf-9838-2ff7af213a0f | 1 | 2026-11-29T20:44:25.312162+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| schedule | 01a2290d-4d30-76a8-ad4e-329ee389a31a | 1 | 2026-11-29T20:44:27.284859+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| cost | 01a2290d-5d38-7a2f-a47d-04b550e8cf5d | 1 | 2026-11-29T20:44:31.387863+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

**Scheduled deliverable (WBS)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a2290d-4578-7a89-8922-10c0a0cacdbd | A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure | deliverable | open | null | 1.0 | 8 | 8 | 6 | 6 |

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

The cost baseline for S06c, MCP tasks — a long-running project asks for input is the frozen record described here. The cost baseline is row `01a2290d-5d38-7a2f-a47d-04b550e8cf5d` (kind `cost`, version 1), taken at `2026-11-29T20:44:31.387863+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d2b-7542-9574-e961ffd1b597` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T20:44:31.387863+00:00` and its snapshot is frozen. No monetary amount, rate, budget line or cost ledger row is recorded in the cost baseline snapshot. The quantities the snapshot does carry are the WBS scoring fields of the single deliverable `01a2290d-4578-7a89-8922-10c0a0cacdbd`: job_size 8, business_value 8, risk_reduction 6 and time_criticality 6. The three risks recorded against the project are reproduced below with their severity and impact values exactly as the register states them.

**Risks on the cost baseline register**

- `S06c-R3` (medium, impact 3): The `failed` state must never reach the wire, which makes the terminal check ordering load-bearing
- `S06c-R2` (medium, impact 4): The reaper must skip project executions, and its correctness depends on that predicate
- `S06c-R1` (medium, impact 3): The live one-live-run property depends on a partial index, because the existing unique index does not dedupe nulls

**Cost baseline scoring (WBS)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a2290d-4578-7a89-8922-10c0a0cacdbd | A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure | deliverable | open | null | 1.0 | 8 | 8 | 6 | 6 |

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

The three baseline gates for S06c, MCP tasks — a long-running project asks for input are recorded as approved PM approval rows (`01a2290d-4592-7dc3-a4fa-b5bbe07f78a7` -> `Approve the scope baseline`; `01a2290d-4d39-7144-b381-0971cc3e4169` -> `Approve the schedule baseline`; `01a2290d-5d40-7b85-9321-c237f66f0aa3` -> `Approve the cost baseline`). Each row has kind `pm`, gate `baseline`, status `approved`, version 2 and required_decisions 1, with `meta.approver_kind` `human` and gate_policy floor 1 from source `default`. All three were requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` (georgiedekker); on every row `card_id`, `expires_at` and `run_id` are null. The approved baseline rows themselves carry approved_by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`).

**Baseline approval rows**

| id | baseline_id | description | gate | status | version | required_decisions | requested_by | created_at | updated_at | approver_kind | gate_policy |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 01a2290d-4592-7dc3-a4fa-b5bbe07f78a7 | 01a2290d-458a-76bf-9838-2ff7af213a0f | Approve the scope baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:44:25.312162+00:00 | 2026-11-29T20:45:28.923436+00:00 | human | floor=1, source=default |
| 01a2290d-4d39-7144-b381-0971cc3e4169 | 01a2290d-4d30-76a8-ad4e-329ee389a31a | Approve the schedule baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:44:27.284859+00:00 | 2026-11-29T20:44:29.357522+00:00 | human | floor=1, source=default |
| 01a2290d-5d40-7b85-9321-c237f66f0aa3 | 01a2290d-5d38-7a2f-a47d-04b550e8cf5d | Approve the cost baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:44:31.387863+00:00 | 2026-11-29T20:44:33.586339+00:00 | human | floor=1, source=default |

**Approved baselines**

| kind | baseline id | version | taken_at / created_at | taken_by | taken_by_name | approved_by | approved_by_name |
|---|---|---|---|---|---|---|---|
| scope | 01a2290d-458a-76bf-9838-2ff7af213a0f | 1 | 2026-11-29T20:44:25.312162+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| schedule | 01a2290d-4d30-76a8-ad4e-329ee389a31a | 1 | 2026-11-29T20:44:27.284859+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| cost | 01a2290d-5d38-7a2f-a47d-04b550e8cf5d | 1 | 2026-11-29T20:44:31.387863+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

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
