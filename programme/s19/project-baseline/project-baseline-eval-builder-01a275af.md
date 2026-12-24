---
document_id: "01a275af-4e84-77be-90f3-4696be60255a"
version: 1
title: "Project Baseline — Eval builder"
project: "S19"
unit: "artefact:S19:project-baseline:50ee7c078f321e33"
category: "project-baseline"
published_at: "2026-12-14T17:58:40.692397+00:00"
---

# Project Baseline — Eval builder

## Scope

This document records the frozen scope baseline of the project S19, Eval builder (project `01a1d039-0d31-77b6-80e2-1c7205d63f99`). The scope baseline is row `01a22942-0306-7195-8b1b-7fdbcd405a1f` (kind `scope`, version 1), taken at `2026-11-29T21:42:01.723039+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d31-77b6-80e2-1c7205d63f99` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T21:42:01.723039+00:00` and its snapshot is frozen. The snapshot carries one WBS deliverable and a register of 19 entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues, 4 risks). The deliverable `01a22942-0301-7741-8577-7f9d31e64a75` is "The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger" (kind `deliverable`, status `open`, position 1.0), scored job_size 8, business_value 8, risk_reduction 8 and time_criticality 6. The scope snapshot carries the register rows listed below; all identifiers, codes, statuses, severities and impacts are reproduced as the snapshot holds them.

**Work breakdown structure (scope baseline snapshot)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a22942-0301-7741-8577-7f9d31e64a75 | The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger | deliverable | open | null | 1.0 | 8 | 8 | 8 | 6 |

**Scope register (19 entries: 4 benefits, 3 dependencies, 4 assumptions, 4 issues, 4 risks)**

| code | kind | status | severity | impact | id | title |
|---|---|---|---|---|---|---|
| S19-B4 | benefit | open | — | — | 01a22941-fd08-7421-af3e-9312f622e495 | Cost comes from the one inference ledger, so the report and the bill cannot disagree |
| S19-B3 | benefit | open | — | — | 01a22941-f63e-7dd8-bb48-00e61d4214f3 | The instrument is versioned, so a cross-version comparison is refused rather than wrong |
| S19-B2 | benefit | open | — | — | 01a22941-f022-769d-a0e2-c08a789ff922 | The answer key and the held-out half are unreachable by construction |
| S19-B1 | benefit | open | — | — | 01a22941-e95f-7e39-a7e3-8e0fae6f0f2a | A prompt, model or procedure change gets a number with a confidence interval |
| S19-D3 | dependency | open | — | — | 01a22941-e209-711f-8ae7-6c2e6713f5c7 | S19 declares screens 15–20, which S12 owns and must build |
| S19-D2 | dependency | open | — | — | 01a22941-db14-79bb-a5c5-49bc5702c4e9 | S19 unblocks S20's hillclimb loop and cost search |
| S19-D1 | dependency | open | — | — | 01a22941-d3a5-70ab-9d1d-d306413f1286 | S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16 |
| S19-A4 | assumption | held | — | — | 01a22941-cbff-781d-9b05-a160ea01afbe | A version is owned by one eval and import copies rather than links |
| S19-A3 | assumption | held | — | — | 01a22941-c4c1-7e71-8e0e-af5585ce87f8 | The upstream members supply the primitives the plan lists as existing |
| S19-A2 | assumption | held | — | — | 01a22941-bd7f-70bd-b9d0-bba067d59f0d | The judge model is a different model from the subject and is reachable through completions.create |
| S19-A1 | assumption | held | — | — | 01a22941-b5a1-7edb-8c6e-c45eafd0ef02 | The 2026-11-28 tranche-8 snapshot is the authoritative record for S19 |
| S19-I4 | issue | open | P1 | — | 01a22941-aeb4-7145-b0eb-f5a2ee3022cc | The tranche itself has no gate decision, which no content pack can supply |
| S19-I3 | issue | open | P1 | — | 01a22941-a767-7a1f-8252-a59a6d4e6622 | Two declared outputs were unpublished and the project had no WBS node |
| S19-I2 | issue | open | P1 | — | 01a22941-79e0-7a4e-85ec-d888ff2a8850 | The declared delivery-standard documents were absent, so the project's standard set was incomplete |
| S19-I1 | issue | open | P1 | — | 01a22941-5e10-7acc-9dd9-291de58c40e2 | The record carried no charter, baseline, artefact set, contract or Phase-G review |
| S19-R4 | risk | open | medium | 3 | 01a22941-4f76-7349-b6bb-a77ae3060cec | Case text is untrusted input and reaches a rendered frame |
| S19-R3 | risk | open | medium | 3 | 01a22941-35af-783d-97e9-4df72a1e0db0 | Without the tick finaliser a run stays running forever after its last case |
| S19-R2 | risk | open | high | 4 | 01a22941-2273-70d5-8c45-b362fd34f4f7 | A silently substituted served model invalidates every comparison and reads as signal |
| S19-R1 | risk | open | high | 3 | 01a22941-1c45-7205-83e1-081fd4adc585 | S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "kind": "scope",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:01.723039+00:00",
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
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "kind": "scope",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:01.723039+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "id": "01a22942-0914-7736-a36d-81b30e73e00c",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:03.274042+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "id": "01a22942-16f7-7d46-82ae-5c25e0405224",
      "kind": "cost",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:06.832086+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for S19, Eval builder is the frozen record described here. The schedule baseline is row `01a22942-0914-7736-a36d-81b30e73e00c` (kind `schedule`, version 1), taken at `2026-11-29T21:42:03.274042+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d31-77b6-80e2-1c7205d63f99` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T21:42:03.274042+00:00` and its snapshot is frozen. The frozen snapshot is identical across the three baselines: it holds the same 19 register entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues, 4 risks) and the single deliverable `01a22942-0301-7741-8577-7f9d31e64a75` at status `open` and position 1.0. The record states no calendar start, finish or milestone dates and no dated predecessor links; the timing that is recorded is the sequence in which the three baselines were taken on 2026-11-29 — scope at `2026-11-29T21:42:01.723039+00:00`, schedule at `2026-11-29T21:42:03.274042+00:00` and cost at `2026-11-29T21:42:06.832086+00:00` — together with the approval updates recorded on each baseline gate. The schedule baseline row's own timestamp is `2026-11-29T21:42:03.274042+00:00`, and its snapshot reproduces the deliverable `01a22942-0301-7741-8577-7f9d31e64a75` — "The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger" — with the same scoring fields (job_size 8, business_value 8, risk_reduction 8, time_criticality 6) and the register entries carrying the project's declared dependencies, assumptions, issues and risks.

**Baselines in the project baseline set**

| kind | baseline id | version | taken_at / created_at | taken_by | taken_by_name | approved_by | approved_by_name |
|---|---|---|---|---|---|---|---|
| scope | 01a22942-0306-7195-8b1b-7fdbcd405a1f | 1 | 2026-11-29T21:42:01.723039+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| schedule | 01a22942-0914-7736-a36d-81b30e73e00c | 1 | 2026-11-29T21:42:03.274042+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| cost | 01a22942-16f7-7d46-82ae-5c25e0405224 | 1 | 2026-11-29T21:42:06.832086+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

**Scheduled deliverable (WBS)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a22942-0301-7741-8577-7f9d31e64a75 | The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger | deliverable | open | null | 1.0 | 8 | 8 | 8 | 6 |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "id": "01a22942-0914-7736-a36d-81b30e73e00c",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:03.274042+00:00",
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
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "kind": "scope",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:01.723039+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "id": "01a22942-0914-7736-a36d-81b30e73e00c",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:03.274042+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "id": "01a22942-16f7-7d46-82ae-5c25e0405224",
      "kind": "cost",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:06.832086+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for S19, Eval builder is the frozen record described here. The cost baseline is row `01a22942-16f7-7d46-82ae-5c25e0405224` (kind `cost`, version 1), taken at `2026-11-29T21:42:06.832086+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) for project `01a1d039-0d31-77b6-80e2-1c7205d63f99` and approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`); the row was created at `2026-11-29T21:42:06.832086+00:00` and its snapshot is frozen. No monetary amount, rate, budget line or cost ledger row is recorded in the cost baseline snapshot. The quantities the snapshot does carry are the WBS scoring fields of the single deliverable `01a22942-0301-7741-8577-7f9d31e64a75`: job_size 8, business_value 8, risk_reduction 8 and time_criticality 6. The four risks recorded against the project are reproduced below with their severity and impact values exactly as the register states them.

**Risks on the cost baseline register**

- `S19-R4` (medium, impact 3): Case text is untrusted input and reaches a rendered frame
- `S19-R3` (medium, impact 3): Without the tick finaliser a run stays running forever after its last case
- `S19-R2` (high, impact 4): A silently substituted served model invalidates every comparison and reads as signal
- `S19-R1` (high, impact 3): S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot

**Cost baseline scoring (WBS)**

| id | title | kind | status | parent_id | position | job_size | business_value | risk_reduction | time_criticality |
|---|---|---|---|---|---|---|---|---|---|
| 01a22942-0301-7741-8577-7f9d31e64a75 | The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger | deliverable | open | null | 1.0 | 8 | 8 | 8 | 6 |

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "id": "01a22942-16f7-7d46-82ae-5c25e0405224",
      "kind": "cost",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:06.832086+00:00",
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
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "kind": "scope",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:01.723039+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "id": "01a22942-0914-7736-a36d-81b30e73e00c",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:03.274042+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "id": "01a22942-16f7-7d46-82ae-5c25e0405224",
      "kind": "cost",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:06.832086+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The three baseline gates for S19, Eval builder are recorded as approved PM approval rows (`01a22942-0308-7c5d-927e-2f89a07c1be8` -> `Approve the scope baseline`; `01a22942-0917-7538-a23b-8abafc66f1f6` -> `Approve the schedule baseline`; `01a22942-16fa-74a3-b8e2-27edae60f2ab` -> `Approve the cost baseline`). Each row has kind `pm`, gate `baseline`, status `approved`, version 2 and required_decisions 1, with `meta.approver_kind` `human` and gate_policy floor 1 from source `default`. All three were requested by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` (georgiedekker); on every row `card_id`, `expires_at` and `run_id` are null. The approved baseline rows themselves carry approved_by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`).

**Baseline approval rows**

| id | baseline_id | description | gate | status | version | required_decisions | requested_by | created_at | updated_at | approver_kind | gate_policy |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 01a22942-0308-7c5d-927e-2f89a07c1be8 | 01a22942-0306-7195-8b1b-7fdbcd405a1f | Approve the scope baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T21:42:01.723039+00:00 | 2026-11-29T21:43:00.796824+00:00 | human | floor=1, source=default |
| 01a22942-0917-7538-a23b-8abafc66f1f6 | 01a22942-0914-7736-a36d-81b30e73e00c | Approve the schedule baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T21:42:03.274042+00:00 | 2026-11-29T21:42:04.765296+00:00 | human | floor=1, source=default |
| 01a22942-16fa-74a3-b8e2-27edae60f2ab | 01a22942-16f7-7d46-82ae-5c25e0405224 | Approve the cost baseline | baseline | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | 2026-11-29T21:42:06.832086+00:00 | 2026-11-29T21:42:08.473158+00:00 | human | floor=1, source=default |

**Approved baselines**

| kind | baseline id | version | taken_at / created_at | taken_by | taken_by_name | approved_by | approved_by_name |
|---|---|---|---|---|---|---|---|
| scope | 01a22942-0306-7195-8b1b-7fdbcd405a1f | 1 | 2026-11-29T21:42:01.723039+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| schedule | 01a22942-0914-7736-a36d-81b30e73e00c | 1 | 2026-11-29T21:42:03.274042+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |
| cost | 01a22942-16f7-7d46-82ae-5c25e0405224 | 1 | 2026-11-29T21:42:06.832086+00:00 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | georgiedekker | 01a1e8a7-8b23-76a9-9114-aafb95f7a545 | conveyor-approver |

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22942-0308-7c5d-927e-2f89a07c1be8",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:43:00.796824+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22942-0917-7538-a23b-8abafc66f1f6",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22942-0914-7736-a36d-81b30e73e00c",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:42:04.765296+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22942-16fa-74a3-b8e2-27edae60f2ab",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22942-16f7-7d46-82ae-5c25e0405224",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T21:42:08.473158+00:00",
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
      "created_at": "2026-11-29T21:42:01.723039+00:00",
      "id": "01a22942-0306-7195-8b1b-7fdbcd405a1f",
      "kind": "scope",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:01.723039+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:03.274042+00:00",
      "id": "01a22942-0914-7736-a36d-81b30e73e00c",
      "kind": "schedule",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:03.274042+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T21:42:06.832086+00:00",
      "id": "01a22942-16f7-7d46-82ae-5c25e0405224",
      "kind": "cost",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
        "register": [
          {
            "code": "S19-B4",
            "id": "01a22941-fd08-7421-af3e-9312f622e495",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost comes from the one inference ledger, so the report and the bill cannot disagree"
          },
          {
            "code": "S19-B3",
            "id": "01a22941-f63e-7dd8-bb48-00e61d4214f3",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The instrument is versioned, so a cross-version comparison is refused rather than wrong"
          },
          {
            "code": "S19-B2",
            "id": "01a22941-f022-769d-a0e2-c08a789ff922",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "The answer key and the held-out half are unreachable by construction"
          },
          {
            "code": "S19-B1",
            "id": "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A prompt, model or procedure change gets a number with a confidence interval"
          },
          {
            "code": "S19-D3",
            "id": "01a22941-e209-711f-8ae7-6c2e6713f5c7",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 declares screens 15\u201320, which S12 owns and must build"
          },
          {
            "code": "S19-D2",
            "id": "01a22941-db14-79bb-a5c5-49bc5702c4e9",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 unblocks S20's hillclimb loop and cost search"
          },
          {
            "code": "S19-D1",
            "id": "01a22941-d3a5-70ab-9d1d-d306413f1286",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16"
          },
          {
            "code": "S19-A4",
            "id": "01a22941-cbff-781d-9b05-a160ea01afbe",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A version is owned by one eval and import copies rather than links"
          },
          {
            "code": "S19-A3",
            "id": "01a22941-c4c1-7e71-8e0e-af5585ce87f8",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S19-A2",
            "id": "01a22941-bd7f-70bd-b9d0-bba067d59f0d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The judge model is a different model from the subject and is reachable through completions.create"
          },
          {
            "code": "S19-A1",
            "id": "01a22941-b5a1-7edb-8c6e-c45eafd0ef02",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-8 snapshot is the authoritative record for S19"
          },
          {
            "code": "S19-I4",
            "id": "01a22941-aeb4-7145-b0eb-f5a2ee3022cc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no gate decision, which no content pack can supply"
          },
          {
            "code": "S19-I3",
            "id": "01a22941-a767-7a1f-8252-a59a6d4e6622",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S19-I2",
            "id": "01a22941-79e0-7a4e-85ec-d888ff2a8850",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The declared delivery-standard documents were absent, so the project's standard set was incomplete"
          },
          {
            "code": "S19-I1",
            "id": "01a22941-5e10-7acc-9dd9-291de58c40e2",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S19-R4",
            "id": "01a22941-4f76-7349-b6bb-a77ae3060cec",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Case text is untrusted input and reaches a rendered frame"
          },
          {
            "code": "S19-R3",
            "id": "01a22941-35af-783d-97e9-4df72a1e0db0",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Without the tick finaliser a run stays running forever after its last case"
          },
          {
            "code": "S19-R2",
            "id": "01a22941-2273-70d5-8c45-b362fd34f4f7",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A silently substituted served model invalidates every comparison and reads as signal"
          },
          {
            "code": "S19-R1",
            "id": "01a22941-1c45-7205-83e1-081fd4adc585",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a22942-0301-7741-8577-7f9d31e64a75",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 6,
            "title": "The eval builder \u2014 a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger"
          }
        ]
      },
      "taken_at": "2026-11-29T21:42:06.832086+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
