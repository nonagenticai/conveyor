# Project Baseline — Processes, steps and SOPs — executable documentation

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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:22.310817+00:00",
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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:22.310817+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:23.917225+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:27.289032+00:00",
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
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:23.917225+00:00",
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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:22.310817+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:23.917225+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:27.289032+00:00",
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
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:27.289032+00:00",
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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:22.310817+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:23.917225+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:27.289032+00:00",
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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2286d-ec89-73cd-b7a9-26c31f2ef529",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:51:25.064949+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2286d-f2ca-7c4c-8c1d-8f4c2426773b",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:50:25.473507+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2286d-fff5-792b-80a3-feb34b4827a2",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T17:50:28.837462+00:00",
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
      "created_at": "2026-11-29T17:50:22.310817+00:00",
      "id": "01a2286d-ec82-7b8b-b2ce-6598ae401c54",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:22.310817+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:23.917225+00:00",
      "id": "01a2286d-f2c3-7a42-a404-a1b67dbda898",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:23.917225+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T17:50:27.289032+00:00",
      "id": "01a2286d-ffee-71f6-88cb-cfbc3c3ee350",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
        "register": [
          {
            "code": "S11-B4",
            "id": "01a2286d-e612-7ebb-ab1a-648cbe075343",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A tenant authors its own process without a deploy"
          },
          {
            "code": "S11-B3",
            "id": "01a2286d-dfe6-72c4-8c30-0805b946dc6a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A step is judged against a published SOP, not prose"
          },
          {
            "code": "S11-B2",
            "id": "01a2286d-d9b9-78db-aff6-38ee7fb75707",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every attempt is an immutable, inspectable row"
          },
          {
            "code": "S11-B1",
            "id": "01a2286d-d36f-7b38-94f8-72418c102ad2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The 280 card-type by list flows become vocabulary data plus a few processes"
          },
          {
            "code": "S11-D3",
            "id": "01a2286d-cc8f-7a48-9c67-3be56e082d27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 fills the executor-scoping arm and S16 changes the built publish action"
          },
          {
            "code": "S11-D2",
            "id": "01a2286d-c679-7d9d-bb4e-485e3926f564",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S11 blocks S12's read models and S13's sub-process engine"
          },
          {
            "code": "S11-D1",
            "id": "01a2286d-bffe-73c6-8922-2dab1bbce7cb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S11 depends on S03, S04, S06 and S07"
          },
          {
            "code": "S11-A4",
            "id": "01a2286d-b985-78cb-9e85-ff07fba5f122",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Publish is the only path that creates an executable version"
          },
          {
            "code": "S11-A3",
            "id": "01a2286d-b151-7079-9b41-a2c2c3ebafd7",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A run step is only ever written by the executor"
          },
          {
            "code": "S11-A2",
            "id": "01a2286d-aa9f-708a-a304-d921498bf7b0",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The S06 approval state machine is the only gate machine for a process step"
          },
          {
            "code": "S11-A1",
            "id": "01a2286d-a405-759d-b329-73ae7faf4fd8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S11"
          },
          {
            "code": "S11-I3",
            "id": "01a2286d-9d77-7f0e-805b-d3072f225e51",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The pre-rework receipt carried a P0 unauthorised-tranche package from the pre-authorisation snapshot"
          },
          {
            "code": "S11-I2",
            "id": "01a2286d-96a6-7b41-b795-448165e68d60",
            "impact": null,
            "kind": "issue",
            "severity": "low",
            "status": "open",
            "title": "Plan and tree disagree on two names a reader would run"
          },
          {
            "code": "S11-I1",
            "id": "01a2286d-8efe-7862-8466-5e76e0509f6c",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The project was closed with no lifecycle set and its receipt is red"
          },
          {
            "code": "S11-R3",
            "id": "01a2286d-8827-7113-860a-115e7357b117",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The executor-scoping seam is unresolved until S15"
          },
          {
            "code": "S11-R2",
            "id": "01a2286d-8199-710c-b3d6-f499f683c3a3",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The procedure seed is zero by decision, so no default process or SOP exists"
          },
          {
            "code": "S11-R1",
            "id": "01a2286d-7a39-7b7f-a6e7-39b22da02ff2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The plan's \u00a77 two-process gate is the live acceptance and is not executed by this pack"
          },
          {
            "code": "U3-EXC-S11",
            "id": "01a1fbae-4a7e-71d1-991e-7828e73163cb",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S11)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2286d-ec76-7a48-8d93-036454d9df3c",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 7,
            "title": "Executable documentation \u2014 a published process of steps, a versioned SOP per step, and an immutable run trace"
          }
        ]
      },
      "taken_at": "2026-11-29T17:50:27.289032+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
