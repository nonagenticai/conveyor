# Project Baseline — Requirements, catalogues, revisions, quality scoring, search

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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.411283+00:00",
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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.411283+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.648902+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "id": "01a223d6-1785-7147-bbd2-431f06af30b8",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:03.00407+00:00",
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
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.648902+00:00",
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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.411283+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.648902+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "id": "01a223d6-1785-7147-bbd2-431f06af30b8",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:03.00407+00:00",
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
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "id": "01a223d6-1785-7147-bbd2-431f06af30b8",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:03.00407+00:00",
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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.411283+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.648902+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "id": "01a223d6-1785-7147-bbd2-431f06af30b8",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:03.00407+00:00",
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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d6-154c-77ed-af9e-14f16a780b00",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:26:13.943427+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d6-1627-71ff-985e-b3570635c874",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:26:02.818111+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d6-1788-700c-9a1a-2c91c6a40c34",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d6-1785-7147-bbd2-431f06af30b8",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:26:03.170032+00:00",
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
      "created_at": "2026-11-28T20:26:02.411283+00:00",
      "id": "01a223d6-1546-7646-8de8-4ca6b00cc038",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.411283+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:02.648902+00:00",
      "id": "01a223d6-1623-7c5b-b10f-e6102a4f7825",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:02.648902+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:26:03.00407+00:00",
      "id": "01a223d6-1785-7147-bbd2-431f06af30b8",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223d6-1416-7cca-aa20-876c3bbc3f78",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223d6-120c-7528-9557-a0527ce75a9b",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223d6-116e-7fd3-8595-46c3c498462d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223d6-10a3-7730-9e85-d6d0ad00d428",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223d6-0fcb-7cdc-89db-ca87f50b3805",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223d6-0f2f-7a6e-95c7-96e2dd90e525",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223d6-0e64-7fc5-ba5b-79bd4dd2b554",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223d6-0dba-7ccf-9012-333f98b7a3ec",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223d6-0d20-77cd-be9e-09a889d64212",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223d6-0c88-79bf-a137-a3dbe5c70f04",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223d6-0bf0-74cd-9b9e-862c919cb00b",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223d6-0b54-71c4-a3b2-3741ee6622fa",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223d6-0a91-7efb-be56-b1187c53869c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The plan \u00a77 functional gate has no recorded run"
          },
          {
            "code": "U3-EXC-S07",
            "id": "01a1fbad-2d6e-7c68-9968-af101d0acb0c",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S07)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223d6-153b-7ee4-a543-9738ee9fdbb6",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The requirements and search slice \u2014 one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake"
          }
        ]
      },
      "taken_at": "2026-11-28T20:26:03.00407+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
