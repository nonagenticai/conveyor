# Project Baseline — Tool authoring and BYO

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
