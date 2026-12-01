# Project Baseline — Estate toolkits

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
