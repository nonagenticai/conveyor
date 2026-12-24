---
document_id: "01a275ac-e5f5-73f9-a227-f384d0b3b613"
version: 1
title: "Project Baseline — Requirements, catalogues, revisions, quality scoring, search"
project: "S07"
unit: "artefact:S07:project-baseline:6bc677435c0a8f6e"
category: "project-baseline"
published_at: "2026-12-14T17:53:32.085009+00:00"
---

# Project Baseline — Requirements, catalogues, revisions, quality scoring, search

## Scope

The Scope section records the frozen `scope` baseline for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. The baseline row has id `01a223ec-df3f-75b9-9e23-a1ce9c32f609`, kind `scope`, created_at `2026-11-28T20:50:55.926031+00:00`, version 1, taken at `2026-11-28T20:50:55.926031+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), and its snapshot sets `frozen` to `true` and repeats the same project id `01a1d039-0d2c-7322-b2f9-4dd041153894`.

The frozen snapshot carries a register of 14 entries: 3 benefits [S07-B3 (planned), S07-B2 (claimed), S07-B1 (claimed)]; 3 dependencies [S07-D3 (open), S07-D2 (satisfied), S07-D1 (satisfied)]; 2 assumptions [S07-A2 (held), S07-A1 (held)]; 3 issues [S07-I2 (open), S07-I1 (open), U3-EXC-S07 (accepted)]; 3 risks [S07-R3 (open), S07-R2 (open), S07-R1 (open)]. The risk entries record: S07-R3 "Both GIN indexes are dead if the trigram operators are not LEAKPROOF" (status open, severity high, impact 4); S07-R2 "The §5.6 relevance targets have no measured eval numbers" (status open, severity medium, impact 3); S07-R1 "The plan §7 functional gate has no recorded run" (status open, severity high, impact 4). The issue entries record: S07-I2 "The plan §10.3 open question still assumes outline and outline_node exist" (status open, severity low); S07-I1 "The snapshot carries no linked issue and no baseline row" (status open, severity medium); U3-EXC-S07 "Out-of-sequence closure accepted as a retrospective exception (S07)" (status accepted, severity P0).

The work breakdown structure records 1 deliverable: `The requirements and search slice — one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake` (WBS id `01a223ec-df3b-7697-aed0-ee0dd963747f`, kind `deliverable`, position 1.0, status `open`, business_value 10, job_size 8, risk_reduction 10, time_criticality 8, parent_id null). Every register entry and WBS item is listed in the tables below, and the two source record blocks follow verbatim.

### Register snapshot

| Code | Kind | Status | Severity | Impact | Title | Record id |
|---|---|---|---|---|---|---|
| S07-B3 | benefit | planned | null | null | A measured relevance baseline over 40 human-labelled queries | 01a223ec-d951-7b4b-bbac-caf9af8dbe12 |
| S07-B2 | benefit | claimed | null | null | Every mutation leaves an immutable revision with a Rust field-level compare | 01a223ec-d3c7-7637-a1d6-0daaa925c54c |
| S07-B1 | benefit | claimed | null | null | One governed_asset lifecycle replaces RM's 57 domain tables | 01a223ec-cd49-75d5-9ac5-40ad2b6828a6 |
| S07-D3 | dependency | open | null | null | PostgreSQL 18 carries pg_trgm and the LEAKPROOF operators | 01a223ec-c74b-7809-be78-01e45b1e91cb |
| S07-D2 | dependency | satisfied | null | null | S04 projects every S07 action through the registry | 01a223ec-c0e6-7c71-b361-99c9bcb66af9 |
| S07-D1 | dependency | satisfied | null | null | S03 keeps governed_asset, revision, catalogue_entry and trace_link | 01a223ec-bb3f-7afc-9ab9-f765ca468ad8 |
| S07-A2 | assumption | held | null | null | S03 and S04 keep the surfaces S07 reuses | 01a223ec-b533-70d6-bdcc-dde5870fdc69 |
| S07-A1 | assumption | held | null | null | The 2026-11-24 snapshot is the authoritative record for S07 | 01a223ec-b00b-7a80-a22d-97196c932d1b |
| S07-I2 | issue | open | low | null | The plan §10.3 open question still assumes outline and outline_node exist | 01a223ec-aa31-701a-9103-a02e4efa150a |
| S07-I1 | issue | open | medium | null | The snapshot carries no linked issue and no baseline row | 01a223ec-a4a7-7780-98cf-d72afbe27352 |
| S07-R3 | risk | open | high | 4 | Both GIN indexes are dead if the trigram operators are not LEAKPROOF | 01a223ec-9ebd-7130-bbc2-8bc86c794fad |
| S07-R2 | risk | open | medium | 3 | The §5.6 relevance targets have no measured eval numbers | 01a223ec-9969-7b60-83b0-88592a3068e5 |
| S07-R1 | risk | open | high | 4 | The plan §7 functional gate has no recorded run | 01a223ec-9369-7350-b644-5e766bb38ab3 |
| U3-EXC-S07 | issue | accepted | P0 | null | Out-of-sequence closure accepted as a retrospective exception (S07) | 01a1fbad-2d6e-7c68-9968-af101d0acb0c |

### Work breakdown structure

| Position | Kind | Status | Title | Business value | Job size | Risk reduction | Time criticality | Parent id | WBS id |
|---|---|---|---|---|---|---|---|---|---|
| 1.0 | deliverable | open | The requirements and search slice — one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake | 10 | 8 | 10 | 8 | null | 01a223ec-df3b-7697-aed0-ee0dd963747f |

### Scope baseline record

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

### Project baselines snapshot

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

The Schedule section records the frozen `schedule` baseline for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. The baseline row has id `01a223ec-e545-7414-ab19-20ff4f1db7da`, kind `schedule`, created_at `2026-11-28T20:50:57.468989+00:00`, version 1, taken at `2026-11-28T20:50:57.468989+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot is the same frozen view with `frozen` set to `true` for project `01a1d039-0d2c-7322-b2f9-4dd041153894`.

The snapshot holds the 14-entry register with codes S07-B3, S07-B2, S07-B1, S07-D3, S07-D2, S07-D1, S07-A2, S07-A1, S07-I2, S07-I1, S07-R3, S07-R2, S07-R1, U3-EXC-S07, and the 1 work-breakdown deliverable at position 1.0 with status `open`: `The requirements and search slice — one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake` (WBS id `01a223ec-df3b-7697-aed0-ee0dd963747f`). The snapshot's schedule-related fields are the WBS position `1.0`, its status, and the recorded baseline timestamps; the baseline row records created_at `2026-11-28T20:50:57.468989+00:00` and taken_at `2026-11-28T20:50:57.468989+00:00`.

The schedule baseline was approved on gate `baseline` through approval `01a223ec-e547-7dca-a9da-1b8b17af5276` (kind `pm`, status `approved`, version 2, required_decisions 1, requested_by `01a1e607-17d9-77d3-98d3-a43a87c4633d`), created at `2026-11-28T20:50:57.468989+00:00` and last updated at `2026-11-28T20:50:59.447655+00:00`. The register status snapshot frozen with the schedule is: 3 benefits [S07-B3 (planned), S07-B2 (claimed), S07-B1 (claimed)]; 3 dependencies [S07-D3 (open), S07-D2 (satisfied), S07-D1 (satisfied)]; 2 assumptions [S07-A2 (held), S07-A1 (held)]; 3 issues [S07-I2 (open), S07-I1 (open), U3-EXC-S07 (accepted)]; 3 risks [S07-R3 (open), S07-R2 (open), S07-R1 (open)].

### Schedule baseline record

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

### Project baselines snapshot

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

The Cost section records the frozen `cost` baseline for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. The baseline row has id `01a223ec-f303-7e8b-8d36-5c50e693c8df`, kind `cost`, created_at `2026-11-28T20:51:00.989445+00:00`, version 1, taken at `2026-11-28T20:51:00.989445+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot is the same frozen view with `frozen` set to `true` for project `01a1d039-0d2c-7322-b2f9-4dd041153894`.

The frozen snapshot carries the 14-entry register and 1 deliverable. The quantitative figures recorded on the deliverable are business_value 10, job_size 8, risk_reduction 10 and time_criticality 8 for `The requirements and search slice — one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake` (WBS id `01a223ec-df3b-7697-aed0-ee0dd963747f`). The risk register records impact scores: S07-R3 impact 4; S07-R2 impact 3; S07-R1 impact 4. No budget amount, currency or actual-cost field appears in the frozen snapshot; the cost baseline is expressed through these recorded WBS and register fields together with the baseline row metadata.

The cost baseline was approved on gate `baseline` through approval `01a223ec-f306-7201-8c42-268344c26d25` (kind `pm`, status `approved`, version 2, required_decisions 1, requested_by `01a1e607-17d9-77d3-98d3-a43a87c4633d`), created at `2026-11-28T20:51:00.989445+00:00` and last updated at `2026-11-28T20:51:02.517185+00:00`. All 14 register entries remain as frozen: 3 benefits [S07-B3 (planned), S07-B2 (claimed), S07-B1 (claimed)]; 3 dependencies [S07-D3 (open), S07-D2 (satisfied), S07-D1 (satisfied)]; 2 assumptions [S07-A2 (held), S07-A1 (held)]; 3 issues [S07-I2 (open), S07-I1 (open), U3-EXC-S07 (accepted)]; 3 risks [S07-R3 (open), S07-R2 (open), S07-R1 (open)].

### Cost baseline record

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

### Project baselines snapshot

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

The Approval section records the 3 `pm` approvals on gate `baseline` for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. Each approval has status `approved`, required_decisions 1, gate_policy floor 1 with source `default`, approver_kind `human`, version 2, and `card_id`, `run_id` and `expires_at` recorded as null, null and null.

The scope approval `01a223ec-df41-7757-a97a-d4c574239efb` (description "Approve the scope baseline", baseline `01a223ec-df3f-75b9-9e23-a1ce9c32f609`) was created at `2026-11-28T20:50:55.926031+00:00` and updated at `2026-11-28T20:51:34.909301+00:00`. The schedule approval `01a223ec-e547-7dca-a9da-1b8b17af5276` (description "Approve the schedule baseline", baseline `01a223ec-e545-7414-ab19-20ff4f1db7da`) was created at `2026-11-28T20:50:57.468989+00:00` and updated at `2026-11-28T20:50:59.447655+00:00`. The cost approval `01a223ec-f306-7201-8c42-268344c26d25` (description "Approve the cost baseline", baseline `01a223ec-f303-7e8b-8d36-5c50e693c8df`) was created at `2026-11-28T20:51:00.989445+00:00` and updated at `2026-11-28T20:51:02.517185+00:00`. All three requests were raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`.

Each approval's created_at matches the created_at and taken_at of its baseline row, and each approval points to that row through `meta.baseline_id`: scope `01a223ec-df3f-75b9-9e23-a1ce9c32f609` (version 1), schedule `01a223ec-e545-7414-ab19-20ff4f1db7da` (version 1) and cost `01a223ec-f303-7e8b-8d36-5c50e693c8df` (version 1). The three baseline rows each record `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`). The frozen register carries 14 entries (3 benefits [S07-B3 (planned), S07-B2 (claimed), S07-B1 (claimed)]; 3 dependencies [S07-D3 (open), S07-D2 (satisfied), S07-D1 (satisfied)]; 2 assumptions [S07-A2 (held), S07-A1 (held)]; 3 issues [S07-I2 (open), S07-I1 (open), U3-EXC-S07 (accepted)]; 3 risks [S07-R3 (open), S07-R2 (open), S07-R1 (open)]) and 1 WBS deliverable. The approval table below gives every recorded field, followed by the two source record blocks.

### Approval records

| Approval id | Description | Baseline id | Baseline kind | Gate | Kind | Status | Version | Required decisions | Gate policy | Approver kind | Card id | Run id | Expires at | Requested by | Created at | Updated at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 01a223ec-df41-7757-a97a-d4c574239efb | Approve the scope baseline | 01a223ec-df3f-75b9-9e23-a1ce9c32f609 | scope | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:50:55.926031+00:00 | 2026-11-28T20:51:34.909301+00:00 |
| 01a223ec-e547-7dca-a9da-1b8b17af5276 | Approve the schedule baseline | 01a223ec-e545-7414-ab19-20ff4f1db7da | schedule | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:50:57.468989+00:00 | 2026-11-28T20:50:59.447655+00:00 |
| 01a223ec-f306-7201-8c42-268344c26d25 | Approve the cost baseline | 01a223ec-f303-7e8b-8d36-5c50e693c8df | cost | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T20:51:00.989445+00:00 | 2026-11-28T20:51:02.517185+00:00 |

### Approvals record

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

### Project baselines snapshot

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
