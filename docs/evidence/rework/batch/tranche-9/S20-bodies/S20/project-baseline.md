# Project Baseline — Eval hillclimb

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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "id": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "kind": "scope",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:26.788681+00:00",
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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "id": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "kind": "scope",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:26.788681+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:31.190817+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
      "kind": "cost",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:40.116683+00:00",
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
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:31.190817+00:00",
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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "id": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "kind": "scope",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:26.788681+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:31.190817+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
      "kind": "cost",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:40.116683+00:00",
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
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
      "kind": "cost",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:40.116683+00:00",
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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "id": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "kind": "scope",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:26.788681+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:31.190817+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
      "kind": "cost",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:40.116683+00:00",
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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b2f-e020-76fe-a2b1-1279248bbbaa",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b2f-df80-715d-b913-f8736d10eec0",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:42:50.021828+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b2f-f0ca-743d-bf26-48d899bbfe70",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:41:35.361879+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b30-13a7-7240-90da-12a89512f705",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:41:44.423912+00:00",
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
      "created_at": "2026-11-30T06:41:26.788681+00:00",
      "id": "01a22b2f-df80-715d-b913-f8736d10eec0",
      "kind": "scope",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:26.788681+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:31.190817+00:00",
      "id": "01a22b2f-f02b-7083-9937-46847b5ced8a",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:31.190817+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:41:40.116683+00:00",
      "id": "01a22b30-130b-72ce-ac07-81e5073f9db3",
      "kind": "cost",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
        "register": [
          {
            "code": "S20-B4",
            "id": "01a22b2f-ce7f-7ba3-824c-f66d42876088",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One McNemar implementation, so a published number cannot diverge"
          },
          {
            "code": "S20-B3",
            "id": "01a22b2f-bf59-7d19-926f-90a755b5dc79",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost search reuses the same rounds and comparison, with its gates registered first"
          },
          {
            "code": "S20-B2",
            "id": "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Failures are classified by cause before more content is ground"
          },
          {
            "code": "S20-B1",
            "id": "01a22b2f-a067-7449-b2d2-ce762e314e03",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A hillclimb ends on a held-out verdict, not on a claim"
          },
          {
            "code": "S20-D3",
            "id": "01a22b2f-904a-7301-b5e6-9e78203c2f27",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 consumes screen 21's declared read model; the UI is out of S20"
          },
          {
            "code": "S20-D2",
            "id": "01a22b2f-8063-7ee5-af88-cca30e391eb9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 calls S17's exact McNemar rather than porting it"
          },
          {
            "code": "S20-D1",
            "id": "01a22b2f-723c-7e4e-b36a-25bb7491e5d6",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "met",
            "title": "S20 depends on S19's eval surface and its fixed split"
          },
          {
            "code": "S20-A3",
            "id": "01a22b2f-6286-7d6d-af5c-ec7bfb433e45",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The GitHub-hosted preflight, not a local command, is the compile and lint verdict"
          },
          {
            "code": "S20-A2",
            "id": "01a22b2f-538d-709b-8533-32150e47a8f3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The record's measured built is the build state the tree still carries"
          },
          {
            "code": "S20-A1",
            "id": "01a22b2f-4510-7c82-885b-c902b814a950",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S20"
          },
          {
            "code": "S20-I3",
            "id": "01a22b2f-34f7-74a1-be7c-2f4c2ec909b4",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a76 step 1 cites migration 0027 while its \u00a75 records the build-time correction to 0029"
          },
          {
            "code": "S20-I2",
            "id": "01a22b2f-257b-75ab-b48b-03ee5bafdcf1",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The plan's \u00a77 gate text still names rbuild --gate, retired by the owner on 2026-11-20"
          },
          {
            "code": "S20-I1",
            "id": "01a22b2f-1287-7b0e-b6be-62cafeeb355f",
            "impact": null,
            "kind": "issue",
            "severity": null,
            "status": "open",
            "title": "The row is closed with no closure review and an empty closure-outputs declaration"
          },
          {
            "code": "S20-R4",
            "id": "01a22b2f-0323-7352-afb9-565a738ea474",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "A maintained spend counter would drift from the rows it counts"
          },
          {
            "code": "S20-R3",
            "id": "01a22b2e-f3fd-7a77-82bc-3511fb611740",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A change smaller than the noise floor makes keep or revert a coin flip"
          },
          {
            "code": "S20-R2",
            "id": "01a22b2e-e61a-7991-bb79-1d97620ac686",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The analyzer reads test transcripts and the round overfits the number it reports"
          },
          {
            "code": "S20-R1",
            "id": "01a22b2e-d75a-7335-87f6-6f14d5d26d83",
            "impact": 4,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "A split redrawn by score destroys the held-out signal"
          }
        ],
        "wbs": [
          {
            "business_value": 7,
            "id": "01a22b2f-de76-7f9e-965c-393fa91636df",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 6,
            "status": "open",
            "time_criticality": 5,
            "title": "The eval hillclimb \u2014 rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report"
          }
        ]
      },
      "taken_at": "2026-11-30T06:41:40.116683+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
