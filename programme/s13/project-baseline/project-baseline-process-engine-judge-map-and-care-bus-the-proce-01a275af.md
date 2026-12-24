---
document_id: "01a275af-2ef1-77eb-b4bb-12bec6a5fd49"
version: 1
title: "Project Baseline — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "artefact:S13:project-baseline:a5f75f517e96a601"
category: "project-baseline"
published_at: "2026-12-14T17:58:26.414791+00:00"
---

# Project Baseline — Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Scope

The scope baseline for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` (unit `artefact:S13:project-baseline:a5f75f517e96a601`, natural key `artefact:S13:project-baseline:a5f75f517e96a601`) is recorded in `msp.json#/project_baselines` as row `01a22939-076b-7062-820c-eed3fd4e89dc` of kind `scope`, version 1. It was taken at 2026-11-29T21:32:12.998533+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot sets `frozen: true` for the same project_id and holds an 18-entry register together with 1 WBS deliverable. The register comprises 4 benefits (`S13-B4`, `S13-B3`, `S13-B2`, `S13-B1`), 4 dependencies (`S13-D4`, `S13-D3`, `S13-D2`, `S13-D1`), 4 assumptions (`S13-A4`, `S13-A3`, `S13-A2`, `S13-A1`), 3 issues (`S13-I3`, `S13-I2`, `S13-I1`) and 3 risks (`S13-R3`, `S13-R2`, `S13-R1`). The register titles are: benefits `S13-B4` “The coach works under the same card's live root”; `S13-B3` “A Redis loss loses no outcome”; `S13-B2` “Step acceptance becomes auditable”; `S13-B1` “The process model replaces the n8n graph as the executor”; dependencies `S13-D4` “The reusable workflow catalogue is the one build item with no dependency to wait on”; `S13-D3` “S19's eval_runs carries the eval inspection”; `S13-D2` “S12 owns screens 7 and 22”; `S13-D1` “S13 depends on S03, S04, S11 and S15”; assumptions `S13-A4` “The judge's confidence margin is the signal, not the boolean label”; `S13-A3` “The 280 processes are a default catalogue, not a fixed system set”; `S13-A2` “Postgres remains the record and Redis is only a nudge”; `S13-A1` “The 2026-11-28 rework snapshot is the authoritative record for S13”. The scope of the single WBS deliverable `01a22939-075b-7bb2-8b22-730b744bc4eb` is “The process executor, judge, run tree and care-bus — the process is the executor and the workflow engine stays the tool-sequence engine”, with kind `deliverable`, status `open`, position 1.0, parent_id None, business_value 9, risk_reduction 9, time_criticality 7 and job_size 13. The scope baseline row identifier is cited by the baseline approval as `01a22939-076b-7062-820c-eed3fd4e89dc`. The source row and the complete three-baseline context (scope, schedule and cost) are reproduced verbatim below.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "id": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:12.998533+00:00",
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
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "id": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:12.998533+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "id": "01a22939-0f65-7159-ac94-9187d35bb231",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:15.03148+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:18.666829+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` is row `01a22939-0f65-7159-ac94-9187d35bb231` of kind `schedule`, version 1, taken at 2026-11-29T21:32:15.03148+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). It is the second of the three frozen baselines recorded in `msp.json#/project_baselines`: scope row `01a22939-076b-7062-820c-eed3fd4e89dc` was taken at 2026-11-29T21:32:12.998533+00:00, schedule row `01a22939-0f65-7159-ac94-9187d35bb231` at 2026-11-29T21:32:15.03148+00:00, and cost row `01a22939-1d8e-7ee1-af34-ffabd8f6eb31` at 2026-11-29T21:32:18.666829+00:00. Each snapshot sets `frozen: true` and carries the same 18 register entries and the single WBS deliverable `01a22939-075b-7bb2-8b22-730b744bc4eb` at position 1.0 with status `open`, time_criticality 7 and job_size 13. No dated task list, milestone or calendar entry is recorded in the snapshot; the schedule dimension is carried by the WBS time_criticality and job_size estimates, the open status of deliverable “The process executor, judge, run tree and care-bus — the process is the executor and the workflow engine stays the tool-sequence engine”, and the ordering and timestamps of the scope, schedule and cost snapshots. The baseline gate is approved for the schedule row by `01a22939-0f72-70fd-891f-76005ab30808` (updated 2026-11-29T21:32:16.747077+00:00). The schedule row and the three-baseline context are reproduced below.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "id": "01a22939-0f65-7159-ac94-9187d35bb231",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:15.03148+00:00",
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
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "id": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:12.998533+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "id": "01a22939-0f65-7159-ac94-9187d35bb231",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:15.03148+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:18.666829+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` is row `01a22939-1d8e-7ee1-af34-ffabd8f6eb31` of kind `cost`, version 1, taken at 2026-11-29T21:32:18.666829+00:00 by georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot is the same frozen 18-entry register and single WBS deliverable `01a22939-075b-7bb2-8b22-730b744bc4eb` recorded under scope and schedule, with `frozen: true` for project_id `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e`. The snapshot contains no currency, budget or monetary amount field; the cost-side figures carried by the record are the WBS estimates on deliverable “The process executor, judge, run tree and care-bus — the process is the executor and the workflow engine stays the tool-sequence engine”: business_value 9, risk_reduction 9, time_criticality 7 and job_size 13, status `open`. The exposure scored in the register's risk entries is `S13-R3` (impact 3, severity medium, status open); `S13-R2` (impact 2, severity medium, status open); `S13-R1` (impact 3, severity high, status open), and its open issue entries are `S13-I3` (severity P2, status open, “The judge's live call and the map's live-status source remain open questions”); `S13-I2` (severity P1, status open, “v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built”); `S13-I1` (severity P1, status open, “The record closed the project without a closure review or the lifecycle set”). The cost baseline row is approved by approval `01a22939-1d99-7523-86aa-7684b06722eb` (updated 2026-11-29T21:32:20.604644+00:00). The cost row and the three-baseline context follow verbatim.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:18.666829+00:00",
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
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "id": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:12.998533+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "id": "01a22939-0f65-7159-ac94-9187d35bb231",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:15.03148+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:18.666829+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The approval record for project `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` in `work.json#/approvals` contains 3 approval rows, one for each of the scope, schedule and cost baselines. All are recorded with gate `baseline`, status `approved` and required_decisions 1. Scope: approval `01a22939-0773-7cdb-8815-4cffee9416e1` (gate `baseline`, kind `pm`, status `approved`, required_decisions 1, version 2, description “Approve the scope baseline”, baseline_id `01a22939-076b-7062-820c-eed3fd4e89dc`, requested_by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created_at 2026-11-29T21:32:12.998533+00:00, updated_at 2026-11-29T21:33:17.466173+00:00, approver_kind `human`, gate_policy floor 1 source `default`). Schedule: approval `01a22939-0f72-70fd-891f-76005ab30808` (gate `baseline`, kind `pm`, status `approved`, required_decisions 1, version 2, description “Approve the schedule baseline”, baseline_id `01a22939-0f65-7159-ac94-9187d35bb231`, requested_by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created_at 2026-11-29T21:32:15.03148+00:00, updated_at 2026-11-29T21:32:16.747077+00:00, approver_kind `human`, gate_policy floor 1 source `default`). Cost: approval `01a22939-1d99-7523-86aa-7684b06722eb` (gate `baseline`, kind `pm`, status `approved`, required_decisions 1, version 2, description “Approve the cost baseline”, baseline_id `01a22939-1d8e-7ee1-af34-ffabd8f6eb31`, requested_by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, created_at 2026-11-29T21:32:18.666829+00:00, updated_at 2026-11-29T21:32:20.604644+00:00, approver_kind `human`, gate_policy floor 1 source `default`). Every row has card_id null, run_id null and expires_at null, is requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and names approver_kind `human` with gate_policy floor 1 from `default`. The three corresponding baseline rows in `msp.json#/project_baselines` record approved_by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) at version 1. The approval rows and the full three-baseline context are reproduced verbatim below.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22939-0773-7cdb-8815-4cffee9416e1",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22939-076b-7062-820c-eed3fd4e89dc",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:33:17.466173+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22939-0f72-70fd-891f-76005ab30808",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22939-0f65-7159-ac94-9187d35bb231",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:32:16.747077+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22939-1d99-7523-86aa-7684b06722eb",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:32:20.604644+00:00",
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
      "created_at": "2026-11-29T21:32:12.998533+00:00",
      "id": "01a22939-076b-7062-820c-eed3fd4e89dc",
      "kind": "scope",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:12.998533+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:15.03148+00:00",
      "id": "01a22939-0f65-7159-ac94-9187d35bb231",
      "kind": "schedule",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:15.03148+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:32:18.666829+00:00",
      "id": "01a22939-1d8e-7ee1-af34-ffabd8f6eb31",
      "kind": "cost",
      "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e",
        "register": [
          {
            "code": "S13-B4",
            "id": "01a22939-008c-7945-a1f7-a6adc2540cd6",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The coach works under the same card's live root"
          },
          {
            "code": "S13-B3",
            "id": "01a22938-f9d9-7102-9084-871eefd66dd7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A Redis loss loses no outcome"
          },
          {
            "code": "S13-B2",
            "id": "01a22938-f36e-7593-a6c2-3b06249f5fe2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Step acceptance becomes auditable"
          },
          {
            "code": "S13-B1",
            "id": "01a22938-eb6b-7098-a992-3c42c4f46ddc",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The process model replaces the n8n graph as the executor"
          },
          {
            "code": "S13-D4",
            "id": "01a22938-e45a-7b8d-bf9a-dbfc64d9c9fb",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The reusable workflow catalogue is the one build item with no dependency to wait on"
          },
          {
            "code": "S13-D3",
            "id": "01a22938-ddc6-7bea-a624-80a64fc8d2fe",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19's eval_runs carries the eval inspection"
          },
          {
            "code": "S13-D2",
            "id": "01a22938-d6f6-7c9a-9aca-8cc0d20b5666",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 owns screens 7 and 22"
          },
          {
            "code": "S13-D1",
            "id": "01a22938-d031-77f2-9ad7-5ace21d3fea6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 depends on S03, S04, S11 and S15"
          },
          {
            "code": "S13-A4",
            "id": "01a22938-c90c-7514-96d7-98c7600793a3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge's confidence margin is the signal, not the boolean label"
          },
          {
            "code": "S13-A3",
            "id": "01a22938-c1a8-7d0c-8ab5-c475006fbddf",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 280 processes are a default catalogue, not a fixed system set"
          },
          {
            "code": "S13-A2",
            "id": "01a22938-ba80-782c-9c1d-7f0cbc93d7ef",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "Postgres remains the record and Redis is only a nudge"
          },
          {
            "code": "S13-A1",
            "id": "01a22938-b280-761a-b934-a1e62da5a3c8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S13"
          },
          {
            "code": "S13-I3",
            "id": "01a22938-aa87-7369-8a06-f72b43a52de5",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The judge's live call and the map's live-status source remain open questions"
          },
          {
            "code": "S13-I2",
            "id": "01a22938-a25c-7908-beaa-e3fda35ca06a",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "v1-s13-1: the reusable workflow catalogue is unshipped while the slice is marked built"
          },
          {
            "code": "S13-I1",
            "id": "01a22938-9b08-7f02-895e-f5edd03e74da",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record closed the project without a closure review or the lifecycle set"
          },
          {
            "code": "S13-R3",
            "id": "01a22938-9380-7a49-bf8a-e440175919ee",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The laya request shape is unpinned until the first live call"
          },
          {
            "code": "S13-R2",
            "id": "01a22938-8d03-72bf-8b6f-0ecce502751e",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The bus delivery proof is CI-only in this environment, so a local green cannot carry it"
          },
          {
            "code": "S13-R1",
            "id": "01a22938-85a4-75c6-a431-0217c4a6a434",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22939-075b-7bb2-8b22-730b744bc4eb",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "The process executor, judge, run tree and care-bus \u2014 the process is the executor and the workflow engine stays the tool-sequence engine"
          }
        ]
      },
      "taken_at": "2026-11-29T21:32:18.666829+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Links

The baseline is recorded under `msp.json#/project_baselines` as scope `01a22939-076b-7062-820c-eed3fd4e89dc`, schedule `01a22939-0f65-7159-ac94-9187d35bb231` and cost `01a22939-1d8e-7ee1-af34-ffabd8f6eb31`, with its three approvals in `work.json#/approvals` as `01a22939-0773-7cdb-8815-4cffee9416e1`, `01a22939-0f72-70fd-891f-76005ab30808` and `01a22939-1d99-7523-86aa-7684b06722eb`. The single WBS deliverable is `01a22939-075b-7bb2-8b22-730b744bc4eb` and the artefact unit is `artefact:S13:project-baseline:a5f75f517e96a601` (natural key `artefact:S13:project-baseline:a5f75f517e96a601`). The register codes referenced are `S13-B4`, `S13-B3`, `S13-B2`, `S13-B1`, `S13-D4`, `S13-D3`, `S13-D2`, `S13-D1`, `S13-A4`, `S13-A3`, `S13-A2`, `S13-A1`, `S13-I3`, `S13-I2`, `S13-I1`, `S13-R3`, `S13-R2`, `S13-R1`. Dependency statuses recorded are `S13-D4` open; `S13-D3` open; `S13-D2` open; `S13-D1` open.
