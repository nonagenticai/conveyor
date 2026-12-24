---
document_id: "01a275ae-ba82-7414-bb2a-a900a67b59e1"
version: 1
title: "Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations"
project: "S10"
unit: "artefact:S10:project-baseline:db00b1284f0440d1"
category: "project-baseline"
published_at: "2026-12-14T17:57:22.186861+00:00"
---

# Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations

## Scope

The scope baseline for Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations is recorded as row `01a22869-0a5a-7a99-aa3c-89073b59a960` (kind `scope`, version 1) in `msp.json#/project_baselines` for project `01a1d039-0d2d-787e-853e-fef542ec8815`. It was taken at 2026-11-29T17:45:02.267706+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), created at 2026-11-29T17:45:02.267706+00:00, and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The snapshot is frozen (`snapshot.frozen` = true), carries `project_id` `01a1d039-0d2d-787e-853e-fef542ec8815`, and holds 21 register items — 5 benefits, 5 issues, 4 assumptions, 4 risks, 3 dependencys — and 1 WBS deliverable: "The copilot as one action surface — proposals, durable conversations and replay" (id `01a22869-0a4b-7b87-acdd-e320b07b02c5`, kind `deliverable`, status `open`, position 1.0, business value 9, job size 9, risk reduction 8, time criticality 8). The record is reproduced verbatim below, with every identifier, status and timestamp unchanged.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:02.267706+00:00",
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
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:02.267706+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:04.111769+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "id": "01a22869-1eb5-7397-9776-be1804c40d3c",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:07.485015+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations is recorded as row `01a22869-118f-71b8-aec7-5156aeb62bf3` (kind `schedule`, version 1) in `msp.json#/project_baselines` for project `01a1d039-0d2d-787e-853e-fef542ec8815`. It was taken at 2026-11-29T17:45:04.111769+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), created at 2026-11-29T17:45:04.111769+00:00, and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot carries `project_id` `01a1d039-0d2d-787e-853e-fef542ec8815`, the same 21 register items (5 benefits, 5 issues, 4 assumptions, 4 risks, 3 dependencys) and the same 1 WBS deliverable, "The copilot as one action surface — proposals, durable conversations and replay" (id `01a22869-0a4b-7b87-acdd-e320b07b02c5`). The schedule baseline records the frozen snapshot in full below.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:04.111769+00:00",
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
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:02.267706+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:04.111769+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "id": "01a22869-1eb5-7397-9776-be1804c40d3c",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:07.485015+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations is recorded as row `01a22869-1eb5-7397-9776-be1804c40d3c` (kind `cost`, version 1) in `msp.json#/project_baselines` for project `01a1d039-0d2d-787e-853e-fef542ec8815`. It was taken at 2026-11-29T17:45:07.485015+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), created at 2026-11-29T17:45:07.485015+00:00, and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot carries `project_id` `01a1d039-0d2d-787e-853e-fef542ec8815`, the same 21 register items (5 benefits, 5 issues, 4 assumptions, 4 risks, 3 dependencys) and the same 1 WBS deliverable, "The copilot as one action surface — proposals, durable conversations and replay" (id `01a22869-0a4b-7b87-acdd-e320b07b02c5`). The cost baseline records the frozen snapshot in full below.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "id": "01a22869-1eb5-7397-9776-be1804c40d3c",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:07.485015+00:00",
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
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:02.267706+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:04.111769+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "id": "01a22869-1eb5-7397-9776-be1804c40d3c",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:07.485015+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The Approval register for Project Baseline — Copilot / AG-UI — one action surface, proposals, conversations holds 3 approval rows from `work.json#/approvals`, one for each of the three baselines — scope, schedule and cost. All three are `pm` gates on the `baseline` gate with status `approved`, a `human` approver kind, required_decisions 1 and the default gate policy (floor 1, source `default`), and each is linked to its baseline id: `01a22869-0a5a-7a99-aa3c-89073b59a960` (scope), `01a22869-118f-71b8-aec7-5156aeb62bf3` (schedule) and `01a22869-1eb5-7397-9776-be1804c40d3c` (cost). Every approval was requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`; card_id, expires_at and run_id are null on all three rows. The approval records are listed here and reproduced in full below.

- Approval `01a22869-0a61-7cab-96fd-e3a432533330` (pm, gate `baseline`): Approve the scope baseline for baseline `01a22869-0a5a-7a99-aa3c-89073b59a960` — status `approved`, required decisions 1, approver kind `human`, gate policy floor 1 from `default`, requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created 2026-11-29T17:45:02.267706+00:00, updated 2026-11-29T17:45:58.633519+00:00, version 2.
- Approval `01a22869-119c-7e12-8e83-a9baf297aaff` (pm, gate `baseline`): Approve the schedule baseline for baseline `01a22869-118f-71b8-aec7-5156aeb62bf3` — status `approved`, required decisions 1, approver kind `human`, gate policy floor 1 from `default`, requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created 2026-11-29T17:45:04.111769+00:00, updated 2026-11-29T17:45:05.777673+00:00, version 2.
- Approval `01a22869-1ebd-727f-a266-26c667f5c1b1` (pm, gate `baseline`): Approve the cost baseline for baseline `01a22869-1eb5-7397-9776-be1804c40d3c` — status `approved`, required decisions 1, approver kind `human`, gate policy floor 1 from `default`, requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created 2026-11-29T17:45:07.485015+00:00, updated 2026-11-29T17:45:09.132062+00:00, version 2.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22869-0a61-7cab-96fd-e3a432533330",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:45:58.633519+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22869-119c-7e12-8e83-a9baf297aaff",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:45:05.777673+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22869-1ebd-727f-a266-26c667f5c1b1",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22869-1eb5-7397-9776-be1804c40d3c",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:45:09.132062+00:00",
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
      "created_at": "2026-11-29T17:45:02.267706+00:00",
      "id": "01a22869-0a5a-7a99-aa3c-89073b59a960",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:02.267706+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:04.111769+00:00",
      "id": "01a22869-118f-71b8-aec7-5156aeb62bf3",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:04.111769+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:45:07.485015+00:00",
      "id": "01a22869-1eb5-7397-9776-be1804c40d3c",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
        "register": [
          {
            "code": "S10-B5",
            "id": "01a22869-02f7-7545-93d0-2e265fd9c428",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A proposal does not expose a secret-bearing input to approvers"
          },
          {
            "code": "S10-B4",
            "id": "01a22868-fb95-76f7-9631-d9a8bc1172d8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coverage gate fails by name rather than widening an exemption"
          },
          {
            "code": "S10-B3",
            "id": "01a22868-f510-7836-9669-eea0c270ab3e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Conversations are durable and replayable without a second execution log"
          },
          {
            "code": "S10-B2",
            "id": "01a22868-ee6b-7057-bb44-7dfb08d60a3a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A destructive tool call becomes a decidable approval"
          },
          {
            "code": "S10-B1",
            "id": "01a22868-e7d9-718b-924e-63dd2dafdf2c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One action surface replaces a second copilot registry"
          },
          {
            "code": "S10-D3",
            "id": "01a22868-e12a-7829-8048-eb3477153e72",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S06b's agent principal is the machine consumer of the same projection"
          },
          {
            "code": "S10-D2",
            "id": "01a22868-da06-7139-abb4-42fb2c61c3d0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 renders the declared screens and S14 carries the deployed proof"
          },
          {
            "code": "S10-D1",
            "id": "01a22868-d24f-7ea6-ab7c-e30e8c402991",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S10 depends on S02, S03, S04 and S06"
          },
          {
            "code": "S10-A4",
            "id": "01a22868-c980-7df0-8545-b92cf35182b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The tenant key used to seal a proposal input is available to the executing process"
          },
          {
            "code": "S10-A3",
            "id": "01a22868-c097-72d0-b2f5-da7555803b48",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Approvals never expire is the owner ruling the proposal rows follow"
          },
          {
            "code": "S10-A2",
            "id": "01a22868-b88a-768b-b322-6d9f23143719",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The suites are the proof boundary; no deployed copilot run is claimed"
          },
          {
            "code": "S10-A1",
            "id": "01a22868-b139-7a85-ad0a-f7303d71df5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S10"
          },
          {
            "code": "S10-I4",
            "id": "01a22868-a926-7ff4-aa42-68c4f7f46328",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The suite set has grown beyond the plan's eight named API suites"
          },
          {
            "code": "S10-I3",
            "id": "01a22868-a135-77c5-b051-747fae66f4a3",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The agent-surface module header contradicts the suite on the omitted-call refusal"
          },
          {
            "code": "S10-I2",
            "id": "01a22868-98c6-7c72-a4fa-e3d5686a651a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The slice plan's deliverable paths have drifted from the tree"
          },
          {
            "code": "S10-I1",
            "id": "01a22868-8ffd-721b-bad0-4d0995594876",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The record was closed with no charter, baseline, contract, artefact set or Phase-G review"
          },
          {
            "code": "S10-R4",
            "id": "01a22868-8831-7566-90f9-f3d284c15904",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "The AG-UI adapter's live consumer is not proven by the golden-frame suite"
          },
          {
            "code": "S10-R3",
            "id": "01a22868-80d1-7d0c-9392-9060ed10fdea",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A sealed proposal input depends on the tenant key being available at execution"
          },
          {
            "code": "S10-R2",
            "id": "01a22868-78bb-747d-bf81-b776b8031766",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Exactly-once execution depends on the claim lease and the idempotency key together"
          },
          {
            "code": "S10-R1",
            "id": "01a22868-71d5-7064-a730-566e901bd53e",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The model boundary is external, so a router outage stops every turn"
          },
          {
            "code": "U3-EXC-S10",
            "id": "01a1fbae-2b08-70fc-9704-ad41ef5c3be8",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S10)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22869-0a4b-7b87-acdd-e320b07b02c5",
            "job_size": 9,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "The copilot as one action surface \u2014 proposals, durable conversations and replay"
          }
        ]
      },
      "taken_at": "2026-11-29T17:45:07.485015+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
