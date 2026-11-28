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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.398811+00:00",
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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.398811+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "id": "01a22323-30f1-72d3-ad13-f638eab187d3",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.569924+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "id": "01a22323-3283-7f21-810d-182b45703b71",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.972324+00:00",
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
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "id": "01a22323-30f1-72d3-ad13-f638eab187d3",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.569924+00:00",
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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.398811+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "id": "01a22323-30f1-72d3-ad13-f638eab187d3",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.569924+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "id": "01a22323-3283-7f21-810d-182b45703b71",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.972324+00:00",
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
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "id": "01a22323-3283-7f21-810d-182b45703b71",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.972324+00:00",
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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.398811+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "id": "01a22323-30f1-72d3-ad13-f638eab187d3",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.569924+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "id": "01a22323-3283-7f21-810d-182b45703b71",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.972324+00:00",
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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22323-3051-7971-b791-267b6f703605",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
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
      "updated_at": "2026-11-28T17:10:48.006456+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22323-30f4-7e20-ba22-23d3755f0791",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22323-30f1-72d3-ad13-f638eab187d3",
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
      "updated_at": "2026-11-28T17:10:38.795842+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22323-3286-76cc-907f-3ea1276e64e2",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22323-3283-7f21-810d-182b45703b71",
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
      "updated_at": "2026-11-28T17:10:39.126209+00:00",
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
      "created_at": "2026-11-28T17:10:38.398811+00:00",
      "id": "01a22323-304e-75dc-8cf3-9da95fcb427b",
      "kind": "scope",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.398811+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.569924+00:00",
      "id": "01a22323-30f1-72d3-ad13-f638eab187d3",
      "kind": "schedule",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.569924+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T17:10:38.972324+00:00",
      "id": "01a22323-3283-7f21-810d-182b45703b71",
      "kind": "cost",
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
        "register": [
          {
            "code": "T14-B3",
            "id": "01a22323-2f96-72ce-9369-2e96ad9e6f95",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "An unused toolkit has a recorded exit path through the zero-use report and the provenance and retirement gate"
          },
          {
            "code": "T14-B2",
            "id": "01a22323-2ef4-7d52-8b4f-6ba8fd3597a8",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Publication requires a probe and one live call, so an unproven toolkit cannot be counted as published"
          },
          {
            "code": "T14-B1",
            "id": "01a22323-2e54-71fd-b660-f5e1003406df",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "baselined",
            "title": "Every estate tool is called through the broker and leaves one tool_call row, so no call escapes the governed path"
          },
          {
            "code": "T14-D2",
            "id": "01a22323-2d7f-7c15-9f22-c32422c16616",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "P0 supplies the standing delegation and the accepted exception under which this retrospective runs"
          },
          {
            "code": "T14-D1",
            "id": "01a22323-2ce7-7994-8423-740c05ba4edd",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "T13 supplies the tool family, the broker, the effect classes and the credential profiles"
          },
          {
            "code": "T14-A2",
            "id": "01a22323-2c4e-7084-83ca-48d8d1bc252e",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The level consistent stands without a waiver because the record shows no refused gate"
          },
          {
            "code": "T14-A1",
            "id": "01a22323-2b5f-7243-8bcb-7ae322650b33",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The live closure review is the authoritative record for T14's outcome"
          },
          {
            "code": "T14-I3",
            "id": "01a22323-2ac1-74cf-8141-a1506c115110",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan fragment docs/SPEC_V2.md#12 is status draft and there is no standalone T14 slice plan"
          },
          {
            "code": "T14-I2",
            "id": "01a22323-2a28-79e6-9a5d-536b4212fe95",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "Issue 561 (research and Lean toolkits) was open while the record claimed the slice built (now closed)"
          },
          {
            "code": "T14-I1",
            "id": "01a22323-2991-704d-8fa1-d30ccab0fb8b",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "The 2026-11-24 snapshot carried no probe or live-call receipt (resolved by the 2026-11-26 run)"
          },
          {
            "code": "T14-R2",
            "id": "01a22323-28f7-7d6e-a182-35156194e47f",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "scientific_processor could be left scaled up or scaled without a receipt, consuming scarce host compute"
          },
          {
            "code": "T14-R1",
            "id": "01a22323-285e-72f7-94a7-1a28870e276c",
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
            "id": "01a22323-3048-7443-a9ec-deb6f5453b5a",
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
      "taken_at": "2026-11-28T17:10:38.972324+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
