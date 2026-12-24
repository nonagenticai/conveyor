---
document_id: "01a275af-9db8-7177-9c50-df6e97b610c6"
version: 1
title: "Project Baseline — UI build-out"
project: "S12"
unit: "artefact:S12:project-baseline:60896d8d46a7b23b"
category: "project-baseline"
published_at: "2026-12-14T17:59:22.404853+00:00"
---

# Project Baseline — UI build-out

## Scope

Project Baseline — UI build-out freezes the scope of project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab`. The scope baseline is record 01a22b5b-765b-7d30-9769-5f53d16ca02a (kind `scope`, version 1), taken at 2026-11-30T07:29:03.256885+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a1d039-0d2e-7585-8cb4-ab197d2e6dab. Its snapshot is sealed (`frozen`: true) and contains 15 register entries (3 benefits, 3 dependencies, 3 assumptions, 3 issues, 3 risks) plus 1 WBS deliverable. The deliverable is "The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary" at position 1.0 with status `open`. The same sealed snapshot is carried by the scope, schedule and cost baseline records (01a22b5b-765b-7d30-9769-5f53d16ca02a, 01a22b5b-841d-72cf-9916-e47ab1cd0c1a, 01a22b5b-a1d2-7ecc-b107-f2f1846640e6); the tables below list every register entry and the deliverable attributes.

### Register entries

| Code | Kind | Status | Severity | Impact | Title | ID |
| --- | --- | --- | --- | --- | --- | --- |
| S12-B3 | benefit | open |  |  | One app, one cutover | 01a22b5b-687d-738a-8d50-c75ac6e773a1 |
| S12-B2 | benefit | open |  |  | The delivery is predictable | 01a22b5b-5ccc-7034-9f59-211128f8cc92 |
| S12-B1 | benefit | open |  |  | Decisions are visible where they are taken | 01a22b5b-5131-7432-8e1f-56eb5fe54789 |
| S12-D3 | dependency | open |  |  | The tranche authorisation is the review's | 01a22b5b-4585-7dc3-a23c-f47a6a681f1b |
| S12-D2 | dependency | open |  |  | S17 supplies the benchmark view | 01a22b5b-38e1-7e99-93be-e65665b8e2a0 |
| S12-D1 | dependency | open |  |  | S18 supplies the improvement view | 01a22b5b-2c80-7846-bb01-67888ae43549 |
| S12-A3 | assumption | open |  |  | The gate gap is a test gap, not a product gap | 01a22b5b-2028-7908-b575-ac591a83991a |
| S12-A2 | assumption | open |  |  | The record's closed status is a derived status | 01a22b5b-13fa-73cd-acde-269049f36473 |
| S12-A1 | assumption | open |  |  | The declaring slices' read models are stable | 01a22b5b-072b-75bb-a914-1048aee06768 |
| S12-I3 | issue | open |  |  | The row was closed with no published closure review and no declared outputs | 01a22b5a-fab0-77c8-ba06-f2125deed9df |
| S12-I2 | issue | open |  |  | Eight specs missed one state; screen 16 lacked a dedicated spec | 01a22b5a-edd0-7d96-af9d-77453f4e3c9d |
| S12-I1 | issue | open |  |  | The gate's state half was repaired by #965 | 01a22b5a-e1dd-70fe-907f-aad6b01123e8 |
| S12-R3 | risk | open |  | 5 | A mocked suite green-lights a broken screen | 01a22b5a-d5a2-79d6-aeeb-80182c89fc27 |
| S12-R2 | risk | open |  | 5 | A screen becomes a second store | 01a22b5a-c96d-7691-9b6e-4ff9662d7bb7 |
| S12-R1 | risk | open |  | 4 | A screen loses a state and still passes its suite | 01a22b5a-bdb6-7976-b527-3716523fdac9 |

### WBS deliverable

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b5b-751a-7aac-93cb-3687396cbb08 | deliverable | The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary | open | 1.0 |  | 8 | 8 | 6 | 7 |

### Scope baseline record and section source records

Primary scope baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:03.256885+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:03.256885+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:06.950197+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:14.575045+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule perspective of project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` is frozen in the schedule baseline. The schedule baseline is record 01a22b5b-841d-72cf-9916-e47ab1cd0c1a (kind `schedule`, version 1), taken at 2026-11-30T07:29:06.950197+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a1d039-0d2e-7585-8cb4-ab197d2e6dab. The sealed snapshot carries the same 15 register entries and the one WBS deliverable as the scope baseline. The deliverable "The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary" is `open` with job size 8, time criticality 7, business value 8 and risk reduction 6, positioned at 1.0 with no parent deliverable (`parent_id`: None). The snapshot records no separate start or finish dates; its only dated fact is the baseline timestamp 2026-11-30T07:29:06.950197+00:00. Dependencies, issues and risks that bear on scheduling are listed below.

- S12-D3 (dependency, status `open`, severity none, impact None): The tranche authorisation is the review's
- S12-D2 (dependency, status `open`, severity none, impact None): S17 supplies the benchmark view
- S12-D1 (dependency, status `open`, severity none, impact None): S18 supplies the improvement view
- S12-I3 (issue, status `open`, severity none, impact None): The row was closed with no published closure review and no declared outputs
- S12-I2 (issue, status `open`, severity none, impact None): Eight specs missed one state; screen 16 lacked a dedicated spec
- S12-I1 (issue, status `open`, severity none, impact None): The gate's state half was repaired by #965
- S12-R3 (risk, status `open`, severity none, impact 5): A mocked suite green-lights a broken screen
- S12-R2 (risk, status `open`, severity none, impact 5): A screen becomes a second store
- S12-R1 (risk, status `open`, severity none, impact 4): A screen loses a state and still passes its suite

### WBS scheduling attributes

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b5b-751a-7aac-93cb-3687396cbb08 | deliverable | The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary | open | 1.0 |  | 8 | 8 | 6 | 7 |

### Schedule baseline record and section source records

Primary schedule baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:06.950197+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:03.256885+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:06.950197+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:14.575045+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost perspective of project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` is frozen in the cost baseline. The cost baseline is record 01a22b5b-a1d2-7ecc-b107-f2f1846640e6 (kind `cost`, version 1), taken at 2026-11-30T07:29:14.575045+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The record belongs to project 01a1d039-0d2e-7585-8cb4-ab197d2e6dab. The sealed snapshot holds the same 15 register entries and one WBS deliverable. The estimation attributes on record for "The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary" are business value 8, job size 8, risk reduction 6 and time criticality 7. The snapshot contains no monetary cost lines or currency amounts; the numeric impact values on the register appear only on risks.

- S12-R3 (severity none, impact 5, status `open`): A mocked suite green-lights a broken screen
- S12-R2 (severity none, impact 5, status `open`): A screen becomes a second store
- S12-R1 (severity none, impact 4, status `open`): A screen loses a state and still passes its suite

### WBS estimation attributes

| ID | Kind | Title | Status | Position | Parent ID | Business value | Job size | Risk reduction | Time criticality |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b5b-751a-7aac-93cb-3687396cbb08 | deliverable | The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary | open | 1.0 |  | 8 | 8 | 6 | 7 |

### Cost baseline record and section source records

Primary cost baseline record (msp.json#/project_baselines, count 1)

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:14.575045+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:03.256885+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:06.950197+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:14.575045+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

Project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` carries 3 approval records from `work.json#/approvals`, one for each baseline kind. All three are `pm` records on the `baseline` gate with status `approved`, version 2 and required_decisions 1; their gate-policy floor is 1 with source `default` and approver_kind `human`. Each approval has a null card_id, expires_at and run_id, and links back to its baseline through meta.baseline_id. The corresponding baseline rows record conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) as approved_by. The records are:

- `Approve the scope baseline` — approval 01a22b5b-7748-7e60-96a9-90cc32d88171 on baseline 01a22b5b-765b-7d30-9769-5f53d16ca02a is `approved` at version 2, requested by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e at 2026-11-30T07:29:03.256885+00:00 and updated at 2026-11-30T07:30:32.469309+00:00 with required_decisions 1 and approver_kind `human`.
- `Approve the schedule baseline` — approval 01a22b5b-84f0-7b4d-86f1-425dc70c4144 on baseline 01a22b5b-841d-72cf-9916-e47ab1cd0c1a is `approved` at version 2, requested by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e at 2026-11-30T07:29:06.950197+00:00 and updated at 2026-11-30T07:29:10.418206+00:00 with required_decisions 1 and approver_kind `human`.
- `Approve the cost baseline` — approval 01a22b5b-a2a9-7262-9b59-e2dec3680353 on baseline 01a22b5b-a1d2-7ecc-b107-f2f1846640e6 is `approved` at version 2, requested by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e at 2026-11-30T07:29:14.575045+00:00 and updated at 2026-11-30T07:29:18.054014+00:00 with required_decisions 1 and approver_kind `human`.

### Approval records

| Approval ID | Description | Baseline ID | Gate | Kind | Status | Version | Required decisions | Approver kind | Gate policy | Requested by | Created at | Updated at | Card ID | Expires at | Run ID |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b5b-7748-7e60-96a9-90cc32d88171 | Approve the scope baseline | 01a22b5b-765b-7d30-9769-5f53d16ca02a | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-30T07:29:03.256885+00:00 | 2026-11-30T07:30:32.469309+00:00 |  |  |  |
| 01a22b5b-84f0-7b4d-86f1-425dc70c4144 | Approve the schedule baseline | 01a22b5b-841d-72cf-9916-e47ab1cd0c1a | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-30T07:29:06.950197+00:00 | 2026-11-30T07:29:10.418206+00:00 |  |  |  |
| 01a22b5b-a2a9-7262-9b59-e2dec3680353 | Approve the cost baseline | 01a22b5b-a1d2-7ecc-b107-f2f1846640e6 | baseline | pm | approved | 2 | 1 | human | floor 1, source default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-30T07:29:14.575045+00:00 | 2026-11-30T07:29:18.054014+00:00 |  |  |  |

### Approval and baseline section source records

Approval records (work.json#/approvals, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b5b-7748-7e60-96a9-90cc32d88171",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T07:30:32.469309+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b5b-84f0-7b4d-86f1-425dc70c4144",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T07:29:10.418206+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b5b-a2a9-7262-9b59-e2dec3680353",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T07:29:18.054014+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

All three project baseline records for this snapshot (msp.json#/project_baselines, count 3)

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "id": "01a22b5b-765b-7d30-9769-5f53d16ca02a",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:03.256885+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:06.950197+00:00",
      "id": "01a22b5b-841d-72cf-9916-e47ab1cd0c1a",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:06.950197+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T07:29:14.575045+00:00",
      "id": "01a22b5b-a1d2-7ecc-b107-f2f1846640e6",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
        "register": [
          {
            "code": "S12-B3",
            "id": "01a22b5b-687d-738a-8d50-c75ac6e773a1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One app, one cutover"
          },
          {
            "code": "S12-B2",
            "id": "01a22b5b-5ccc-7034-9f59-211128f8cc92",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The delivery is predictable"
          },
          {
            "code": "S12-B1",
            "id": "01a22b5b-5131-7432-8e1f-56eb5fe54789",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Decisions are visible where they are taken"
          },
          {
            "code": "S12-D3",
            "id": "01a22b5b-4585-7dc3-a23c-f47a6a681f1b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The tranche authorisation is the review's"
          },
          {
            "code": "S12-D2",
            "id": "01a22b5b-38e1-7e99-93be-e65665b8e2a0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S17 supplies the benchmark view"
          },
          {
            "code": "S12-D1",
            "id": "01a22b5b-2c80-7846-bb01-67888ae43549",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 supplies the improvement view"
          },
          {
            "code": "S12-A3",
            "id": "01a22b5b-2028-7908-b575-ac591a83991a",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The gate gap is a test gap, not a product gap"
          },
          {
            "code": "S12-A2",
            "id": "01a22b5b-13fa-73cd-acde-269049f36473",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The record's closed status is a derived status"
          },
          {
            "code": "S12-A1",
            "id": "01a22b5b-072b-75bb-a914-1048aee06768",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The declaring slices' read models are stable"
          },
          {
            "code": "S12-I3",
            "id": "01a22b5a-fab0-77c8-ba06-f2125deed9df",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row was closed with no published closure review and no declared outputs"
          },
          {
            "code": "S12-I2",
            "id": "01a22b5a-edd0-7d96-af9d-77453f4e3c9d",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "Eight specs missed one state; screen 16 lacked a dedicated spec"
          },
          {
            "code": "S12-I1",
            "id": "01a22b5a-e1dd-70fe-907f-aad6b01123e8",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The gate's state half was repaired by #965"
          },
          {
            "code": "S12-R3",
            "id": "01a22b5a-d5a2-79d6-aeeb-80182c89fc27",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A mocked suite green-lights a broken screen"
          },
          {
            "code": "S12-R2",
            "id": "01a22b5a-c96d-7691-9b6e-4ff9662d7bb7",
            "impact": 5,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen becomes a second store"
          },
          {
            "code": "S12-R1",
            "id": "01a22b5a-bdb6-7976-b527-3716523fdac9",
            "impact": 4,
            "kind": "risk",
            "severity": null,
            "status": "open",
            "title": "A screen loses a state and still passes its suite"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 7,
            "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary"
          }
        ]
      },
      "taken_at": "2026-11-30T07:29:14.575045+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
