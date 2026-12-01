# Project Baseline — One organisation loop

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
