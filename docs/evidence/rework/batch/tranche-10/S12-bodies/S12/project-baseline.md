# Project Baseline — UI build-out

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
