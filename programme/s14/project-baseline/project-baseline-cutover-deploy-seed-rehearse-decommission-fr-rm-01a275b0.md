---
document_id: "01a275b0-275d-7738-9829-bf498b97dd9e"
version: 1
title: "Project Baseline — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka"
project: "S14"
unit: "artefact:S14:project-baseline:6fe06b2a7a5a8b2e"
category: "project-baseline"
published_at: "2026-12-14T17:58:49.952963+00:00"
---

# Project Baseline — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

## Scope

This scope baseline records the frozen project scope for Cutover — deploy, seed, rehearse, decommission fr / RM / Planka (project_id `01a1d039-0d2f-75f2-a1fb-aa95893aa206`), taken at 2026-11-30T08:40:14.828383+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The snapshot is version 1 with `frozen` set to true. It binds one deliverable, "The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed" (`01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a`), a deliverable at position 1.0 with status `open`, business value 8, job size 8, risk reduction 9 and time criticality 7. The scope register carries 8 entries (1 assumption, 1 benefit, 1 dependency, 3 issues, 2 risks), reproduced in the table below with their codes, statuses, severities, impacts and record identifiers; the complete scope baseline record follows in JSON.

| Code | Kind | Status | Severity | Impact | Title | Id |
|---|---|---|---|---|---|---|
| S14-B1 | benefit | open | — | — | One live service replaces a three-service legacy chain | `01a22b9c-9618-711d-8996-de418e936dc5` |
| S14-D1 | dependency | open | — | — | S14 depends on S00, S06b, S12 and S13 | `01a22b9c-8a62-772d-a987-e98ada553a44` |
| S14-A1 | assumption | open | — | — | The deployed service still runs the digest the cutover shipped | `01a22b9c-7eaf-7a72-a3a6-d5addb71b39a` |
| S14-I2 | issue | open | — | — | The P6 release receipt is absent at HEAD | `01a22b9c-7314-7246-820e-b9219495298c` |
| S14-I1 | issue | open | — | — | Issue #29 remains open: the cutover plan rewrite for independent deployment | `01a22b9c-679b-7f35-8dc0-33d6b9ac794e` |
| S14-R2 | risk | open | high | 4 | A hidden path could still reach a legacy system after the decommission is claimed | `01a22b9c-5b75-76f6-a41f-ccb012038b3e` |
| S14-R1 | risk | open | high | 3 | The R0–R7 cutover receipts were never committed and cannot be reconstructed | `01a22b9c-4f89-70f0-96b6-f36ef13bfa22` |
| U5-RESIDUAL-S14 | issue | accepted | P0 | — | S14 cutover residual accepted by the owner (2026-11-22) | `01a20208-0c30-7f4f-a3b7-ab1b467e2b46` |

| Deliverable | Kind | Position | Status | Business value | Job size | Risk reduction | Time criticality | Id |
|---|---|---|---|---|---|---|---|---|
| The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed | deliverable | 1.0 | open | 8 | 8 | 9 | 7 | `01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a` |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:40:14.828383+00:00",
      "id": "01a22b9c-a430-7509-81d8-42714d4fe5f2",
      "kind": "scope",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:14.828383+00:00",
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
      "created_at": "2026-11-30T08:40:14.828383+00:00",
      "id": "01a22b9c-a430-7509-81d8-42714d4fe5f2",
      "kind": "scope",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:14.828383+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:40:18.383607+00:00",
      "id": "01a22b9c-b177-79f3-b58c-c60bbb593137",
      "kind": "schedule",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:18.383607+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:40:25.956625+00:00",
      "id": "01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e",
      "kind": "cost",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:25.956625+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

This schedule baseline is the schedule record of the frozen snapshot for Cutover — deploy, seed, rehearse, decommission fr / RM / Planka (project_id `01a1d039-0d2f-75f2-a1fb-aa95893aa206`). It was taken at 2026-11-30T08:40:18.383607+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), is version 1 and has `frozen` set to true. The snapshot schedules one deliverable, "The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed" (`01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a`), at position 1.0 with status `open`, business value 8, job size 8, risk reduction 9 and time criticality 7. The register carried with the schedule has 8 entries: 1 accepted (U5-RESIDUAL-S14); 7 open (S14-B1, S14-D1, S14-A1, S14-I2, S14-I1, S14-R2, S14-R1). The schedule baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:40:18.383607+00:00",
      "id": "01a22b9c-b177-79f3-b58c-c60bbb593137",
      "kind": "schedule",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:18.383607+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

This cost baseline is the cost record of the frozen snapshot for Cutover — deploy, seed, rehearse, decommission fr / RM / Planka (project_id `01a1d039-0d2f-75f2-a1fb-aa95893aa206`), taken at 2026-11-30T08:40:25.956625+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), version 1 with `frozen` set to true. The record carries no monetary amounts; its quantitative cost view is the single deliverable "The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed" (`01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a`) at position 1.0 with status `open`, business value 8, job size 8, risk reduction 9 and time criticality 7. The register risk entries borne by the cost view are: S14-R2 (high severity, impact 4): A hidden path could still reach a legacy system after the decommission is claimed; S14-R1 (high severity, impact 3): The R0–R7 cutover receipts were never committed and cannot be reconstructed. The cost baseline record follows in JSON.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T08:40:25.956625+00:00",
      "id": "01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e",
      "kind": "cost",
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
        "register": [
          {
            "code": "S14-B1",
            "id": "01a22b9c-9618-711d-8996-de418e936dc5",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One live service replaces a three-service legacy chain"
          },
          {
            "code": "S14-D1",
            "id": "01a22b9c-8a62-772d-a987-e98ada553a44",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S14 depends on S00, S06b, S12 and S13"
          },
          {
            "code": "S14-A1",
            "id": "01a22b9c-7eaf-7a72-a3a6-d5addb71b39a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The deployed service still runs the digest the cutover shipped"
          },
          {
            "code": "S14-I2",
            "id": "01a22b9c-7314-7246-820e-b9219495298c",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The P6 release receipt is absent at HEAD"
          },
          {
            "code": "S14-I1",
            "id": "01a22b9c-679b-7f35-8dc0-33d6b9ac794e",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Issue #29 remains open: the cutover plan rewrite for independent deployment"
          },
          {
            "code": "S14-R2",
            "id": "01a22b9c-5b75-76f6-a41f-ccb012038b3e",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A hidden path could still reach a legacy system after the decommission is claimed"
          },
          {
            "code": "S14-R1",
            "id": "01a22b9c-4f89-70f0-96b6-f36ef13bfa22",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The R0\u2013R7 cutover receipts were never committed and cannot be reconstructed"
          },
          {
            "code": "U5-RESIDUAL-S14",
            "id": "01a20208-0c30-7f4f-a3b7-ab1b467e2b46",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "S14 cutover residual accepted by the owner (2026-11-22)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed"
          }
        ]
      },
      "taken_at": "2026-11-30T08:40:25.956625+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The baseline gate for Cutover — deploy, seed, rehearse, decommission fr / RM / Planka (project_id `01a1d039-0d2f-75f2-a1fb-aa95893aa206`) records 3 approval cards from `work.json#/approvals`, one each for the scope, schedule and cost baselines. Approve the scope baseline (card `01a22b9c-a502-75c2-8d25-47d444e8d17c`, gate `baseline`, baseline `01a22b9c-a430-7509-81d8-42714d4fe5f2`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-30T08:40:14.828383+00:00, last updated 2026-11-30T08:41:37.579434+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the schedule baseline (card `01a22b9c-b24d-7d6c-813c-50fed8cae81f`, gate `baseline`, baseline `01a22b9c-b177-79f3-b58c-c60bbb593137`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-30T08:40:18.383607+00:00, last updated 2026-11-30T08:40:21.836752+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the cost baseline (card `01a22b9c-cfc2-7143-9aa4-a46baeff695d`, gate `baseline`, baseline `01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-30T08:40:25.956625+00:00, last updated 2026-11-30T08:40:29.524032+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`. The three baseline records themselves each carry `approved_by` conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), confirming the approved state of the frozen snapshot. The approval records follow in JSON.

| Description | Gate | Baseline id | Card id | Status | Approver kind | Requested by | Created | Updated | Version |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | baseline | `01a22b9c-a430-7509-81d8-42714d4fe5f2` | `01a22b9c-a502-75c2-8d25-47d444e8d17c` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-30T08:40:14.828383+00:00 | 2026-11-30T08:41:37.579434+00:00 | 2 |
| Approve the schedule baseline | baseline | `01a22b9c-b177-79f3-b58c-c60bbb593137` | `01a22b9c-b24d-7d6c-813c-50fed8cae81f` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-30T08:40:18.383607+00:00 | 2026-11-30T08:40:21.836752+00:00 | 2 |
| Approve the cost baseline | baseline | `01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e` | `01a22b9c-cfc2-7143-9aa4-a46baeff695d` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-30T08:40:25.956625+00:00 | 2026-11-30T08:40:29.524032+00:00 | 2 |

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T08:40:14.828383+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b9c-a502-75c2-8d25-47d444e8d17c",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b9c-a430-7509-81d8-42714d4fe5f2",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:41:37.579434+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T08:40:18.383607+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b9c-b24d-7d6c-813c-50fed8cae81f",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b9c-b177-79f3-b58c-c60bbb593137",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:40:21.836752+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T08:40:25.956625+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b9c-cfc2-7143-9aa4-a46baeff695d",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T08:40:29.524032+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

## Links

This record is grounded in two live sources recorded with the baseline: `msp.json#/project_baselines` for the frozen scope, schedule and cost snapshots and `work.json#/approvals` for the three baseline gate cards. The standard artefact key is `artefact:S14:project-baseline:6fe06b2a7a5a8b2e` with unit `artefact:S14:project-baseline:6fe06b2a7a5a8b2e`, and the project identifier linking the baseline rows and approval cards is `01a1d039-0d2f-75f2-a1fb-aa95893aa206`. The three baseline record identifiers are scope `01a22b9c-a430-7509-81d8-42714d4fe5f2`, schedule `01a22b9c-b177-79f3-b58c-c60bbb593137` and cost `01a22b9c-ceef-7e70-83ca-d3cc3aca2f4e`.
