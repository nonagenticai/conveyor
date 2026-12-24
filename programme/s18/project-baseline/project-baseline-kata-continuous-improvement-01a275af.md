---
document_id: "01a275af-5ef1-741b-b1cd-f0e6a581ac69"
version: 1
title: "Project Baseline — Kata continuous improvement"
project: "S18"
unit: "artefact:S18:project-baseline:2fce521ecad71765"
category: "project-baseline"
published_at: "2026-12-14T17:58:44.695854+00:00"
---

# Project Baseline — Kata continuous improvement

## Scope

This document records the project baseline for the unit identified by the natural key artefact:S18:project-baseline:2fce521ecad71765, covering Kata continuous improvement. The scope baseline is row 01a22b25-9deb-7769-9cb3-a544a1631b5e (kind scope, version 1, project 01a1d039-0d30-7f95-9d93-30eaabfec6da), taken at 2026-11-30T06:30:14.637845+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The snapshot is frozen: true, with project_id 01a1d039-0d30-7f95-9d93-30eaabfec6da, 17 register entries (3 benefits, 3 dependencies, 4 assumptions, 3 issues and 4 risks) and 1 WBS deliverable. The WBS entry is "The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface" (01a22b25-9cdd-76c8-897b-4c7ea4bb209e, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 6 and job_size 13. The register frozen in this scope baseline is grouped by kind as follows. Benefits (3): S18-B3 (open): A regression is flagged with its controls, and the revert stays a recorded decision; S18-B2 (open): The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline; S18-B1 (open): A candidate is accepted or refused on an exact paired test, not on a raw rate delta. Dependencies (3): S18-D3 (open): Issue #12 carries the live kata proof and is open at the snapshot; S18-D2 (open): S18 unblocks the kata procedure's use of the trend and S12's screen 14; S18-D1 (open): S18 depends on S13, S15 and S17. Assumptions (4): S18-A4 (held): A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair; S18-A3 (held): S13 and S15 exist, and a missing or unready binding is refused before the first case; S18-A2 (held): S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states; S18-A1 (held): The 2026-11-28 tranche-9 snapshot is the authoritative record for S18. Issues (3): S18-I3 (open, severity P1): The project sits in tranche 9, whose authorisation is not a content pack's to give; S18-I2 (open, severity P1): The two declared outputs were unpublished and the project had no WBS node; S18-I1 (open, severity P1): The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot. Risks (4): S18-R4 (open, severity high, impact 4): A run without a pinned subject version measures nothing comparable; S18-R3 (open, severity high, impact 4): A small win is noise: two byte-identical baseline runs differ by four instances; S18-R2 (open, severity medium, impact 3): The improvement job becomes a second state machine and holds a run; S18-R1 (open, severity high, impact 4): A run that is not comparable is averaged into the trend and reads as signal. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22b25-9deb-7769-9cb3-a544a1631b5e; schedule baseline 01a22b25-ae78-7c7d-a8ac-2e87d29202a4; cost baseline 01a22b25-d1d1-7dae-b8e9-ce769b18972e.

### Register

| Code | Kind | Status | Severity | Impact | Title |
| --- | --- | --- | --- | --- | --- |
| S18-B3 | benefit | open | null | null | A regression is flagged with its controls, and the revert stays a recorded decision |
| S18-B2 | benefit | open | null | null | The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline |
| S18-B1 | benefit | open | null | null | A candidate is accepted or refused on an exact paired test, not on a raw rate delta |
| S18-D3 | dependency | open | null | null | Issue #12 carries the live kata proof and is open at the snapshot |
| S18-D2 | dependency | open | null | null | S18 unblocks the kata procedure's use of the trend and S12's screen 14 |
| S18-D1 | dependency | open | null | null | S18 depends on S13, S15 and S17 |
| S18-A4 | assumption | held | null | null | A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair |
| S18-A3 | assumption | held | null | null | S13 and S15 exist, and a missing or unready binding is refused before the first case |
| S18-A2 | assumption | held | null | null | S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states |
| S18-A1 | assumption | held | null | null | The 2026-11-28 tranche-9 snapshot is the authoritative record for S18 |
| S18-I3 | issue | open | P1 | null | The project sits in tranche 9, whose authorisation is not a content pack's to give |
| S18-I2 | issue | open | P1 | null | The two declared outputs were unpublished and the project had no WBS node |
| S18-I1 | issue | open | P1 | null | The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot |
| S18-R4 | risk | open | high | 4 | A run without a pinned subject version measures nothing comparable |
| S18-R3 | risk | open | high | 4 | A small win is noise: two byte-identical baseline runs differ by four instances |
| S18-R2 | risk | open | medium | 3 | The improvement job becomes a second state machine and holds a run |
| S18-R1 | risk | open | high | 4 | A run that is not comparable is averaged into the trend and reads as signal |

### Work breakdown structure

| Id | Kind | Title | Status | Position | Job size | Business value | Risk reduction | Time criticality | Parent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b25-9cdd-76c8-897b-4c7ea4bb209e | deliverable | The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface | open | 1.0 | 13 | 9 | 9 | 6 | null |

### Scope baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "kind": "scope",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:14.637845+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

### All project baseline rows

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "kind": "scope",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:14.637845+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:18.994145+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
      "kind": "cost",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:28.060386+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

This document records the schedule baseline for the unit identified by the natural key artefact:S18:project-baseline:2fce521ecad71765, covering Kata continuous improvement. The schedule baseline for this project is row 01a22b25-ae78-7c7d-a8ac-2e87d29202a4 (kind schedule, version 1, project 01a1d039-0d30-7f95-9d93-30eaabfec6da), taken at 2026-11-30T06:30:18.994145+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The frozen snapshot (frozen: true) carries the same 17 register entries (3 benefits, 3 dependencies, 4 assumptions, 3 issues and 4 risks) and the same 1 WBS deliverable: "The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface" (01a22b25-9cdd-76c8-897b-4c7ea4bb209e, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 6 and job_size 13. The schedule record therefore fixes that deliverable and the 17 register assessments as the scheduling baseline for the project, with every entry recorded against its code and identifier in the baseline records below. The register frozen at this schedule baseline is: Benefits (3): S18-B3 (open): A regression is flagged with its controls, and the revert stays a recorded decision; S18-B2 (open): The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline; S18-B1 (open): A candidate is accepted or refused on an exact paired test, not on a raw rate delta. Dependencies (3): S18-D3 (open): Issue #12 carries the live kata proof and is open at the snapshot; S18-D2 (open): S18 unblocks the kata procedure's use of the trend and S12's screen 14; S18-D1 (open): S18 depends on S13, S15 and S17. Assumptions (4): S18-A4 (held): A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair; S18-A3 (held): S13 and S15 exist, and a missing or unready binding is refused before the first case; S18-A2 (held): S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states; S18-A1 (held): The 2026-11-28 tranche-9 snapshot is the authoritative record for S18. Issues (3): S18-I3 (open, severity P1): The project sits in tranche 9, whose authorisation is not a content pack's to give; S18-I2 (open, severity P1): The two declared outputs were unpublished and the project had no WBS node; S18-I1 (open, severity P1): The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot. Risks (4): S18-R4 (open, severity high, impact 4): A run without a pinned subject version measures nothing comparable; S18-R3 (open, severity high, impact 4): A small win is noise: two byte-identical baseline runs differ by four instances; S18-R2 (open, severity medium, impact 3): The improvement job becomes a second state machine and holds a run; S18-R1 (open, severity high, impact 4): A run that is not comparable is averaged into the trend and reads as signal. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22b25-9deb-7769-9cb3-a544a1631b5e; schedule baseline 01a22b25-ae78-7c7d-a8ac-2e87d29202a4; cost baseline 01a22b25-d1d1-7dae-b8e9-ce769b18972e.

### Schedule baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:18.994145+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

### All project baseline rows

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "kind": "scope",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:14.637845+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:18.994145+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
      "kind": "cost",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:28.060386+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

This document records the cost baseline for the unit identified by the natural key artefact:S18:project-baseline:2fce521ecad71765, covering Kata continuous improvement. The cost baseline for this project is row 01a22b25-d1d1-7dae-b8e9-ce769b18972e (kind cost, version 1, project 01a1d039-0d30-7f95-9d93-30eaabfec6da), taken at 2026-11-30T06:30:28.060386+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. Its frozen snapshot (frozen: true) holds the same 17 register entries (3 benefits, 3 dependencies, 4 assumptions, 3 issues and 4 risks) and the same 1 WBS deliverable: "The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface" (01a22b25-9cdd-76c8-897b-4c7ea4bb209e, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 6 and job_size 13. Those scoring fields and the 17 register entries are the values frozen in this cost baseline snapshot. The register frozen at this cost baseline is: Benefits (3): S18-B3 (open): A regression is flagged with its controls, and the revert stays a recorded decision; S18-B2 (open): The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline; S18-B1 (open): A candidate is accepted or refused on an exact paired test, not on a raw rate delta. Dependencies (3): S18-D3 (open): Issue #12 carries the live kata proof and is open at the snapshot; S18-D2 (open): S18 unblocks the kata procedure's use of the trend and S12's screen 14; S18-D1 (open): S18 depends on S13, S15 and S17. Assumptions (4): S18-A4 (held): A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair; S18-A3 (held): S13 and S15 exist, and a missing or unready binding is refused before the first case; S18-A2 (held): S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states; S18-A1 (held): The 2026-11-28 tranche-9 snapshot is the authoritative record for S18. Issues (3): S18-I3 (open, severity P1): The project sits in tranche 9, whose authorisation is not a content pack's to give; S18-I2 (open, severity P1): The two declared outputs were unpublished and the project had no WBS node; S18-I1 (open, severity P1): The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot. Risks (4): S18-R4 (open, severity high, impact 4): A run without a pinned subject version measures nothing comparable; S18-R3 (open, severity high, impact 4): A small win is noise: two byte-identical baseline runs differ by four instances; S18-R2 (open, severity medium, impact 3): The improvement job becomes a second state machine and holds a run; S18-R1 (open, severity high, impact 4): A run that is not comparable is averaged into the trend and reads as signal. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22b25-9deb-7769-9cb3-a544a1631b5e; schedule baseline 01a22b25-ae78-7c7d-a8ac-2e87d29202a4; cost baseline 01a22b25-d1d1-7dae-b8e9-ce769b18972e.

### Cost baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
      "kind": "cost",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:28.060386+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

### All project baseline rows

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "kind": "scope",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:14.637845+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:18.994145+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
      "kind": "cost",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:28.060386+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

This document records the project baseline for the unit identified by the natural key artefact:S18:project-baseline:2fce521ecad71765, covering Kata continuous improvement. The approval section holds 3 gate approval records from work.json#/approvals: row 01a22b25-9e97-7748-be5c-c21d4678897a (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the scope baseline" for baseline 01a22b25-9deb-7769-9cb3-a544a1631b5e, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T06:30:14.637845+00:00, updated 2026-11-30T06:31:31.723155+00:00; row 01a22b25-af17-7693-beb0-c88f8b3aee3a (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the schedule baseline" for baseline 01a22b25-ae78-7c7d-a8ac-2e87d29202a4, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T06:30:18.994145+00:00, updated 2026-11-30T06:30:23.215242+00:00; row 01a22b25-d26c-7713-b361-5bc1b3ee5ccc (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the cost baseline" for baseline 01a22b25-d1d1-7dae-b8e9-ce769b18972e, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-30T06:30:28.060386+00:00, updated 2026-11-30T06:30:32.135699+00:00. All three gates are recorded with gate baseline, kind pm, status approved, required_decisions 1, approver_kind human and policy floor 1 from source default; each approval targets the matching baseline row recorded in this document (scope, schedule and cost baseline identifiers are preserved in the approval table and gate records below). The accompanying all-project-baseline block repeats the 3 frozen baseline rows these approvals cover: scope baseline 01a22b25-9deb-7769-9cb3-a544a1631b5e; schedule baseline 01a22b25-ae78-7c7d-a8ac-2e87d29202a4; cost baseline 01a22b25-d1d1-7dae-b8e9-ce769b18972e.

### Approval records

| Id | Gate | Kind | Description | Baseline id | Status | Required decisions | Version | Approver kind | Policy floor | Policy source | Requested by | Card id | Expires at | Run id | Created at | Updated at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22b25-9e97-7748-be5c-c21d4678897a | baseline | pm | Approve the scope baseline | 01a22b25-9deb-7769-9cb3-a544a1631b5e | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-30T06:30:14.637845+00:00 | 2026-11-30T06:31:31.723155+00:00 |
| 01a22b25-af17-7693-beb0-c88f8b3aee3a | baseline | pm | Approve the schedule baseline | 01a22b25-ae78-7c7d-a8ac-2e87d29202a4 | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-30T06:30:18.994145+00:00 | 2026-11-30T06:30:23.215242+00:00 |
| 01a22b25-d26c-7713-b361-5bc1b3ee5ccc | baseline | pm | Approve the cost baseline | 01a22b25-d1d1-7dae-b8e9-ce769b18972e | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-30T06:30:28.060386+00:00 | 2026-11-30T06:30:32.135699+00:00 |

### Approval gate records

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b25-9e97-7748-be5c-c21d4678897a",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:31:31.723155+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b25-af17-7693-beb0-c88f8b3aee3a",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:30:23.215242+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b25-d26c-7713-b361-5bc1b3ee5ccc",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:30:32.135699+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

### All project baseline rows

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "id": "01a22b25-9deb-7769-9cb3-a544a1631b5e",
      "kind": "scope",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:14.637845+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:18.994145+00:00",
      "id": "01a22b25-ae78-7c7d-a8ac-2e87d29202a4",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:18.994145+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:30:28.060386+00:00",
      "id": "01a22b25-d1d1-7dae-b8e9-ce769b18972e",
      "kind": "cost",
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
        "register": [
          {
            "code": "S18-B3",
            "id": "01a22b25-8d42-7a8f-afb7-ae0fa5599563",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A regression is flagged with its controls, and the revert stays a recorded decision"
          },
          {
            "code": "S18-B2",
            "id": "01a22b25-7cba-71b1-9338-c918c477b398",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument and the loop cannot drift apart: one action surface, one statistic, one baseline"
          },
          {
            "code": "S18-B1",
            "id": "01a22b25-6e29-729a-a228-1a66c579660d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A candidate is accepted or refused on an exact paired test, not on a raw rate delta"
          },
          {
            "code": "S18-D3",
            "id": "01a22b25-5f39-7499-96b1-d1a15aa37344",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Issue #12 carries the live kata proof and is open at the snapshot"
          },
          {
            "code": "S18-D2",
            "id": "01a22b25-5004-7cbf-a28e-85822a5e3634",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 unblocks the kata procedure's use of the trend and S12's screen 14"
          },
          {
            "code": "S18-D1",
            "id": "01a22b25-3e25-7c0c-84a2-c167f9ed938a",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S18 depends on S13, S15 and S17"
          },
          {
            "code": "S18-A4",
            "id": "01a22b25-2f97-7434-8cbb-491bc8c29fe6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A comparison is genuinely paired: same instances, suite hashes, grader and prompt/oracle pair"
          },
          {
            "code": "S18-A3",
            "id": "01a22b25-2086-79f2-8908-df1a71dcd8b5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S13 and S15 exist, and a missing or unready binding is refused before the first case"
          },
          {
            "code": "S18-A2",
            "id": "01a22b25-1234-77ef-84db-2880f4ba69ed",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S17 supplies the run, the compare, the promote, the arms and the reaper as the plan's starting state states"
          },
          {
            "code": "S18-A1",
            "id": "01a22b25-0173-735b-a851-5738c1017320",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S18"
          },
          {
            "code": "S18-I3",
            "id": "01a22b24-f240-793a-b891-8489fb2b062c",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The project sits in tranche 9, whose authorisation is not a content pack's to give"
          },
          {
            "code": "S18-I2",
            "id": "01a22b24-e2fd-7ea8-bfd5-efdb06b1d0b2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S18-I1",
            "id": "01a22b24-d13a-7617-a66d-801aac53c727",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, SoAW, artefact set, registers, contract, WBS or Phase-G review at the snapshot"
          },
          {
            "code": "S18-R4",
            "id": "01a22b24-c271-7210-b1ca-d793613807b0",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run without a pinned subject version measures nothing comparable"
          },
          {
            "code": "S18-R3",
            "id": "01a22b24-b368-7394-95bf-1be1f469f887",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A small win is noise: two byte-identical baseline runs differ by four instances"
          },
          {
            "code": "S18-R2",
            "id": "01a22b24-a428-7851-a82a-6f8524d70504",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The improvement job becomes a second state machine and holds a run"
          },
          {
            "code": "S18-R1",
            "id": "01a22b24-91f6-7647-8b27-06d26d4c869d",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A run that is not comparable is averaged into the trend and reads as signal"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
            "job_size": 13,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 6,
            "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface"
          }
        ]
      },
      "taken_at": "2026-11-30T06:30:28.060386+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Links

The record aggregates its three frozen baseline rows and three gate approval records under the natural key artefact:S18:project-baseline:2fce521ecad71765 in unit artefact:S18:project-baseline:2fce521ecad71765, category project-baseline. Its source records are msp.json#/project_baselines for the scope, schedule and cost baselines and work.json#/approvals for the baseline gate cards, where the scope, schedule and cost baseline rows carry kinds scope, schedule and cost respectively and each approval card carries gate baseline and kind pm with status approved. The content type is text/markdown with recorded size 108766 bytes and sha256 2fce521ecad71765a7947af928b7e97da40ce6e3e147a5c4f190040ab50f5123. The owning project identifier is 01a1d039-0d30-7f95-9d93-30eaabfec6da, and the baseline versions recorded in this document are version 1 for the scope, schedule and cost rows and version 2 for each of the three approval gate cards.
