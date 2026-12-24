---
document_id: "01a275ae-cbad-725c-83d5-cf23948d74e7"
version: 1
title: "Project Baseline — Capability, knowledge and memory"
project: "S15"
unit: "artefact:S15:project-baseline:8b243c154fa8f3bf"
category: "project-baseline"
published_at: "2026-12-14T17:57:39.064886+00:00"
---

# Project Baseline — Capability, knowledge and memory

This document is the frozen project baseline recorded for project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb` under the title "Project Baseline — Capability, knowledge and memory". The artefact has natural key `artefact:S15:project-baseline:8b243c154fa8f3bf`, unit `artefact:S15:project-baseline:8b243c154fa8f3bf`, category `project-baseline` and content type `text/markdown`. The baseline is made up of three version 1 baseline records — scope (`01a22912-5d90-7a53-b1e6-00b91a31bd70`), schedule (`01a22912-655b-7a20-83db-cc08e4cf69d2`) and cost (`01a22912-72b7-7b4e-b271-8f2d56fe08de`) — taken by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), accompanied by three `baseline` gate approvals from `work.json#/approvals`. Every baseline record carries the same frozen snapshot (`frozen: true`): a 17-entry register (4 benefit, 3 dependency, 4 assumption, 3 issue and 3 risk) and a work breakdown structure with 1 deliverable (`01a22912-5d78-79aa-8d9a-c5b2534a8544`).

## Scope

The scope baseline is record `01a22912-5d90-7a53-b1e6-00b91a31bd70`: kind `scope`, version `1`, project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`, taken at `2026-11-29T20:49:59.122576+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot fixes one work breakdown deliverable, `01a22912-5d78-79aa-8d9a-c5b2534a8544`, titled "A resolved capability — one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id", with kind `deliverable`, position 1.0, status `open`, parent_id null, business_value 10, job_size 13, risk_reduction 7 and time_criticality 8. The same frozen snapshot carries a 17-entry register made up of 4 benefit, 3 dependency, 4 assumption, 3 issue and 3 risk. The risks it records are: S15-R3 (Pack-bound retrieval and the run-transactional memory write are unproved; severity medium, impact 3, status open); S15-R2 (Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt; severity high, impact 4, status open); S15-R1 (Cross-source dedupe on prune can delete a document two cards share; severity high, impact 4, status open). The issues it records are: S15-I3 (The build record's grep exclusion was wrong and hid capability files; severity P2, status open); S15-I2 (A declared output was unpublished, so the pack surface and the record disagreed; severity P1, status open); S15-I1 (The record carried no charter, baseline, contract or Phase-G review; severity P1, status open). The complete register and work breakdown details are tabulated below, followed by the scope baseline source record exactly as returned from `msp.json#/project_baselines`.

**Baseline records**

| Kind | Record id | Version | Taken at | Taken by | Approved by | Project id |
|---|---|---|---|---|---|---|
| scope | 01a22912-5d90-7a53-b1e6-00b91a31bd70 | 1 | 2026-11-29T20:49:59.122576+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| schedule | 01a22912-655b-7a20-83db-cc08e4cf69d2 | 1 | 2026-11-29T20:50:01.137958+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| cost | 01a22912-72b7-7b4e-b271-8f2d56fe08de | 1 | 2026-11-29T20:50:04.573161+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |

**Frozen snapshot summary**

Snapshot `frozen` is `true` for project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`; `register` has 17 entries (4 benefit, 3 dependency, 4 assumption, 3 issue and 3 risk) and `wbs` has 1 deliverable.

**Work breakdown structure**

| Id | Kind | Title | Position | Status | business_value | job_size | risk_reduction | time_criticality | parent_id |
|---|---|---|---|---|---|---|---|---|---|
| 01a22912-5d78-79aa-8d9a-c5b2534a8544 | deliverable | A resolved capability — one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id | 1.0 | open | 10 | 13 | 7 | 8 | null |

**Register**

| Code | Kind | Status | Severity | Impact | Id | Title |
|---|---|---|---|---|---|---|
| S15-B4 | benefit | open | null | null | 01a22912-553c-741d-b96a-814d2b8f3df3 | Work-package memory outlives the card |
| S15-B3 | benefit | open | null | null | 01a22912-4e1e-72ec-9f2e-14ca3ea04593 | A cited passage is reproducible from a pinned pack |
| S15-B2 | benefit | open | null | null | 01a22912-4660-76cb-ab7f-b99c2e928fa8 | Readiness fails before the run rather than during it |
| S15-B1 | benefit | open | null | null | 01a22912-3f06-7c43-ae4d-da2167d556a9 | A capability is a record rather than a catalogue word |
| S15-D3 | dependency | open | null | null | 01a22912-3769-7915-90b8-109021ae3401 | S19-B's lease and S20's reserved migration number constrain the lane |
| S15-D2 | dependency | open | null | null | 01a22912-2e76-7fd1-8125-9ae3b0667936 | S16 supplies the prompt-audit provenance the binding cites |
| S15-D1 | dependency | open | null | null | 01a22912-26ac-71a5-8ebb-9a270543785a | S15 depends on S13, S10, S09 and S11 |
| S15-A4 | assumption | open | null | null | 01a22912-1f2d-7df0-abeb-b5500bd9d89e | Hot rows are the record and the digests are derived |
| S15-A3 | assumption | open | null | null | 01a22912-1818-7ff1-b505-9e1dade4f4fb | Strata is the only retrieval store and the conveyor owns only the binding |
| S15-A2 | assumption | open | null | null | 01a22912-107a-7564-bdfb-0aaa9a60b1f9 | A capability is tenant-scoped and versioned immutably |
| S15-A1 | assumption | open | null | null | 01a22912-09c6-72ae-99a6-6f9a2fb67731 | The 2026-11-28 rework snapshot is the authoritative record for S15 |
| S15-I3 | issue | open | P2 | null | 01a22912-01ff-7b5f-b318-145a8943da80 | The build record's grep exclusion was wrong and hid capability files |
| S15-I2 | issue | open | P1 | null | 01a22911-fa03-7321-b662-f2b6ccefbc78 | A declared output was unpublished, so the pack surface and the record disagreed |
| S15-I1 | issue | open | P1 | null | 01a22911-f266-7a8e-99e0-5b2f1976a8e5 | The record carried no charter, baseline, contract or Phase-G review |
| S15-R3 | risk | open | medium | 3 | 01a22911-eb58-7de3-9e93-6252ad391e21 | Pack-bound retrieval and the run-transactional memory write are unproved |
| S15-R2 | risk | open | high | 4 | 01a22911-e465-7299-9f7b-eed7b8137261 | Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt |
| S15-R1 | risk | open | high | 4 | 01a22911-de1c-7121-99c0-606e3b97dd5c | Cross-source dedupe on prune can delete a document two cards share |

**Scope baseline source record**

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:49:59.122576+00:00",
      "id": "01a22912-5d90-7a53-b1e6-00b91a31bd70",
      "kind": "scope",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:49:59.122576+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline is record `01a22912-655b-7a20-83db-cc08e4cf69d2`: kind `schedule`, version `1`, project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`, taken at `2026-11-29T20:50:01.137958+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). It was created at `2026-11-29T20:50:01.137958+00:00` and carries the same frozen snapshot as the scope baseline: `frozen` is `true`, the register has 17 entries (4 benefit, 3 dependency, 4 assumption, 3 issue and 3 risk) and the work breakdown structure has the single deliverable `01a22912-5d78-79aa-8d9a-c5b2534a8544` ("A resolved capability — one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id") with business_value 10, job_size 13, risk_reduction 7, time_criticality 8, position 1.0 and status `open`. The schedule baseline is approved through approval record `01a22912-6566-78a9-8e73-96adf912b85e` (gate `baseline`, status `approved`, version 2, description "Approve the schedule baseline"), requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and updated at `2026-11-29T20:50:02.842479+00:00` with required_decisions 1 and approver_kind `human`. Its source record is reproduced below from `msp.json#/project_baselines`.

**Schedule baseline record**

| Field | Value |
|---|---|
| kind | schedule |
| id | 01a22912-655b-7a20-83db-cc08e4cf69d2 |
| version | 1 |
| project_id | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| taken_at | 2026-11-29T20:50:01.137958+00:00 |
| created_at | 2026-11-29T20:50:01.137958+00:00 |
| taken_by | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) |
| approved_by | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) |

**Schedule approval record**

| Field | Value |
|---|---|
| id | 01a22912-6566-78a9-8e73-96adf912b85e |
| kind | pm |
| gate | baseline |
| status | approved |
| version | 2 |
| description | Approve the schedule baseline |
| baseline_id | 01a22912-655b-7a20-83db-cc08e4cf69d2 |
| approver_kind | human |
| gate_policy | floor 1, source default |
| requested_by | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e |
| required_decisions | 1 |
| project_id | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| created_at | 2026-11-29T20:50:01.137958+00:00 |
| updated_at | 2026-11-29T20:50:02.842479+00:00 |
| card_id | null |
| run_id | null |
| expires_at | null |

**Schedule baseline source record**

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:50:01.137958+00:00",
      "id": "01a22912-655b-7a20-83db-cc08e4cf69d2",
      "kind": "schedule",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:50:01.137958+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline is record `01a22912-72b7-7b4e-b271-8f2d56fe08de`: kind `cost`, version `1`, project `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`, taken at `2026-11-29T20:50:04.573161+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). It was created at `2026-11-29T20:50:04.573161+00:00` and, like the scope and schedule baselines, carries the same frozen snapshot: `frozen` is `true`, with a 17-entry register (4 benefit, 3 dependency, 4 assumption, 3 issue and 3 risk) and the single work breakdown deliverable `01a22912-5d78-79aa-8d9a-c5b2534a8544` ("A resolved capability — one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id") scored business_value 10, job_size 13, risk_reduction 7, time_criticality 8, position 1.0, status `open`. The cost baseline is approved through approval record `01a22912-72c3-7217-9423-b05225467663` (gate `baseline`, status `approved`, version 2, description "Approve the cost baseline"), requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` and updated at `2026-11-29T20:50:06.33046+00:00` with required_decisions 1 and approver_kind `human`. The cost source record is reproduced below from `msp.json#/project_baselines`.

**Cost baseline record**

| Field | Value |
|---|---|
| kind | cost |
| id | 01a22912-72b7-7b4e-b271-8f2d56fe08de |
| version | 1 |
| project_id | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| taken_at | 2026-11-29T20:50:04.573161+00:00 |
| created_at | 2026-11-29T20:50:04.573161+00:00 |
| taken_by | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) |
| approved_by | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) |

**Cost approval record**

| Field | Value |
|---|---|
| id | 01a22912-72c3-7217-9423-b05225467663 |
| kind | pm |
| gate | baseline |
| status | approved |
| version | 2 |
| description | Approve the cost baseline |
| baseline_id | 01a22912-72b7-7b4e-b271-8f2d56fe08de |
| approver_kind | human |
| gate_policy | floor 1, source default |
| requested_by | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e |
| required_decisions | 1 |
| project_id | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| created_at | 2026-11-29T20:50:04.573161+00:00 |
| updated_at | 2026-11-29T20:50:06.33046+00:00 |
| card_id | null |
| run_id | null |
| expires_at | null |

**Cost baseline source record**

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:50:04.573161+00:00",
      "id": "01a22912-72b7-7b4e-b271-8f2d56fe08de",
      "kind": "cost",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:50:04.573161+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The Approval section records the three `baseline` gate approvals returned from `work.json#/approvals`, one for each frozen baseline record: the scope approval is `01a22912-5d9b-75b5-b2ff-4f8574e038bf` (description "Approve the scope baseline", baseline_id `01a22912-5d90-7a53-b1e6-00b91a31bd70`), the schedule approval is `01a22912-6566-78a9-8e73-96adf912b85e` (description "Approve the schedule baseline", baseline_id `01a22912-655b-7a20-83db-cc08e4cf69d2`) and the cost approval is `01a22912-72c3-7217-9423-b05225467663` (description "Approve the cost baseline", baseline_id `01a22912-72b7-7b4e-b271-8f2d56fe08de`). Each approval row is kind `pm`, gate `baseline`, status `approved`, version 2, required_decisions 1, with approver_kind `human` and gate_policy floor 1, source `default`; each names project_id `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb`, requested_by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and has card_id, run_id and expires_at null. The approvals were created at `2026-11-29T20:49:59.122576+00:00`, `2026-11-29T20:50:01.137958+00:00` and `2026-11-29T20:50:04.573161+00:00`, and updated at `2026-11-29T20:50:56.686034+00:00`, `2026-11-29T20:50:02.842479+00:00` and `2026-11-29T20:50:06.33046+00:00` respectively. All three baseline rows name `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) as approved_by.

**Baseline approvals**

| Description | Approval id | Baseline id | Gate | Status | Version | required_decisions | requested_by | created_at | updated_at |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | 01a22912-5d9b-75b5-b2ff-4f8574e038bf | 01a22912-5d90-7a53-b1e6-00b91a31bd70 | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:49:59.122576+00:00 | 2026-11-29T20:50:56.686034+00:00 |
| Approve the schedule baseline | 01a22912-6566-78a9-8e73-96adf912b85e | 01a22912-655b-7a20-83db-cc08e4cf69d2 | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:50:01.137958+00:00 | 2026-11-29T20:50:02.842479+00:00 |
| Approve the cost baseline | 01a22912-72c3-7217-9423-b05225467663 | 01a22912-72b7-7b4e-b271-8f2d56fe08de | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T20:50:04.573161+00:00 | 2026-11-29T20:50:06.33046+00:00 |

**Approval records**

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T20:49:59.122576+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22912-5d9b-75b5-b2ff-4f8574e038bf",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22912-5d90-7a53-b1e6-00b91a31bd70",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:50:56.686034+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:50:01.137958+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22912-6566-78a9-8e73-96adf912b85e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22912-655b-7a20-83db-cc08e4cf69d2",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:50:02.842479+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:50:04.573161+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22912-72c3-7217-9423-b05225467663",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22912-72b7-7b4e-b271-8f2d56fe08de",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:50:06.33046+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

**Baseline records agreement**

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:49:59.122576+00:00",
      "id": "01a22912-5d90-7a53-b1e6-00b91a31bd70",
      "kind": "scope",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:49:59.122576+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:50:01.137958+00:00",
      "id": "01a22912-655b-7a20-83db-cc08e4cf69d2",
      "kind": "schedule",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:50:01.137958+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:50:04.573161+00:00",
      "id": "01a22912-72b7-7b4e-b271-8f2d56fe08de",
      "kind": "cost",
      "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2f-7ca0-9d3d-534ca7d673fb",
        "register": [
          {
            "code": "S15-B4",
            "id": "01a22912-553c-741d-b96a-814d2b8f3df3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Work-package memory outlives the card"
          },
          {
            "code": "S15-B3",
            "id": "01a22912-4e1e-72ec-9f2e-14ca3ea04593",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A cited passage is reproducible from a pinned pack"
          },
          {
            "code": "S15-B2",
            "id": "01a22912-4660-76cb-ab7f-b99c2e928fa8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Readiness fails before the run rather than during it"
          },
          {
            "code": "S15-B1",
            "id": "01a22912-3f06-7c43-ae4d-da2167d556a9",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A capability is a record rather than a catalogue word"
          },
          {
            "code": "S15-D3",
            "id": "01a22912-3769-7915-90b8-109021ae3401",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19-B's lease and S20's reserved migration number constrain the lane"
          },
          {
            "code": "S15-D2",
            "id": "01a22912-2e76-7fd1-8125-9ae3b0667936",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 supplies the prompt-audit provenance the binding cites"
          },
          {
            "code": "S15-D1",
            "id": "01a22912-26ac-71a5-8ebb-9a270543785a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S15 depends on S13, S10, S09 and S11"
          },
          {
            "code": "S15-A4",
            "id": "01a22912-1f2d-7df0-abeb-b5500bd9d89e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Hot rows are the record and the digests are derived"
          },
          {
            "code": "S15-A3",
            "id": "01a22912-1818-7ff1-b505-9e1dade4f4fb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Strata is the only retrieval store and the conveyor owns only the binding"
          },
          {
            "code": "S15-A2",
            "id": "01a22912-107a-7564-bdfb-0aaa9a60b1f9",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A capability is tenant-scoped and versioned immutably"
          },
          {
            "code": "S15-A1",
            "id": "01a22912-09c6-72ae-99a6-6f9a2fb67731",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S15"
          },
          {
            "code": "S15-I3",
            "id": "01a22912-01ff-7b5f-b318-145a8943da80",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "The build record's grep exclusion was wrong and hid capability files"
          },
          {
            "code": "S15-I2",
            "id": "01a22911-fa03-7321-b662-f2b6ccefbc78",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "A declared output was unpublished, so the pack surface and the record disagreed"
          },
          {
            "code": "S15-I1",
            "id": "01a22911-f266-7a8e-99e0-5b2f1976a8e5",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S15-R3",
            "id": "01a22911-eb58-7de3-9e93-6252ad391e21",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Pack-bound retrieval and the run-transactional memory write are unproved"
          },
          {
            "code": "S15-R2",
            "id": "01a22911-e465-7299-9f7b-eed7b8137261",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Seven actions of step 5 are still open, so the surface the gate names is partly unbuilt"
          },
          {
            "code": "S15-R1",
            "id": "01a22911-de1c-7121-99c0-606e3b97dd5c",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "Cross-source dedupe on prune can delete a document two cards share"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a22912-5d78-79aa-8d9a-c5b2534a8544",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 8,
            "title": "A resolved capability \u2014 one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id"
          }
        ]
      },
      "taken_at": "2026-11-29T20:50:04.573161+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Links

The baseline facts originate from two source queries carried in the live record: `msp.json#/project_baselines` for the scope, schedule and cost baseline rows and their frozen snapshot, and `work.json#/approvals` for the three `baseline` gate approval rows. The artefact is identified by natural key `artefact:S15:project-baseline:8b243c154fa8f3bf` and unit `artefact:S15:project-baseline:8b243c154fa8f3bf`; its category is `project-baseline`, its content type is `text/markdown`, and its recorded size in metadata is 102935 bytes with SHA-256 `8b243c154fa8f3bf2042c7da887706a1ec6e8100c26bcb510cfb66b5312a319d` and skeleton SHA-256 `867f2ff6871888a0419142381b8cf4e10506ee1da0017d3e5d6776613f6eb7db`. The three baseline record identifiers are `01a22912-5d90-7a53-b1e6-00b91a31bd70`, `01a22912-655b-7a20-83db-cc08e4cf69d2` and `01a22912-72b7-7b4e-b271-8f2d56fe08de`.
