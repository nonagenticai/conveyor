# Project Baseline — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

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

The record the section derives from, or an explicit absence.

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

## Approval

The record the section derives from, or an explicit absence.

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
