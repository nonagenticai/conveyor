---
document_id: "01a275b0-91f0-7157-beb1-5d9edc33f7ba"
version: 1
title: "Project Baseline — One organisation loop"
project: "T12"
unit: "artefact:T12:project-baseline:56652bf35ebdc951"
category: "project-baseline"
published_at: "2026-12-14T17:59:20.978049+00:00"
---

# Project Baseline — One organisation loop

## Scope

The scope baseline for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` is the frozen snapshot recorded as baseline `01a22d2b-1364-79f5-95b7-a043a8499d31`, taken at `2026-11-30T15:55:26.522859+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), at version 1 and created at `2026-11-30T15:55:26.522859+00:00`. The snapshot marks `frozen: true` and fixes one WBS deliverable, `01a22d2b-11b6-70d3-81ed-0582ec03a182` — “V2's acceptance — one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured” — with kind deliverable, parent_id null, position 1.0, job_size 8, business_value 9, risk_reduction 8, time_criticality 5 and status open. Its register carries 18 entries — benefits (2): T12-B2 — Predictable delivery — B6, enabling — status open | T12-B1 — Auditable decisions — B1, enabling — status open; dependencies (4): T12-D4 — Promotion depends on #852 — status closed | T12-D3 — The tranche-13 authorisation depends on #755 — status open | T12-D2 — The live halves depend on the deployment slice #8 — status open | T12-D1 — T12 depends on every T slice and P0 — status met; assumptions (3): T12-A3 — The organisation-gate fixture pattern is reusable unchanged — status met | T12-A2 — The operational area is a benefit-profile field — status open | T12-A1 — Fixtures are test-only — status met; issues (4): T12-I4 — The published snapshot and the replay record disagree on the status — status open | T12-I3 — P7's live half is unexercised by owner ruling — status open | T12-I2 — The manifest's gate text contradicted the record — status open | T12-I1 — The closure review was never published — status open; risks (5): T12-R5 — Benefit attribution degrades to prose — status open — impact 4 — severity high | T12-R4 — The live halves wait on the deployment slice — status open — impact 3 — severity medium | T12-R3 — No conveyor-side budget refusal — status open — impact 4 — severity high | T12-R2 — The audit primitive is mistaken for coverage — status mitigated — impact 4 — severity high | T12-R1 — A blocker unmerged stops the harness compiling — status mitigated — impact 3 — severity medium.



```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "kind": "scope",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:26.522859+00:00",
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
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "kind": "scope",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:26.522859+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
      "kind": "schedule",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:30.275984+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
      "kind": "cost",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:37.910906+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` is the frozen snapshot recorded as baseline `01a22d2b-2113-7ace-9bc1-db29a4719a48`, taken at `2026-11-30T15:55:30.275984+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), at version 1 and created at `2026-11-30T15:55:30.275984+00:00`. The snapshot marks `frozen: true` and fixes one WBS deliverable, `01a22d2b-11b6-70d3-81ed-0582ec03a182` — “V2's acceptance — one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured” — with kind deliverable, parent_id null, position 1.0, job_size 8, business_value 9, risk_reduction 8, time_criticality 5 and status open. Its register carries 18 entries — benefits (2): T12-B2 — Predictable delivery — B6, enabling — status open | T12-B1 — Auditable decisions — B1, enabling — status open; dependencies (4): T12-D4 — Promotion depends on #852 — status closed | T12-D3 — The tranche-13 authorisation depends on #755 — status open | T12-D2 — The live halves depend on the deployment slice #8 — status open | T12-D1 — T12 depends on every T slice and P0 — status met; assumptions (3): T12-A3 — The organisation-gate fixture pattern is reusable unchanged — status met | T12-A2 — The operational area is a benefit-profile field — status open | T12-A1 — Fixtures are test-only — status met; issues (4): T12-I4 — The published snapshot and the replay record disagree on the status — status open | T12-I3 — P7's live half is unexercised by owner ruling — status open | T12-I2 — The manifest's gate text contradicted the record — status open | T12-I1 — The closure review was never published — status open; risks (5): T12-R5 — Benefit attribution degrades to prose — status open — impact 4 — severity high | T12-R4 — The live halves wait on the deployment slice — status open — impact 3 — severity medium | T12-R3 — No conveyor-side budget refusal — status open — impact 4 — severity high | T12-R2 — The audit primitive is mistaken for coverage — status mitigated — impact 4 — severity high | T12-R1 — A blocker unmerged stops the harness compiling — status mitigated — impact 3 — severity medium.



```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
      "kind": "schedule",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:30.275984+00:00",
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
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "kind": "scope",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:26.522859+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
      "kind": "schedule",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:30.275984+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
      "kind": "cost",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:37.910906+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` is the frozen snapshot recorded as baseline `01a22d2b-3ecd-7cde-90a8-b08b42761d84`, taken at `2026-11-30T15:55:37.910906+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), at version 1 and created at `2026-11-30T15:55:37.910906+00:00`. The snapshot marks `frozen: true` and fixes one WBS deliverable, `01a22d2b-11b6-70d3-81ed-0582ec03a182` — “V2's acceptance — one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured” — with kind deliverable, parent_id null, position 1.0, job_size 8, business_value 9, risk_reduction 8, time_criticality 5 and status open. Its register carries 18 entries — benefits (2): T12-B2 — Predictable delivery — B6, enabling — status open | T12-B1 — Auditable decisions — B1, enabling — status open; dependencies (4): T12-D4 — Promotion depends on #852 — status closed | T12-D3 — The tranche-13 authorisation depends on #755 — status open | T12-D2 — The live halves depend on the deployment slice #8 — status open | T12-D1 — T12 depends on every T slice and P0 — status met; assumptions (3): T12-A3 — The organisation-gate fixture pattern is reusable unchanged — status met | T12-A2 — The operational area is a benefit-profile field — status open | T12-A1 — Fixtures are test-only — status met; issues (4): T12-I4 — The published snapshot and the replay record disagree on the status — status open | T12-I3 — P7's live half is unexercised by owner ruling — status open | T12-I2 — The manifest's gate text contradicted the record — status open | T12-I1 — The closure review was never published — status open; risks (5): T12-R5 — Benefit attribution degrades to prose — status open — impact 4 — severity high | T12-R4 — The live halves wait on the deployment slice — status open — impact 3 — severity medium | T12-R3 — No conveyor-side budget refusal — status open — impact 4 — severity high | T12-R2 — The audit primitive is mistaken for coverage — status mitigated — impact 4 — severity high | T12-R1 — A blocker unmerged stops the harness compiling — status mitigated — impact 3 — severity medium.



```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
      "kind": "cost",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:37.910906+00:00",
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
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "kind": "scope",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:26.522859+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
      "kind": "schedule",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:30.275984+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
      "kind": "cost",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:37.910906+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

All three baselines for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` were submitted to the `baseline` gate as `pm`-kind approvals requested by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) (requester `01a1e607-17d9-77d3-98d3-a43a87c4633d`), each with card_id null, run_id null and expires_at null, created at the same timestamp as its baseline. In order: the approval `01a22d2b-1441-79ca-8be7-56748c7b5165` for “Approve the scope baseline” (baseline_id `01a22d2b-1364-79f5-95b7-a043a8499d31`, gate_policy floor 1 with source default, approver_kind human, required_decisions 1) is approved at version 2, updated `2026-11-30T15:57:00.147816+00:00`; the approval `01a22d2b-21ec-7f98-8ca0-5073bfe5817e` for “Approve the schedule baseline” (baseline_id `01a22d2b-2113-7ace-9bc1-db29a4719a48`, gate_policy floor 1 with source default, approver_kind human, required_decisions 1) is approved at version 2, updated `2026-11-30T15:55:33.820279+00:00`; the approval `01a22d2b-3fa6-7bf5-bd6d-44fbd82c7a1a` for “Approve the cost baseline” (baseline_id `01a22d2b-3ecd-7cde-90a8-b08b42761d84`, gate_policy floor 1 with source default, approver_kind human, required_decisions 1) is approved at version 2, updated `2026-11-30T15:55:41.31597+00:00`.



```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22d2b-1441-79ca-8be7-56748c7b5165",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T15:57:00.147816+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22d2b-21ec-7f98-8ca0-5073bfe5817e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T15:55:33.820279+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22d2b-3fa6-7bf5-bd6d-44fbd82c7a1a",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T15:55:41.31597+00:00",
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
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "id": "01a22d2b-1364-79f5-95b7-a043a8499d31",
      "kind": "scope",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:26.522859+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:30.275984+00:00",
      "id": "01a22d2b-2113-7ace-9bc1-db29a4719a48",
      "kind": "schedule",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:30.275984+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T15:55:37.910906+00:00",
      "id": "01a22d2b-3ecd-7cde-90a8-b08b42761d84",
      "kind": "cost",
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
        "register": [
          {
            "code": "T12-B2",
            "id": "01a22d2b-04c0-73e7-9773-a12af5b178ec",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Predictable delivery \u2014 B6, enabling"
          },
          {
            "code": "T12-B1",
            "id": "01a22d2a-f84a-7f29-9b82-94e270faa590",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Auditable decisions \u2014 B1, enabling"
          },
          {
            "code": "T12-D4",
            "id": "01a22d2a-ec6d-7bf7-b48e-758ce59b276d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "closed",
            "title": "Promotion depends on #852"
          },
          {
            "code": "T12-D3",
            "id": "01a22d2a-e06e-7cfe-9b2a-42ff4b01cf6f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche-13 authorisation depends on #755"
          },
          {
            "code": "T12-D2",
            "id": "01a22d2a-d456-7753-9c31-f4c4e46c8962",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live halves depend on the deployment slice #8"
          },
          {
            "code": "T12-D1",
            "id": "01a22d2a-c8a1-7951-9c52-d88ec1942dad",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "T12 depends on every T slice and P0"
          },
          {
            "code": "T12-A3",
            "id": "01a22d2a-bcf5-7f5b-bdc9-cd01467023af",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "The organisation-gate fixture pattern is reusable unchanged"
          },
          {
            "code": "T12-A2",
            "id": "01a22d2a-b124-7f89-bb24-e047c7f52390",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The operational area is a benefit-profile field"
          },
          {
            "code": "T12-A1",
            "id": "01a22d2a-a538-7cc0-82de-05bb599aa51a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "met",
            "title": "Fixtures are test-only"
          },
          {
            "code": "T12-I4",
            "id": "01a22d2a-9961-724e-b37a-ffb93b170d8a",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The published snapshot and the replay record disagree on the status"
          },
          {
            "code": "T12-I3",
            "id": "01a22d2a-8da1-7226-9a00-ec77728bd566",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "P7's live half is unexercised by owner ruling"
          },
          {
            "code": "T12-I2",
            "id": "01a22d2a-816d-762e-b3ca-7bc2bd00cf43",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The manifest's gate text contradicted the record"
          },
          {
            "code": "T12-I1",
            "id": "01a22d2a-754b-72e3-9c6a-9be00b37a44b",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The closure review was never published"
          },
          {
            "code": "T12-R5",
            "id": "01a22d2a-6962-7096-a41f-ff0b1c496656",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Benefit attribution degrades to prose"
          },
          {
            "code": "T12-R4",
            "id": "01a22d2a-5cb5-7a98-b750-c8eb24840aa1",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live halves wait on the deployment slice"
          },
          {
            "code": "T12-R3",
            "id": "01a22d2a-50bc-77e0-8cef-d4380481e4bf",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No conveyor-side budget refusal"
          },
          {
            "code": "T12-R2",
            "id": "01a22d2a-4481-7928-96d4-41a9e9818b4e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "mitigated",
            "title": "The audit primitive is mistaken for coverage"
          },
          {
            "code": "T12-R1",
            "id": "01a22d2a-37e4-78e8-a997-c11677dd13c8",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "mitigated",
            "title": "A blocker unmerged stops the harness compiling"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 5,
            "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured"
          }
        ]
      },
      "taken_at": "2026-11-30T15:55:37.910906+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Links

The records reproduced in this document come from `msp.json#/project_baselines` for the three frozen baselines and from `work.json#/approvals` for the three `baseline` gate approvals. The register entries carried by the snapshots are identified by the codes T12-B2, T12-B1, T12-D4, T12-D3, T12-D2, T12-D1, T12-A3, T12-A2, T12-A1, T12-I4, T12-I3, T12-I2, T12-I1, T12-R5, T12-R4, T12-R3, T12-R2, T12-R1. Baseline records are keyed by the ids `01a22d2b-1364-79f5-95b7-a043a8499d31`, `01a22d2b-2113-7ace-9bc1-db29a4719a48` and `01a22d2b-3ecd-7cde-90a8-b08b42761d84` for project `01a1d039-0d36-7de8-891c-4d3dcf110cf5`.
