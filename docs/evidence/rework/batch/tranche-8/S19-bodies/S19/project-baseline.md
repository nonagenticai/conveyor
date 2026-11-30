# Project Baseline — Eval builder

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
