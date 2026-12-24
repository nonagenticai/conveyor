---
document_id: "01a275ad-b06b-7379-be60-45889a83e4ef"
version: 1
title: "Project Baseline — Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "artefact:S06:project-baseline:e9b92ef6dbcd2038"
category: "project-baseline"
published_at: "2026-12-14T17:55:09.707176+00:00"
---

# # Project Baseline — Control plane — claims, runs, approvals, andon, comms and notifications

## Scope

This project baseline is the frozen scope snapshot for the Control plane — claims, runs, approvals, andon, comms and notifications delivery (S06), recorded against project `01a1d039-0d2a-7007-bcd8-29bb24f36b54` and claimed under the unit `artefact:S06:project-baseline:e9b92ef6dbcd2038`. The baseline owner is **georgiedekker** (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`). The scope record (`kind: scope`, baseline ID `01a2282d-7925-7975-959d-de33a644da65`) was taken at `2026-11-29T16:39:57.60964+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), carries `version: 1`, and is marked `frozen: true`. It was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

The frozen snapshot binds the project's WBS deliverable and its full twelve-entry register of benefits, dependencies, assumptions, issues and risks. That register is reproduced verbatim below, including each code, identifier, status, severity and impact.

| Code | ID | Kind | Status | Severity | Impact | Title |
|---|---|---|---|---|---|---|
| S06-B3 | 01a2282d-6a98-7abf-9182-243249642d64 | benefit | open | — | — | The close decision is decidable from the acceptance instrument's property set |
| S06-B2 | 01a2282d-5e61-7684-aa9b-17f4d10b4901 | benefit | open | — | — | Eleven fr timers become one idempotent job runner and three timers are deleted |
| S06-B1 | 01a2282d-5221-7021-a0d2-c81ca5c1aa7d | benefit | open | — | — | One claim statement and a monotonic fence replace competing claim paths |
| S06-D2 | 01a2282d-45d7-7679-9f4e-444e844f0841 | dependency | open | — | — | S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here |
| S06-D1 | 01a2282d-39a8-7db5-9a4c-965784d7bf1e | dependency | open | — | — | S06 is blocked by S03, S04 and S05 |
| S06-A3 | 01a2282d-2dbe-7ca1-8691-3e1fed3524e6 | assumption | held | — | — | Telegram is the first channel and the signed mcp transport belongs to S06a |
| S06-A2 | 01a2282d-21dd-7311-9d98-4202b3b83a14 | assumption | held | — | — | The S03, S04, S05 and S02 primitives exist as the plan declares them |
| S06-A1 | 01a2282d-15e8-7b64-9cc1-29fbc86ce643 | assumption | held | — | — | The 2026-11-27 rework snapshot is the authoritative record for S06 |
| S06-I2 | 01a2282d-0a00-785b-bf14-de057aef5516 | issue | open | medium | — | Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load |
| S06-I1 | 01a2282c-fddb-769f-b7b5-9ba20995a8df | issue | open | high | — | The record claims built but carries no Phase-G compliance review or acceptance run |
| S06-R2 | 01a2282c-f1e6-7caa-b0eb-734d5c7756e6 | risk | open | medium | 3 | Issue #4 leaves a shared decision boundary and the Telegram sender identity unresolved |
| S06-R1 | 01a2282c-e601-75ec-acfd-4e7a8c180fef | risk | open | high | 4 | The seven gate properties have no recorded run, so the built claim is unproven |

The single WBS deliverable captured by this baseline is:

| ID | Kind | Title | Position | Status | Business value | Risk reduction | Time criticality | Job size |
|---|---|---|---|---|---|---|---|---|
| 01a2282d-77ad-7071-83f8-c5015a5f0c60 | deliverable | The control plane — claims, runs, approvals, andon, comms and notifications | 1.0 | open | 9 | 8 | 13 | 6 |

The scope baseline row in the record is:

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| scope | 01a2282d-7925-7975-959d-de33a644da65 | 1 | frozen snapshot | 2026-11-29T16:39:57.60964+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T16:39:57.60964+00:00 |

"

 The register contains 12 entries: 3 benefits, 2 dependencies, 3 assumptions, 2 issues and 2 risks. Their identifiers and statuses are properties of this frozen baseline and must not be altered without a new baseline version.

## Schedule

The schedule baseline (`kind: schedule`, baseline ID `01a2282d-8723-71d4-aa8e-18af45b648b7`) was taken at `2026-11-29T16:40:01.398763+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), carries `version: 1`, and was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| schedule | 01a2282d-8723-71d4-aa8e-18af45b648b7 | 1 | frozen snapshot | 2026-11-29T16:40:01.398763+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T16:40:01.398763+00:00 |

The schedule is expressed through the frozen WBS deliverable `01a2282d-77ad-7071-83f8-c5015a5f0c60` (“The control plane — claims, runs, approvals, andon, comms and notifications”), which sits at `position: 1.0` with status `open`. Its schedule-weighting metrics are `business_value: 9`, `risk_reduction: 8`, `time_criticality: 13` and `job_size: 6`. Dependency entries in the register record the scheduling order: `S06-D2` (open): S06 blocks S06a, S07, S10 and S12; the signed channel and the UI are not built here, `S06-D1` (open): S06 is blocked by S03, S04 and S05. The schedule snapshot is identical to the scope and cost snapshots; all three share the same frozen register and WBS rows.

## Cost

The cost baseline (`kind: cost`, baseline ID `01a2282d-a494-7b8c-8c36-e8100d2138a7`) was taken at `2026-11-29T16:40:08.977875+00:00` by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), carries `version: 1`, and was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| cost | 01a2282d-a494-7b8c-8c36-e8100d2138a7 | 1 | frozen snapshot | 2026-11-29T16:40:08.977875+00:00 | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T16:40:08.977875+00:00 |

The cost baseline is carried by the same frozen snapshot as scope and schedule: the WBS deliverable `01a2282d-77ad-7071-83f8-c5015a5f0c60` has `job_size: 6`, `business_value: 9`, `risk_reduction: 8` and `time_criticality: 13`. The record contains no monetary amount, so cost is represented only through these WBS estimates plus the risk register entries with their impact and severity: `S06-R2` (severity medium, impact 3), `S06-R1` (severity high, impact 4). The open issues carried at this baseline are `S06-I2` (severity medium): Issue #604 closed with the multicast approval test timing out at 10 s under full-suite load, `S06-I1` (severity high): The record claims built but carries no Phase-G compliance review or acceptance run.

## Approval

Each of the three baselines was put through a `baseline` gate approval card of kind `pm`. All three cards are `approved` at `version: 2`, each with `required_decisions: 1`, `approver_kind: human`, and gate policy `floor: 1`, `source: default`. The cards were requested by `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and the baselines carry the approving identity `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Card ID | Gate | Kind | Description | Baseline ID | Status | Version | Required decisions | Requested by | Created at | Updated at |
|---|---|---|---|---|---|---|---|---|---|---|
| 01a2282d-79fd-7197-81df-cc108f1523b6 | baseline | pm | Approve the scope baseline | 01a2282d-7925-7975-959d-de33a644da65 | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d (conveyor-e2e) | 2026-11-29T16:39:57.60964+00:00 | 2026-11-29T16:41:12.724364+00:00 |
| 01a2282d-87f9-779c-b431-b1a5246031dd | baseline | pm | Approve the schedule baseline | 01a2282d-8723-71d4-aa8e-18af45b648b7 | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d (conveyor-e2e) | 2026-11-29T16:40:01.398763+00:00 | 2026-11-29T16:40:04.919781+00:00 |
| 01a2282d-a567-7428-9ee7-0743abe0661e | baseline | pm | Approve the cost baseline | 01a2282d-a494-7b8c-8c36-e8100d2138a7 | approved | 2 | 1 | 01a1e607-17d9-77d3-98d3-a43a87c4633d (conveyor-e2e) | 2026-11-29T16:40:08.977875+00:00 | 2026-11-29T16:40:12.389633+00:00 |

The three approvals are: `Approve the scope baseline` (card `01a2282d-79fd-7197-81df-cc108f1523b6`), `Approve the schedule baseline` (card `01a2282d-87f9-779c-b431-b1a5246031dd`), `Approve the cost baseline` (card `01a2282d-a567-7428-9ee7-0743abe0661e`). The baseline owner of record is georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), and each card's baseline ID matches the scope, schedule or cost baseline row in the same snapshot.

## Links

The baseline record is sourced from `msp.json#/project_baselines` for the frozen snapshots and `work.json#/approvals` for the three approval cards. The project identifier is `01a1d039-0d2a-7007-bcd8-29bb24f36b54`, the owning member is `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), and the delivering unit is `artefact:S06:project-baseline:e9b92ef6dbcd2038`. The three baseline revisions are scope `01a2282d-7925-7975-959d-de33a644da65`, schedule `01a2282d-8723-71d4-aa8e-18af45b648b7` and cost `01a2282d-a494-7b8c-8c36-e8100d2138a7`, all at `version: 1`; the approval cards are `01a2282d-79fd-7197-81df-cc108f1523b6`, `01a2282d-87f9-779c-b431-b1a5246031dd`, `01a2282d-a567-7428-9ee7-0743abe0661e`.
