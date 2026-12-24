---
document_id: "01a275af-6e94-74f3-b429-a2a5c7428a56"
version: 1
title: "Project Baseline — Eval hillclimb"
project: "S20"
unit: "artefact:S20:project-baseline:1c7f971f573a77ff"
category: "project-baseline"
published_at: "2026-12-14T17:58:58.907811+00:00"
---

# Project Baseline — Eval hillclimb

This document is the frozen project baseline recorded for project `01a1d039-0d31-7d0f-ab1f-16240952e223` under the title "Project Baseline — Eval hillclimb". The artefact has natural key `artefact:S20:project-baseline:1c7f971f573a77ff`, unit `artefact:S20:project-baseline:1c7f971f573a77ff`, category `project-baseline` and content type `text/markdown`. The baseline is made up of three version 1 baseline records — scope (`01a22b2f-df80-715d-b913-f8736d10eec0`), schedule (`01a22b2f-f02b-7083-9937-46847b5ced8a`) and cost (`01a22b30-130b-72ce-ac07-81e5073f9db3`) — taken by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), accompanied by three `baseline` gate approvals from `work.json#/approvals`. Every baseline record carries the same frozen snapshot (`frozen: true`): a 17-entry register (4 benefit, 3 dependency, 3 assumption, 3 issue and 4 risk) and a work breakdown structure with 1 deliverable (`01a22b2f-de76-7f9e-965c-393fa91636df`).

## Scope

The scope baseline is record `01a22b2f-df80-715d-b913-f8736d10eec0`: kind `scope`, version `1`, project `01a1d039-0d31-7d0f-ab1f-16240952e223`, taken at `2026-11-30T06:41:26.788681+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). Its frozen snapshot fixes one work breakdown deliverable, `01a22b2f-de76-7f9e-965c-393fa91636df`, titled "The eval hillclimb — rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report", with kind `deliverable`, position 1.0, status `open`, parent_id null, business_value 7, job_size 5, risk_reduction 6 and time_criticality 5. The same frozen snapshot carries a 17-entry register made up of 4 benefit, 3 dependency, 3 assumption, 3 issue and 4 risk. The risks it records are: S20-R4 (A maintained spend counter would drift from the rows it counts; severity low, impact 2, status open); S20-R3 (A change smaller than the noise floor makes keep or revert a coin flip; severity medium, impact 3, status open); S20-R2 (The analyzer reads test transcripts and the round overfits the number it reports; severity medium, impact 4, status open); S20-R1 (A split redrawn by score destroys the held-out signal; severity medium, impact 4, status open). The issues it records are: S20-I3 (The plan's §6 step 1 cites migration 0027 while its §5 records the build-time correction to 0029; severity null, status open); S20-I2 (The plan's §7 gate text still names rbuild --gate, retired by the owner on 2026-11-20; severity null, status open); S20-I1 (The row is closed with no closure review and an empty closure-outputs declaration; severity null, status open). The complete register and work breakdown details are tabulated below, followed by the scope baseline source record exactly as returned from `msp.json#/project_baselines`.

**Baseline records**

| Kind | Record id | Version | Taken at | Taken by | Approved by | Project id |
|---|---|---|---|---|---|---|
| scope | 01a22b2f-df80-715d-b913-f8736d10eec0 | 1 | 2026-11-30T06:41:26.788681+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| schedule | 01a22b2f-f02b-7083-9937-46847b5ced8a | 1 | 2026-11-30T06:41:31.190817+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| cost | 01a22b30-130b-72ce-ac07-81e5073f9db3 | 1 | 2026-11-30T06:41:40.116683+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 01a1d039-0d31-7d0f-ab1f-16240952e223 |

**Frozen snapshot summary**

Snapshot `frozen` is `true` for project `01a1d039-0d31-7d0f-ab1f-16240952e223`; `register` has 17 entries (4 benefit, 3 dependency, 3 assumption, 3 issue and 4 risk) and `wbs` has 1 deliverable.

**Work breakdown structure**

| Id | Kind | Title | Position | Status | business_value | job_size | risk_reduction | time_criticality | parent_id |
|---|---|---|---|---|---|---|---|---|---|
| 01a22b2f-de76-7f9e-965c-393fa91636df | deliverable | The eval hillclimb — rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report | 1.0 | open | 7 | 5 | 6 | 5 | null |

**Register**

| Code | Kind | Status | Severity | Impact | Id | Title |
|---|---|---|---|---|---|---|
| S20-B4 | benefit | open | null | null | 01a22b2f-ce7f-7ba3-824c-f66d42876088 | One McNemar implementation, so a published number cannot diverge |
| S20-B3 | benefit | open | null | null | 01a22b2f-bf59-7d19-926f-90a755b5dc79 | Cost search reuses the same rounds and comparison, with its gates registered first |
| S20-B2 | benefit | open | null | null | 01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e | Failures are classified by cause before more content is ground |
| S20-B1 | benefit | open | null | null | 01a22b2f-a067-7449-b2d2-ce762e314e03 | A hillclimb ends on a held-out verdict, not on a claim |
| S20-D3 | dependency | open | null | null | 01a22b2f-904a-7301-b5e6-9e78203c2f27 | S12 consumes screen 21's declared read model; the UI is out of S20 |
| S20-D2 | dependency | met | null | null | 01a22b2f-8063-7ee5-af88-cca30e391eb9 | S20 calls S17's exact McNemar rather than porting it |
| S20-D1 | dependency | met | null | null | 01a22b2f-723c-7e4e-b36a-25bb7491e5d6 | S20 depends on S19's eval surface and its fixed split |
| S20-A3 | assumption | held | null | null | 01a22b2f-6286-7d6d-af5c-ec7bfb433e45 | The GitHub-hosted preflight, not a local command, is the compile and lint verdict |
| S20-A2 | assumption | held | null | null | 01a22b2f-538d-709b-8533-32150e47a8f3 | The record's measured built is the build state the tree still carries |
| S20-A1 | assumption | held | null | null | 01a22b2f-4510-7c82-885b-c902b814a950 | The 2026-11-28 rework snapshot is the authoritative record for S20 |
| S20-I3 | issue | open | null | null | 01a22b2f-34f7-74a1-be7c-2f4c2ec909b4 | The plan's §6 step 1 cites migration 0027 while its §5 records the build-time correction to 0029 |
| S20-I2 | issue | open | null | null | 01a22b2f-257b-75ab-b48b-03ee5bafdcf1 | The plan's §7 gate text still names rbuild --gate, retired by the owner on 2026-11-20 |
| S20-I1 | issue | open | null | null | 01a22b2f-1287-7b0e-b6be-62cafeeb355f | The row is closed with no closure review and an empty closure-outputs declaration |
| S20-R4 | risk | open | low | 2 | 01a22b2f-0323-7352-afb9-565a738ea474 | A maintained spend counter would drift from the rows it counts |
| S20-R3 | risk | open | medium | 3 | 01a22b2e-f3fd-7a77-82bc-3511fb611740 | A change smaller than the noise floor makes keep or revert a coin flip |
| S20-R2 | risk | open | medium | 4 | 01a22b2e-e61a-7991-bb79-1d97620ac686 | The analyzer reads test transcripts and the round overfits the number it reports |
| S20-R1 | risk | open | medium | 4 | 01a22b2e-d75a-7335-87f6-6f14d5d26d83 | A split redrawn by score destroys the held-out signal |

**Scope baseline source record**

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

## Schedule

The schedule baseline is record `01a22b2f-f02b-7083-9937-46847b5ced8a`: kind `schedule`, version `1`, project `01a1d039-0d31-7d0f-ab1f-16240952e223`, taken at `2026-11-30T06:41:31.190817+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). It was created at `2026-11-30T06:41:31.190817+00:00` and carries the same frozen snapshot as the scope baseline: `frozen` is `true`, the register has 17 entries (4 benefit, 3 dependency, 3 assumption, 3 issue and 4 risk) and the work breakdown structure has the single deliverable `01a22b2f-de76-7f9e-965c-393fa91636df` ("The eval hillclimb — rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report") with business_value 7, job_size 5, risk_reduction 6, time_criticality 5, position 1.0 and status `open`. The schedule baseline is approved through approval record `01a22b2f-f0ca-743d-bf26-48d899bbfe70` (gate `baseline`, status `approved`, version 2, description "Approve the schedule baseline"), requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and updated at `2026-11-30T06:41:35.361879+00:00` with required_decisions 1 and approver_kind `human`. Its source record is reproduced below from `msp.json#/project_baselines`.

**Schedule baseline record**

| Field | Value |
|---|---|
| kind | schedule |
| id | 01a22b2f-f02b-7083-9937-46847b5ced8a |
| version | 1 |
| project_id | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| taken_at | 2026-11-30T06:41:31.190817+00:00 |
| created_at | 2026-11-30T06:41:31.190817+00:00 |
| taken_by | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) |
| approved_by | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) |

**Schedule approval record**

| Field | Value |
|---|---|
| id | 01a22b2f-f0ca-743d-bf26-48d899bbfe70 |
| kind | pm |
| gate | baseline |
| status | approved |
| version | 2 |
| description | Approve the schedule baseline |
| baseline_id | 01a22b2f-f02b-7083-9937-46847b5ced8a |
| approver_kind | human |
| gate_policy | floor 1, source default |
| requested_by | 01a1e607-17d9-77d3-98d3-a43a87c4633d |
| required_decisions | 1 |
| project_id | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| created_at | 2026-11-30T06:41:31.190817+00:00 |
| updated_at | 2026-11-30T06:41:35.361879+00:00 |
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

## Cost

The cost baseline is record `01a22b30-130b-72ce-ac07-81e5073f9db3`: kind `cost`, version `1`, project `01a1d039-0d31-7d0f-ab1f-16240952e223`, taken at `2026-11-30T06:41:40.116683+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). It was created at `2026-11-30T06:41:40.116683+00:00` and, like the scope and schedule baselines, carries the same frozen snapshot: `frozen` is `true`, with a 17-entry register (4 benefit, 3 dependency, 3 assumption, 3 issue and 4 risk) and the single work breakdown deliverable `01a22b2f-de76-7f9e-965c-393fa91636df` ("The eval hillclimb — rounds over one eval that keep or revert on the held-out number, with stall triage, a cost goal and a final report") scored business_value 7, job_size 5, risk_reduction 6, time_criticality 5, position 1.0, status `open`. The cost baseline is approved through approval record `01a22b30-13a7-7240-90da-12a89512f705` (gate `baseline`, status `approved`, version 2, description "Approve the cost baseline"), requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and updated at `2026-11-30T06:41:44.423912+00:00` with required_decisions 1 and approver_kind `human`. The cost source record is reproduced below from `msp.json#/project_baselines`.

**Cost baseline record**

| Field | Value |
|---|---|
| kind | cost |
| id | 01a22b30-130b-72ce-ac07-81e5073f9db3 |
| version | 1 |
| project_id | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| taken_at | 2026-11-30T06:41:40.116683+00:00 |
| created_at | 2026-11-30T06:41:40.116683+00:00 |
| taken_by | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) |
| approved_by | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) |

**Cost approval record**

| Field | Value |
|---|---|
| id | 01a22b30-13a7-7240-90da-12a89512f705 |
| kind | pm |
| gate | baseline |
| status | approved |
| version | 2 |
| description | Approve the cost baseline |
| baseline_id | 01a22b30-130b-72ce-ac07-81e5073f9db3 |
| approver_kind | human |
| gate_policy | floor 1, source default |
| requested_by | 01a1e607-17d9-77d3-98d3-a43a87c4633d |
| required_decisions | 1 |
| project_id | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| created_at | 2026-11-30T06:41:40.116683+00:00 |
| updated_at | 2026-11-30T06:41:44.423912+00:00 |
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

The Approval section records the three `baseline` gate approvals returned from `work.json#/approvals`, one for each frozen baseline record: the scope approval is `01a22b2f-e020-76fe-a2b1-1279248bbbaa` (description "Approve the scope baseline", baseline_id `01a22b2f-df80-715d-b913-f8736d10eec0`), the schedule approval is `01a22b2f-f0ca-743d-bf26-48d899bbfe70` (description "Approve the schedule baseline", baseline_id `01a22b2f-f02b-7083-9937-46847b5ced8a`) and the cost approval is `01a22b30-13a7-7240-90da-12a89512f705` (description "Approve the cost baseline", baseline_id `01a22b30-130b-72ce-ac07-81e5073f9db3`). Each approval row is kind `pm`, gate `baseline`, status `approved`, version 2, required_decisions 1, with approver_kind `human` and gate_policy floor 1, source `default`; each names project_id `01a1d039-0d31-7d0f-ab1f-16240952e223`, requested_by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and has card_id, run_id and expires_at null. The approvals were created at `2026-11-30T06:41:26.788681+00:00`, `2026-11-30T06:41:31.190817+00:00` and `2026-11-30T06:41:40.116683+00:00`, and updated at `2026-11-30T06:42:50.021828+00:00`, `2026-11-30T06:41:35.361879+00:00` and `2026-11-30T06:41:44.423912+00:00` respectively. All three baseline rows name `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) as approved_by.

**Baseline approvals**

| Description | Approval id | Baseline id | Gate | Status | Version | required_decisions | requested_by | created_at | updated_at |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | 01a22b2f-e020-76fe-a2b1-1279248bbbaa | 01a22b2f-df80-715d-b913-f8736d10eec0 | baseline | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-30T06:41:26.788681+00:00 | 2026-11-30T06:42:50.021828+00:00 |
| Approve the schedule baseline | 01a22b2f-f0ca-743d-bf26-48d899bbfe70 | 01a22b2f-f02b-7083-9937-46847b5ced8a | baseline | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-30T06:41:31.190817+00:00 | 2026-11-30T06:41:35.361879+00:00 |
| Approve the cost baseline | 01a22b30-13a7-7240-90da-12a89512f705 | 01a22b30-130b-72ce-ac07-81e5073f9db3 | baseline | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d | 2026-11-30T06:41:40.116683+00:00 | 2026-11-30T06:41:44.423912+00:00 |

**Approval records**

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

**Baseline records agreement**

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

## Links

The baseline facts originate from two source queries carried in the live record: `msp.json#/project_baselines` for the scope, schedule and cost baseline rows and their frozen snapshot, and `work.json#/approvals` for the three `baseline` gate approval rows. The artefact is identified by natural key `artefact:S20:project-baseline:1c7f971f573a77ff` and unit `artefact:S20:project-baseline:1c7f971f573a77ff`; its category is `project-baseline`, its content type is `text/markdown`, and its recorded size in metadata is 104043 bytes with SHA-256 `1c7f971f573a77ff6c14c15983f7197e02a673afbc3d4370bf483ed6c7919cff` and skeleton SHA-256 `867f2ff6871888a0419142381b8cf4e10506ee1da0017d3e5d6776613f6eb7db`. The three baseline record identifiers are `01a22b2f-df80-715d-b913-f8736d10eec0`, `01a22b2f-f02b-7083-9937-46847b5ced8a` and `01a22b30-130b-72ce-ac07-81e5073f9db3`.
