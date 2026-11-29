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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:55.926031+00:00",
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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:55.926031+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:57.468989+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:51:00.989445+00:00",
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
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:57.468989+00:00",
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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:55.926031+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:57.468989+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:51:00.989445+00:00",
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
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:51:00.989445+00:00",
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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:55.926031+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:57.468989+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:51:00.989445+00:00",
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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223ec-df41-7757-a97a-d4c574239efb",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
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
      "updated_at": "2026-11-28T20:51:34.909301+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223ec-e547-7dca-a9da-1b8b17af5276",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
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
      "updated_at": "2026-11-28T20:50:59.447655+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223ec-f306-7201-8c42-268344c26d25",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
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
      "updated_at": "2026-11-28T20:51:02.517185+00:00",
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
      "created_at": "2026-11-28T20:50:55.926031+00:00",
      "id": "01a223ec-df3f-75b9-9e23-a1ce9c32f609",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:55.926031+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:50:57.468989+00:00",
      "id": "01a223ec-e545-7414-ab19-20ff4f1db7da",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:50:57.468989+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:51:00.989445+00:00",
      "id": "01a223ec-f303-7e8b-8d36-5c50e693c8df",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
        "register": [
          {
            "code": "S07-B3",
            "id": "01a223ec-d951-7b4b-bbac-caf9af8dbe12",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "planned",
            "title": "A measured relevance baseline over 40 human-labelled queries"
          },
          {
            "code": "S07-B2",
            "id": "01a223ec-d3c7-7637-a1d6-0daaa925c54c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "Every mutation leaves an immutable revision with a Rust field-level compare"
          },
          {
            "code": "S07-B1",
            "id": "01a223ec-cd49-75d5-9ac5-40ad2b6828a6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "claimed",
            "title": "One governed_asset lifecycle replaces RM's 57 domain tables"
          },
          {
            "code": "S07-D3",
            "id": "01a223ec-c74b-7809-be78-01e45b1e91cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators"
          },
          {
            "code": "S07-D2",
            "id": "01a223ec-c0e6-7c71-b361-99c9bcb66af9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S04 projects every S07 action through the registry"
          },
          {
            "code": "S07-D1",
            "id": "01a223ec-bb3f-7afc-9ab9-f765ca468ad8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S03 keeps governed_asset, revision, catalogue_entry and trace_link"
          },
          {
            "code": "S07-A2",
            "id": "01a223ec-b533-70d6-bdcc-dde5870fdc69",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 and S04 keep the surfaces S07 reuses"
          },
          {
            "code": "S07-A1",
            "id": "01a223ec-b00b-7a80-a22d-97196c932d1b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 snapshot is the authoritative record for S07"
          },
          {
            "code": "S07-I2",
            "id": "01a223ec-aa31-701a-9103-a02e4efa150a",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "The plan \u00a710.3 open question still assumes outline and outline_node exist"
          },
          {
            "code": "S07-I1",
            "id": "01a223ec-a4a7-7780-98cf-d72afbe27352",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The snapshot carries no linked issue and no baseline row"
          },
          {
            "code": "S07-R3",
            "id": "01a223ec-9ebd-7130-bbc2-8bc86c794fad",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Both GIN indexes are dead if the trigram operators are not LEAKPROOF"
          },
          {
            "code": "S07-R2",
            "id": "01a223ec-9969-7b60-83b0-88592a3068e5",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The \u00a75.6 relevance targets have no measured eval numbers"
          },
          {
            "code": "S07-R1",
            "id": "01a223ec-9369-7350-b644-5e766bb38ab3",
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
            "id": "01a223ec-df3b-7697-aed0-ee0dd963747f",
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
      "taken_at": "2026-11-28T20:51:00.989445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
