# Project Baseline — Message construction (the compiled prompt)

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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "kind": "scope",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:46.433583+00:00",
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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "kind": "scope",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:46.433583+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
      "kind": "schedule",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:50.473489+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
      "kind": "cost",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:59.379074+00:00",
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
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
      "kind": "schedule",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:50.473489+00:00",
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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "kind": "scope",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:46.433583+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
      "kind": "schedule",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:50.473489+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
      "kind": "cost",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:59.379074+00:00",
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
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
      "kind": "cost",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:59.379074+00:00",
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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "kind": "scope",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:46.433583+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
      "kind": "schedule",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:50.473489+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
      "kind": "cost",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:59.379074+00:00",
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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b3c-fe12-78e6-8e86-aa38bb863d00",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:57:22.065502+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b3d-0d4c-78a4-8b98-797e333b8bf4",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:55:54.958448+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22b3d-3018-7153-9fb7-dce45ef32ca1",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-30T06:56:03.434249+00:00",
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
      "created_at": "2026-11-30T06:55:46.433583+00:00",
      "id": "01a22b3c-fd7b-71ce-aa92-bacbb3b739ec",
      "kind": "scope",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:46.433583+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:50.473489+00:00",
      "id": "01a22b3d-0cad-7f00-b447-9f211adf5b3a",
      "kind": "schedule",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:50.473489+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-30T06:55:59.379074+00:00",
      "id": "01a22b3d-2f81-70ed-a97b-32f455bf388e",
      "kind": "cost",
      "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d32-71f6-bad4-81493c102060",
        "register": [
          {
            "code": "S21-B4",
            "id": "01a22b3c-edc4-79ac-aa7d-a61871c94ae0",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One retrieval path keeps knowledge pinned and out of the compile transaction"
          },
          {
            "code": "S21-B3",
            "id": "01a22b3c-ded1-7504-923e-739fa38e75c1",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A generated draft reaches a card only through a decision that names it"
          },
          {
            "code": "S21-B2",
            "id": "01a22b3c-ce2d-7c6c-9e83-f86005827dbb",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Context engineering replaces a fixed template and refuses rather than hides"
          },
          {
            "code": "S21-B1",
            "id": "01a22b3c-bf43-748e-8eaf-be417201b017",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Every model call is explicable without storing the prompt text"
          },
          {
            "code": "S21-D3",
            "id": "01a22b3c-aeea-7370-b52d-2001ba2631ba",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The live proof needs a licensed caller and a reachable router and laya bridge"
          },
          {
            "code": "S21-D2",
            "id": "01a22b3c-9c9a-70a3-b9d6-bc2c23202ee8",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The executor budget mechanism is the #526 lane's, not S21's"
          },
          {
            "code": "S21-D1",
            "id": "01a22b3c-8d5b-7995-889b-1af49bca569e",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S21 depends on S09, S11, S13, S15, S16, T2 and T13"
          },
          {
            "code": "S21-A3",
            "id": "01a22b3c-7e62-7e41-ac30-774e2cf2be86",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "A person decides the L3 gate and a machine cannot sign it"
          },
          {
            "code": "S21-A2",
            "id": "01a22b3c-6ef2-7fd2-8d81-ef58184effc3",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The upstream members supply the primitives the plan lists as existing"
          },
          {
            "code": "S21-A1",
            "id": "01a22b3c-5ea9-7826-9239-cdf88933e3a5",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-28 tranche-9 snapshot is the authoritative record for S21"
          },
          {
            "code": "S21-I3",
            "id": "01a22b3c-4f74-746c-9200-d2a155fc8be7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The tranche itself has no authorisation, which no content pack can supply"
          },
          {
            "code": "S21-I2",
            "id": "01a22b3c-3fdf-7b75-b137-8faf885510a7",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "Two declared outputs were unpublished and the project had no WBS node"
          },
          {
            "code": "S21-I1",
            "id": "01a22b3c-305c-760b-bf73-ccac2a15cddc",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record carried no charter, baseline, artefact set, contract or Phase-G review"
          },
          {
            "code": "S21-R3",
            "id": "01a22b3c-2022-774d-8729-db09f58b6d62",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Tenant-authored recipes widen the authoring and audit surface"
          },
          {
            "code": "S21-R2",
            "id": "01a22b3c-1172-7b90-8f9b-3294b54272c4",
            "impact": 3,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The live wire proof is blocked on the estate's licensed caller"
          },
          {
            "code": "S21-R1",
            "id": "01a22b3c-0257-767d-9bf0-102fa7541ade",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "A second prompt path could quietly drift from the one compiler"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22b3c-fc6a-7753-b0cd-b880259bbcbf",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 7,
            "status": "open",
            "time_criticality": 6,
            "title": "The compiled prompt \u2014 one compiler over procedure, capability/role, knowledge, memory, request and card sources in trust order, with recipes authored and immutable per version, an internal_agent executor under a closed tool grant, drafts applying only through an accepted or human decision, the run's attempt and handoff note as memory, and a release that compiles its knowledge layers or refuses"
          }
        ]
      },
      "taken_at": "2026-11-30T06:55:59.379074+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
