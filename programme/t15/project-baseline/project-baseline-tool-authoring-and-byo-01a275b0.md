---
document_id: "01a275b0-89ab-748c-b281-99cd54592a7d"
version: 1
title: "Project Baseline — Tool authoring and BYO"
project: "T15"
unit: "artefact:T15:project-baseline:56fa703f3ebdedc2"
category: "project-baseline"
published_at: "2026-12-14T17:59:18.957788+00:00"
---

# Project Baseline — Tool authoring and BYO

## Scope

This document records the project baseline for the unit identified by the natural key artefact:T15:project-baseline:56fa703f3ebdedc2, covering Tool authoring and BYO. The scope baseline is row 01a22c70-2e1b-7799-93b8-23ff2869ef2d (kind scope, version 1, project 01a1d039-0d37-7f20-9959-979c31daeb5e), taken at 2026-11-30T12:31:18.172703+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The snapshot is frozen: true, with project_id 01a1d039-0d37-7f20-9959-979c31daeb5e, 17 register entries (2 benefits, 4 dependencies, 3 assumptions, 2 issues and 6 risks) and 1 WBS deliverable. The single WBS deliverable is "Tool authoring and BYO — the spec→publish→call route, the tenant publication gate, the BYO MCP binding and the effect ceiling" (01a22c70-2ca4-79cb-81c4-30c10c3962ba, kind deliverable, parent_id null, position 1.0, status open), scored business_value 8, risk_reduction 8, time_criticality 5 and job_size 8. The register is grouped by kind as follows. Benefits (2): B6 (identified): Predictable delivery; B2 (identified): Less bespoke tooling. Dependencies (4): T15-D4 (closed): #86 — the delivery unit; T15-D3 (satisfied): P0 — the programme definition; T15-D2 (satisfied): T6 — the approval policy and service registration; T15-D1 (satisfied): T13 — the tool aggregates and broker. Assumptions (3): T15-A3 (satisfied): approval_policy can carry the approver fields; T15-A2 (satisfied): T6's service registration path exists; T15-A1 (satisfied): T13's broker and tool tables are the base. Issues (2): T15-I2 (closed): The V1 /tools surface is not evidence for T15; T15-I1 (closed): Promotion is a request, not an admin toggle. Risks (6): T15-R6 (open, severity low, impact 3): The publication gate could be unconfigurable; T15-R5 (open, severity high, impact 5): A credential could reach the call ledger; T15-R4 (open, severity medium, impact 3): MCP discovery could widen the bound subset; T15-R3 (open, severity medium, impact 4): The tool-as-action namespace could leak; T15-R2 (open, severity medium, impact 4): A binding could widen the ceiling; T15-R1 (open, severity medium, impact 3): OpenAPI 3.1 fidelity.

### Register

| Code | Kind | Status | Severity | Impact | Title |
| --- | --- | --- | --- | --- | --- |
| B6 | benefit | identified | null | null | Predictable delivery |
| B2 | benefit | identified | null | null | Less bespoke tooling |
| T15-D4 | dependency | closed | null | null | #86 — the delivery unit |
| T15-D3 | dependency | satisfied | null | null | P0 — the programme definition |
| T15-D2 | dependency | satisfied | null | null | T6 — the approval policy and service registration |
| T15-D1 | dependency | satisfied | null | null | T13 — the tool aggregates and broker |
| T15-A3 | assumption | satisfied | null | null | approval_policy can carry the approver fields |
| T15-A2 | assumption | satisfied | null | null | T6's service registration path exists |
| T15-A1 | assumption | satisfied | null | null | T13's broker and tool tables are the base |
| T15-I2 | issue | closed | null | null | The V1 /tools surface is not evidence for T15 |
| T15-I1 | issue | closed | null | null | Promotion is a request, not an admin toggle |
| T15-R6 | risk | open | low | 3 | The publication gate could be unconfigurable |
| T15-R5 | risk | open | high | 5 | A credential could reach the call ledger |
| T15-R4 | risk | open | medium | 3 | MCP discovery could widen the bound subset |
| T15-R3 | risk | open | medium | 4 | The tool-as-action namespace could leak |
| T15-R2 | risk | open | medium | 4 | A binding could widen the ceiling |
| T15-R1 | risk | open | medium | 3 | OpenAPI 3.1 fidelity |

### Work breakdown structure

| Id | Kind | Title | Status | Position | Job size | Business value | Risk reduction | Time criticality | Parent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22c70-2ca4-79cb-81c4-30c10c3962ba | deliverable | Tool authoring and BYO — the spec→publish→call route, the tenant publication gate, the BYO MCP binding and the effect ceiling | open | 1.0 | 8 | 8 | 8 | 5 | null |

### Scope baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:18.172703+00:00",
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
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:18.172703+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:21.918609+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:29.760053+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for this project is row 01a22c70-3be9-72d7-917f-91cb1f9710c1 (kind schedule, version 1, project 01a1d039-0d37-7f20-9959-979c31daeb5e), taken at 2026-11-30T12:31:21.918609+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The frozen snapshot (frozen: true) carries the same 17 register entries (2 benefits, 4 dependencies, 3 assumptions, 2 issues and 6 risks) and the same single WBS deliverable "Tool authoring and BYO — the spec→publish→call route, the tenant publication gate, the BYO MCP binding and the effect ceiling" (01a22c70-2ca4-79cb-81c4-30c10c3962ba) with status open, position 1.0, job_size 8, business_value 8, risk_reduction 8 and time_criticality 5. The schedule record therefore fixes that deliverable and the 17 register assessments as the scheduling baseline for the project.

### Schedule baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:21.918609+00:00",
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
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:18.172703+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:21.918609+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:29.760053+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for this project is row 01a22c70-5a9c-7db6-aecb-ac736fe9ce59 (kind cost, version 1, project 01a1d039-0d37-7f20-9959-979c31daeb5e), taken at 2026-11-30T12:31:29.760053+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. Its frozen snapshot (frozen: true) holds the same 17 register entries (2 benefits, 4 dependencies, 3 assumptions, 2 issues and 6 risks) and the same single WBS deliverable "Tool authoring and BYO — the spec→publish→call route, the tenant publication gate, the BYO MCP binding and the effect ceiling" (01a22c70-2ca4-79cb-81c4-30c10c3962ba) with business_value 8, risk_reduction 8, time_criticality 5, job_size 8, position 1.0 and status open. Those scoring fields and the 17 register entries (2 benefits, 4 dependencies, 3 assumptions, 2 issues and 6 risks) are the values frozen in this cost baseline snapshot.

### Cost baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:29.760053+00:00",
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
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:18.172703+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:21.918609+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:29.760053+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

This document records the project baseline for the unit identified by the natural key artefact:T15:project-baseline:56fa703f3ebdedc2, covering Tool authoring and BYO. The approval section holds 3 gate approval records from work.json#/approvals: row 01a22c70-2ef9-72e9-8fa1-87065d144c54 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the scope baseline" for baseline 01a22c70-2e1b-7799-93b8-23ff2869ef2d, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T12:31:18.172703+00:00, updated 2026-11-30T12:32:54.310587+00:00; row 01a22c70-3cc3-72dd-a0cd-5eadc6a3d19e (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the schedule baseline" for baseline 01a22c70-3be9-72d7-917f-91cb1f9710c1, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T12:31:21.918609+00:00, updated 2026-11-30T12:31:25.495741+00:00; row 01a22c70-5b72-7832-a516-288f51f48d2d (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the cost baseline" for baseline 01a22c70-5a9c-7db6-aecb-ac736fe9ce59, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T12:31:29.760053+00:00, updated 2026-11-30T12:31:33.325145+00:00. The accompanying baseline block repeats the 3 frozen baseline rows these approvals cover: scope baseline 01a22c70-2e1b-7799-93b8-23ff2869ef2d; schedule baseline 01a22c70-3be9-72d7-917f-91cb1f9710c1; cost baseline 01a22c70-5a9c-7db6-aecb-ac736fe9ce59. All three gates are in status approved with version 2, required_decisions 1 and approver_kind human.

### Approval records

| Id | Gate | Kind | Description | Baseline id | Status | Required decisions | Version | Approver kind | Policy floor | Policy source | Requested by | Card id | Expires at | Run id | Created at | Updated at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22c70-2ef9-72e9-8fa1-87065d144c54 | baseline | pm | Approve the scope baseline | 01a22c70-2e1b-7799-93b8-23ff2869ef2d | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-30T12:31:18.172703+00:00 | 2026-11-30T12:32:54.310587+00:00 |
| 01a22c70-3cc3-72dd-a0cd-5eadc6a3d19e | baseline | pm | Approve the schedule baseline | 01a22c70-3be9-72d7-917f-91cb1f9710c1 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-30T12:31:21.918609+00:00 | 2026-11-30T12:31:25.495741+00:00 |
| 01a22c70-5b72-7832-a516-288f51f48d2d | baseline | pm | Approve the cost baseline | 01a22c70-5a9c-7db6-aecb-ac736fe9ce59 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-30T12:31:29.760053+00:00 | 2026-11-30T12:31:33.325145+00:00 |

### Approval gate records

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22c70-2ef9-72e9-8fa1-87065d144c54",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T12:32:54.310587+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22c70-3cc3-72dd-a0cd-5eadc6a3d19e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T12:31:25.495741+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22c70-5b72-7832-a516-288f51f48d2d",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T12:31:33.325145+00:00",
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
      "created_at": "2026-11-30T12:31:18.172703+00:00",
      "id": "01a22c70-2e1b-7799-93b8-23ff2869ef2d",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:18.172703+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:21.918609+00:00",
      "id": "01a22c70-3be9-72d7-917f-91cb1f9710c1",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:21.918609+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T12:31:29.760053+00:00",
      "id": "01a22c70-5a9c-7db6-aecb-ac736fe9ce59",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7f20-9959-979c31daeb5e",
        "register": [
          {
            "code": "B6",
            "id": "01a22c70-1f75-7902-9bb1-7c0907db0a5a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Predictable delivery"
          },
          {
            "code": "B2",
            "id": "01a22c70-133a-739d-94e4-92db0f3c09ba",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "identified",
            "title": "Less bespoke tooling"
          },
          {
            "code": "T15-D4",
            "id": "01a22c70-0742-7b8b-8778-8e40b20899a1",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "#86 \u2014 the delivery unit"
          },
          {
            "code": "T15-D3",
            "id": "01a22c6f-fb75-7fbd-a27d-7277cd67aa38",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 \u2014 the programme definition"
          },
          {
            "code": "T15-D2",
            "id": "01a22c6f-ef83-72b1-bb8f-41223a1b3e84",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T6 \u2014 the approval policy and service registration"
          },
          {
            "code": "T15-D1",
            "id": "01a22c6f-e3cd-7e0a-8e6e-215241fb8888",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 \u2014 the tool aggregates and broker"
          },
          {
            "code": "T15-A3",
            "id": "01a22c6f-d7fc-798d-83fe-955569a0a3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "approval_policy can carry the approver fields"
          },
          {
            "code": "T15-A2",
            "id": "01a22c6f-cc24-71f2-9d66-ad1bf522e699",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T6's service registration path exists"
          },
          {
            "code": "T15-A1",
            "id": "01a22c6f-c094-733c-bb91-f04bf9e4403a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "satisfied",
            "title": "T13's broker and tool tables are the base"
          },
          {
            "code": "T15-I2",
            "id": "01a22c6f-b4ad-7a36-826a-8a4b34cb3394",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "The V1 /tools surface is not evidence for T15"
          },
          {
            "code": "T15-I1",
            "id": "01a22c6f-a8ec-7ad0-a0d5-9dc829818d45",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "closed",
            "title": "Promotion is a request, not an admin toggle"
          },
          {
            "code": "T15-R6",
            "id": "01a22c6f-9d01-7132-a339-10ac71e42741",
            "impact": 3,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The publication gate could be unconfigurable"
          },
          {
            "code": "T15-R5",
            "id": "01a22c6f-911b-75c7-955a-ff569deea7ea",
            "impact": 5,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A credential could reach the call ledger"
          },
          {
            "code": "T15-R4",
            "id": "01a22c6f-8550-7825-8235-9ae66caab372",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "MCP discovery could widen the bound subset"
          },
          {
            "code": "T15-R3",
            "id": "01a22c6f-795e-746a-b03f-9e2c3da54556",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The tool-as-action namespace could leak"
          },
          {
            "code": "T15-R2",
            "id": "01a22c6f-6d80-792c-b0ae-4f14c5327d8b",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A binding could widen the ceiling"
          },
          {
            "code": "T15-R1",
            "id": "01a22c6f-61a1-7535-ad4a-193aa70ce875",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "OpenAPI 3.1 fidelity"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22c70-2ca4-79cb-81c4-30c10c3962ba",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "Tool authoring and BYO \u2014 the spec\u2192publish\u2192call route, the tenant publication gate, the BYO MCP binding and the effect ceiling"
          }
        ]
      },
      "taken_at": "2026-11-30T12:31:29.760053+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
