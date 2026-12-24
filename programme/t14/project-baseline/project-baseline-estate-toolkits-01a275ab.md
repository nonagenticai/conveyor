---
document_id: "01a275ab-6597-70e7-8411-2624c28180cd"
version: 1
title: "Project Baseline — Estate toolkits"
project: "T14"
unit: "artefact:T14:project-baseline:551e1d82627e2261"
category: "project-baseline"
published_at: "2026-12-14T17:51:55.170902+00:00"
---

# Project Baseline — Estate toolkits

## Scope

The Scope section records the frozen `scope` baseline for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`. The baseline row has id `01a223a0-5853-792f-9e03-8f713960a806`, kind `scope`, created_at `2026-11-28T19:27:20.049095+00:00`, version 1, taken at `2026-11-28T19:27:20.049095+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), and its snapshot sets `frozen` to `true` and repeats the same project id `01a1d039-0d37-7896-adfb-fa7bd2279dfd`.

The frozen snapshot carries a register of 13 entries: 3 benefits [T14-B3 (baselined), T14-B2 (baselined), T14-B1 (baselined)]; 2 dependencies [T14-D2 (satisfied), T14-D1 (satisfied)]; 2 assumptions [T14-A2 (open), T14-A1 (open)]; 4 issues [T14-I3 (open), T14-I2 (open), T14-I1 (open), U3-EXC-T14 (accepted)]; 2 risks [T14-R2 (open), T14-R1 (open)]. The risk entries record: T14-R2 "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute" (status open, severity high, impact 4); T14-R1 "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran" (status open, severity high, impact 4). The issue entries record: T14-I3 "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan" (status open, severity medium); T14-I2 "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)" (status open, severity medium); T14-I1 "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)" (status open, severity high); U3-EXC-T14 "Out-of-sequence closure accepted as a retrospective exception (T14)" (status accepted, severity P0).

The work breakdown structure records 1 deliverable: `The estate-toolkit import wave — live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts` (WBS id `01a223a0-5762-74b2-954c-348dd6a88cd4`, kind `deliverable`, position 1.0, status `open`, business_value 10, job_size 8, risk_reduction 10, time_criticality 9, parent_id null). Every register entry and WBS item is listed in the tables below, and the two source record blocks follow verbatim.

### Register snapshot

| Code | Kind | Status | Severity | Impact | Title | Record id |
|---|---|---|---|---|---|---|
| T14-B3 | benefit | baselined | null | null | An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate | 01a223a0-46e3-798b-a124-878226068ed7 |
| T14-B2 | benefit | baselined | null | null | Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published | 01a223a0-36f0-75dd-9ccb-30bb348cf1c8 |
| T14-B1 | benefit | baselined | null | null | Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path | 01a223a0-2811-747d-a6fc-45bf5f4ae932 |
| T14-D2 | dependency | satisfied | null | null | P0 supplies the standing delegation and the accepted exception under which this retrospective runs | 01a223a0-18c3-7c06-bee6-4208c5248253 |
| T14-D1 | dependency | satisfied | null | null | T13 supplies the tool family, the broker, the effect classes and the credential profiles | 01a223a0-0a6b-7731-98cd-2abd7788b27b |
| T14-A2 | assumption | open | null | null | The level consistent stands without a waiver because the record shows no refused gate | 01a2239f-fb69-7456-8a02-c66a4eb730cb |
| T14-A1 | assumption | open | null | null | The live closure review is the authoritative record for T14's outcome | 01a2239f-ebbf-73d5-bc7a-aefaf55afb34 |
| T14-I3 | issue | open | medium | null | The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan | 01a2239f-dcbe-788f-99d8-ddd7f7de04e8 |
| T14-I2 | issue | open | medium | null | Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed) | 01a2239f-cd8d-7b93-ad82-76b935133687 |
| T14-I1 | issue | open | high | null | The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run) | 01a2239f-be57-7e47-b0b2-d4bce80a4175 |
| T14-R2 | risk | open | high | 4 | scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute | 01a2239f-ae8b-7a31-8a3a-8dea7acaaeae |
| T14-R1 | risk | open | high | 4 | The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran | 01a2239f-9fc2-7385-a870-b8df1b8af0e6 |
| U3-EXC-T14 | issue | accepted | P0 | null | Out-of-sequence closure accepted as a retrospective exception (T14) | 01a1fbad-8c5f-7086-b569-28e8f0cf6fac |

### Work breakdown structure

| Position | Kind | Status | Title | Business value | Job size | Risk reduction | Time criticality | Parent id | WBS id |
|---|---|---|---|---|---|---|---|---|---|
| 1.0 | deliverable | open | The estate-toolkit import wave — live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts | 10 | 8 | 10 | 9 | null | 01a223a0-5762-74b2-954c-348dd6a88cd4 |

### Scope baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "id": "01a223a0-5853-792f-9e03-8f713960a806",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:20.049095+00:00",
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
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "id": "01a223a0-5853-792f-9e03-8f713960a806",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:20.049095+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:24.322786+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "id": "01a223a0-8cd6-7108-b049-668ff077798f",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:33.602276+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The Schedule section records the frozen `schedule` baseline for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`. The baseline row has id `01a223a0-6888-7c42-8f5e-8ccd2e1214c2`, kind `schedule`, created_at `2026-11-28T19:27:24.322786+00:00`, version 1, taken at `2026-11-28T19:27:24.322786+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot is the same frozen view with `frozen` set to `true` for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`.

The snapshot holds the 13-entry register with codes T14-B3, T14-B2, T14-B1, T14-D2, T14-D1, T14-A2, T14-A1, T14-I3, T14-I2, T14-I1, T14-R2, T14-R1, U3-EXC-T14, and the 1 work-breakdown deliverable at position 1.0 with status `open`: `The estate-toolkit import wave — live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts` (WBS id `01a223a0-5762-74b2-954c-348dd6a88cd4`). The snapshot's schedule-related fields are the WBS position `1.0`, its status, and the recorded baseline timestamps; the baseline row records created_at `2026-11-28T19:27:24.322786+00:00` and taken_at `2026-11-28T19:27:24.322786+00:00`.

The schedule baseline was approved on gate `baseline` through approval `01a223a0-692b-723d-add6-4818073f383b` (kind `pm`, status `approved`, version 2, required_decisions 1, requested_by `01a1e607-17d9-77d3-98d3-a43a87c4633d`), created at `2026-11-28T19:27:24.322786+00:00` and last updated at `2026-11-28T19:27:28.54829+00:00`. The register status snapshot frozen with the schedule is: 3 benefits [T14-B3 (baselined), T14-B2 (baselined), T14-B1 (baselined)]; 2 dependencies [T14-D2 (satisfied), T14-D1 (satisfied)]; 2 assumptions [T14-A2 (open), T14-A1 (open)]; 4 issues [T14-I3 (open), T14-I2 (open), T14-I1 (open), U3-EXC-T14 (accepted)]; 2 risks [T14-R2 (open), T14-R1 (open)].

### Schedule baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:24.322786+00:00",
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
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "id": "01a223a0-5853-792f-9e03-8f713960a806",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:20.049095+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:24.322786+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "id": "01a223a0-8cd6-7108-b049-668ff077798f",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:33.602276+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The Cost section records the frozen `cost` baseline for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`. The baseline row has id `01a223a0-8cd6-7108-b049-668ff077798f`, kind `cost`, created_at `2026-11-28T19:27:33.602276+00:00`, version 1, taken at `2026-11-28T19:27:33.602276+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its snapshot is the same frozen view with `frozen` set to `true` for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`.

The frozen snapshot carries the 13-entry register and 1 deliverable. The quantitative figures recorded on the deliverable are business_value 10, job_size 8, risk_reduction 10 and time_criticality 9 for `The estate-toolkit import wave — live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts` (WBS id `01a223a0-5762-74b2-954c-348dd6a88cd4`). The risk register records impact scores: T14-R2 impact 4; T14-R1 impact 4. No budget amount, currency or actual-cost field appears in the frozen snapshot; the cost baseline is expressed through these recorded WBS and register fields together with the baseline row metadata.

The cost baseline was approved on gate `baseline` through approval `01a223a0-8d7b-79bf-a8e3-1a2336881779` (kind `pm`, status `approved`, version 2, required_decisions 1, requested_by `01a1e607-17d9-77d3-98d3-a43a87c4633d`), created at `2026-11-28T19:27:33.602276+00:00` and last updated at `2026-11-28T19:27:37.707863+00:00`. All 13 register entries remain as frozen: 3 benefits [T14-B3 (baselined), T14-B2 (baselined), T14-B1 (baselined)]; 2 dependencies [T14-D2 (satisfied), T14-D1 (satisfied)]; 2 assumptions [T14-A2 (open), T14-A1 (open)]; 4 issues [T14-I3 (open), T14-I2 (open), T14-I1 (open), U3-EXC-T14 (accepted)]; 2 risks [T14-R2 (open), T14-R1 (open)].

### Cost baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "id": "01a223a0-8cd6-7108-b049-668ff077798f",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:33.602276+00:00",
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
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "id": "01a223a0-5853-792f-9e03-8f713960a806",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:20.049095+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:24.322786+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "id": "01a223a0-8cd6-7108-b049-668ff077798f",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:33.602276+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The Approval section records the 3 `pm` approvals on gate `baseline` for project `01a1d039-0d37-7896-adfb-fa7bd2279dfd`. Each approval has status `approved`, required_decisions 1, gate_policy floor 1 with source `default`, approver_kind `human`, version 2, and `card_id`, `run_id` and `expires_at` recorded as null, null and null.

The scope approval `01a223a0-58f0-75e2-8b39-0957114a63d1` (description "Approve the scope baseline", baseline `01a223a0-5853-792f-9e03-8f713960a806`) was created at `2026-11-28T19:27:20.049095+00:00` and updated at `2026-11-28T19:28:33.691395+00:00`. The schedule approval `01a223a0-692b-723d-add6-4818073f383b` (description "Approve the schedule baseline", baseline `01a223a0-6888-7c42-8f5e-8ccd2e1214c2`) was created at `2026-11-28T19:27:24.322786+00:00` and updated at `2026-11-28T19:27:28.54829+00:00`. The cost approval `01a223a0-8d7b-79bf-a8e3-1a2336881779` (description "Approve the cost baseline", baseline `01a223a0-8cd6-7108-b049-668ff077798f`) was created at `2026-11-28T19:27:33.602276+00:00` and updated at `2026-11-28T19:27:37.707863+00:00`. All three requests were raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`.

Each approval's created_at matches the created_at and taken_at of its baseline row, and each approval points to that row through `meta.baseline_id`: scope `01a223a0-5853-792f-9e03-8f713960a806` (version 1), schedule `01a223a0-6888-7c42-8f5e-8ccd2e1214c2` (version 1) and cost `01a223a0-8cd6-7108-b049-668ff077798f` (version 1). The three baseline rows each record `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`). The frozen register carries 13 entries (3 benefits [T14-B3 (baselined), T14-B2 (baselined), T14-B1 (baselined)]; 2 dependencies [T14-D2 (satisfied), T14-D1 (satisfied)]; 2 assumptions [T14-A2 (open), T14-A1 (open)]; 4 issues [T14-I3 (open), T14-I2 (open), T14-I1 (open), U3-EXC-T14 (accepted)]; 2 risks [T14-R2 (open), T14-R1 (open)]) and 1 WBS deliverable. The approval table below gives every recorded field, followed by the two source record blocks.

### Approval records

| Approval id | Description | Baseline id | Baseline kind | Gate | Kind | Status | Version | Required decisions | Gate policy | Approver kind | Card id | Run id | Expires at | Requested by | Created at | Updated at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 01a223a0-58f0-75e2-8b39-0957114a63d1 | Approve the scope baseline | 01a223a0-5853-792f-9e03-8f713960a806 | scope | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T19:27:20.049095+00:00 | 2026-11-28T19:28:33.691395+00:00 |
| 01a223a0-692b-723d-add6-4818073f383b | Approve the schedule baseline | 01a223a0-6888-7c42-8f5e-8ccd2e1214c2 | schedule | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T19:27:24.322786+00:00 | 2026-11-28T19:27:28.54829+00:00 |
| 01a223a0-8d7b-79bf-a8e3-1a2336881779 | Approve the cost baseline | 01a223a0-8cd6-7108-b049-668ff077798f | cost | baseline | pm | approved | 2 | 1 | floor 1, source default | human | null | null | null | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-28T19:27:33.602276+00:00 | 2026-11-28T19:27:37.707863+00:00 |

### Approvals record

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223a0-58f0-75e2-8b39-0957114a63d1",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223a0-5853-792f-9e03-8f713960a806",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T19:28:33.691395+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223a0-692b-723d-add6-4818073f383b",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T19:27:28.54829+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223a0-8d7b-79bf-a8e3-1a2336881779",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223a0-8cd6-7108-b049-668ff077798f",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T19:27:37.707863+00:00",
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
      "created_at": "2026-11-28T19:27:20.049095+00:00",
      "id": "01a223a0-5853-792f-9e03-8f713960a806",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:20.049095+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:24.322786+00:00",
      "id": "01a223a0-6888-7c42-8f5e-8ccd2e1214c2",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:24.322786+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T19:27:33.602276+00:00",
      "id": "01a223a0-8cd6-7108-b049-668ff077798f",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a223a0-46e3-798b-a124-878226068ed7",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a223a0-36f0-75dd-9ccb-30bb348cf1c8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a223a0-2811-747d-a6fc-45bf5f4ae932",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a223a0-18c3-7c06-bee6-4208c5248253",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a223a0-0a6b-7731-98cd-2abd7788b27b",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a2239f-fb69-7456-8a02-c66a4eb730cb",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a2239f-ebbf-73d5-bc7a-aefaf55afb34",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a2239f-dcbe-788f-99d8-ddd7f7de04e8",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a2239f-cd8d-7b93-ad82-76b935133687",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a2239f-be57-7e47-b0b2-d4bce80a4175",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a2239f-ae8b-7a31-8a3a-8dea7acaaeae",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a2239f-9fc2-7385-a870-b8df1b8af0e6",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no gate receipt, so the built status was unproven until the live gate ran"
          },
          {
            "code": "U3-EXC-T14",
            "id": "01a1fbad-8c5f-7086-b569-28e8f0cf6fac",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T14)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223a0-5762-74b2-954c-348dd6a88cd4",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 9,
            "title": "The estate-toolkit import wave \u2014 live services as governed toolkits, with probe, live-call, scale, zero-use and outage receipts"
          }
        ]
      },
      "taken_at": "2026-11-28T19:27:33.602276+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
