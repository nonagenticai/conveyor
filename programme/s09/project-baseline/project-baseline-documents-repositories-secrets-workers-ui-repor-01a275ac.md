---
document_id: "01a275ac-e895-77f5-8337-a4a29e30fe40"
version: 1
title: "Project Baseline — Documents, repositories, secrets, workers UI, reports/metrics, billing display"
project: "S09"
unit: "artefact:S09:project-baseline:57cb5b04d9872bc5"
category: "project-baseline"
published_at: "2026-12-14T17:53:48.898042+00:00"
---

# Project Baseline — Documents, repositories, secrets, workers UI, reports/metrics, billing display

## Scope

This document records the project baseline for the unit identified by the natural key artefact:S09:project-baseline:57cb5b04d9872bc5, covering Documents, repositories, secrets, workers UI, reports/metrics, billing display. The scope baseline is row 01a223f2-df5b-746a-b513-f32d84c6fba4 (kind scope, version 1, project 01a1d039-0d2d-71f1-a403-c9abe52c1888), taken at 2026-11-28T20:57:29.168557+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The snapshot is frozen: true, with project_id 01a1d039-0d2d-71f1-a403-c9abe52c1888, 15 register entries (3 benefits, 3 dependencies, 2 assumptions, 4 issues and 3 risks) and 1 WBS deliverable. The single WBS deliverable is "The S09 boundary — documents, repositories, secrets, declared externals and read-only displays" (01a223f2-df56-7fb3-aea2-c12e7bb68835, kind deliverable, parent_id null, position 1.0, status open), scored business_value 10, risk_reduction 10, time_criticality 8 and job_size 5. The register is grouped by kind as follows. Benefits (3): S09-B3 (open): Adjacent services stay external: a call absent from action_registry does not exist; S09-B2 (open): Secrets are write-only: no response returns a plaintext, value key or ciphertext; S09-B1 (open): Document bytes leave Postgres: content lives in MinIO behind one authorized stream. Dependencies (3): S09-D3 (open): documents.ingest depends on a live strata_ingest target and a sealed per-tenant token; S09-D2 (open): The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy; S09-D1 (satisfied): S09 is blocked by S03, S04 and S02. Assumptions (2): S09-A2 (held): S03 supplies tenant, trace_link and revision exactly as the project brief records; S09-A1 (held): The 2026-11-24 rework snapshot is the authoritative record for S09. Issues (4): S09-I3 (open, severity medium): The nine linked issues are recorded closed but their acceptance is not re-verified; S09-I2 (open, severity medium): The plan frontmatter reads planned while the project meta says measured_status built; S09-I1 (open, severity medium): documents.ingest is the one declared action of 27 not registered; U3-EXC-S09 (accepted, severity P0): Out-of-sequence closure accepted as a retrospective exception (S09). Risks (3): S09-R3 (open, severity medium, impact 2): The strata_rag path contract is unresolved: /query versus /api/query; S09-R2 (open, severity high, impact 4): The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven; S09-R1 (open, severity high, impact 4): The seven gate properties a to g have no recorded run, so the built claim is unproven.

### Register

| Code | Kind | Status | Severity | Impact | Title |
| --- | --- | --- | --- | --- | --- |
| S09-B3 | benefit | open | null | null | Adjacent services stay external: a call absent from action_registry does not exist |
| S09-B2 | benefit | open | null | null | Secrets are write-only: no response returns a plaintext, value key or ciphertext |
| S09-B1 | benefit | open | null | null | Document bytes leave Postgres: content lives in MinIO behind one authorized stream |
| S09-D3 | dependency | open | null | null | documents.ingest depends on a live strata_ingest target and a sealed per-tenant token |
| S09-D2 | dependency | open | null | null | The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy |
| S09-D1 | dependency | satisfied | null | null | S09 is blocked by S03, S04 and S02 |
| S09-A2 | assumption | held | null | null | S03 supplies tenant, trace_link and revision exactly as the project brief records |
| S09-A1 | assumption | held | null | null | The 2026-11-24 rework snapshot is the authoritative record for S09 |
| S09-I3 | issue | open | medium | null | The nine linked issues are recorded closed but their acceptance is not re-verified |
| S09-I2 | issue | open | medium | null | The plan frontmatter reads planned while the project meta says measured_status built |
| S09-I1 | issue | open | medium | null | documents.ingest is the one declared action of 27 not registered |
| S09-R3 | risk | open | medium | 2 | The strata_rag path contract is unresolved: /query versus /api/query |
| S09-R2 | risk | open | high | 4 | The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven |
| S09-R1 | risk | open | high | 4 | The seven gate properties a to g have no recorded run, so the built claim is unproven |
| U3-EXC-S09 | issue | accepted | P0 | null | Out-of-sequence closure accepted as a retrospective exception (S09) |

### Work breakdown structure

| Id | Kind | Title | Status | Position | Job size | Business value | Risk reduction | Time criticality | Parent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223f2-df56-7fb3-aea2-c12e7bb68835 | deliverable | The S09 boundary — documents, repositories, secrets, declared externals and read-only displays | open | 1.0 | 5 | 10 | 10 | 8 | null |

### Scope baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:29.168557+00:00",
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
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:29.168557+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:30.673296+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:33.891285+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The schedule baseline for this project is row 01a223f2-e53a-7fb4-9b6a-55afe572a8cd (kind schedule, version 1, project 01a1d039-0d2d-71f1-a403-c9abe52c1888), taken at 2026-11-28T20:57:30.673296+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The frozen snapshot (frozen: true) carries the same 15 register entries (3 benefits, 3 dependencies, 2 assumptions, 4 issues and 3 risks) and the same single WBS deliverable "The S09 boundary — documents, repositories, secrets, declared externals and read-only displays" (01a223f2-df56-7fb3-aea2-c12e7bb68835) with status open, position 1.0, job_size 5, business_value 10, risk_reduction 10 and time_criticality 8. The schedule record therefore fixes that deliverable and the 15 register assessments as the scheduling baseline for the project.

### Schedule baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:30.673296+00:00",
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
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:29.168557+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:30.673296+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:33.891285+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The cost baseline for this project is row 01a223f2-f1d2-74ca-b657-4c1dd86eec7f (kind cost, version 1, project 01a1d039-0d2d-71f1-a403-c9abe52c1888), taken at 2026-11-28T20:57:33.891285+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. Its frozen snapshot (frozen: true) holds the same 15 register entries (3 benefits, 3 dependencies, 2 assumptions, 4 issues and 3 risks) and the same single WBS deliverable "The S09 boundary — documents, repositories, secrets, declared externals and read-only displays" (01a223f2-df56-7fb3-aea2-c12e7bb68835) with business_value 10, risk_reduction 10, time_criticality 8, job_size 5, position 1.0 and status open. Those scoring fields and the 15 register entries (3 benefits, 3 dependencies, 2 assumptions, 4 issues and 3 risks) are the values frozen in this cost baseline snapshot.

### Cost baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:33.891285+00:00",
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
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:29.168557+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:30.673296+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:33.891285+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

This document records the project baseline for the unit identified by the natural key artefact:S09:project-baseline:57cb5b04d9872bc5, covering Documents, repositories, secrets, workers UI, reports/metrics, billing display. The approval section holds 3 gate approval records from work.json#/approvals: row 01a223f2-df5d-7820-82e4-bc0c614d50de (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the scope baseline" for baseline 01a223f2-df5b-746a-b513-f32d84c6fba4, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-28T20:57:29.168557+00:00, updated 2026-11-28T20:58:08.418097+00:00; row 01a223f2-e53d-792c-a6c6-a0d90f29203e (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the schedule baseline" for baseline 01a223f2-e53a-7fb4-9b6a-55afe572a8cd, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-28T20:57:30.673296+00:00, updated 2026-11-28T20:57:32.225599+00:00; row 01a223f2-f1d6-71ba-ab10-a7eebda93a54 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the cost baseline" for baseline 01a223f2-f1d2-74ca-b657-4c1dd86eec7f, requested_by 01a1e607-17d9-77d3-98d3-a43a87c4633d, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-28T20:57:33.891285+00:00, updated 2026-11-28T20:57:35.439375+00:00. The accompanying baseline block repeats the 3 frozen baseline rows these approvals cover: scope baseline 01a223f2-df5b-746a-b513-f32d84c6fba4; schedule baseline 01a223f2-e53a-7fb4-9b6a-55afe572a8cd; cost baseline 01a223f2-f1d2-74ca-b657-4c1dd86eec7f. All three gates are in status approved with version 2, required_decisions 1 and approver_kind human.

### Approval records

| Id | Gate | Kind | Description | Baseline id | Status | Required decisions | Version | Approver kind | Policy floor | Policy source | Requested by | Card id | Expires at | Run id | Created at | Updated at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a223f2-df5d-7820-82e4-bc0c614d50de | baseline | pm | Approve the scope baseline | 01a223f2-df5b-746a-b513-f32d84c6fba4 | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-28T20:57:29.168557+00:00 | 2026-11-28T20:58:08.418097+00:00 |
| 01a223f2-e53d-792c-a6c6-a0d90f29203e | baseline | pm | Approve the schedule baseline | 01a223f2-e53a-7fb4-9b6a-55afe572a8cd | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-28T20:57:30.673296+00:00 | 2026-11-28T20:57:32.225599+00:00 |
| 01a223f2-f1d6-71ba-ab10-a7eebda93a54 | baseline | pm | Approve the cost baseline | 01a223f2-f1d2-74ca-b657-4c1dd86eec7f | approved | 1 | 2 | human | 1 | default | 01a1e607-17d9-77d3-98d3-a43a87c4633d | null | null | null | 2026-11-28T20:57:33.891285+00:00 | 2026-11-28T20:57:35.439375+00:00 |

### Approval gate records

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223f2-df5d-7820-82e4-bc0c614d50de",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:58:08.418097+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223f2-e53d-792c-a6c6-a0d90f29203e",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:57:32.225599+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223f2-f1d6-71ba-ab10-a7eebda93a54",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:57:35.439375+00:00",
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
      "created_at": "2026-11-28T20:57:29.168557+00:00",
      "id": "01a223f2-df5b-746a-b513-f32d84c6fba4",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:29.168557+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:30.673296+00:00",
      "id": "01a223f2-e53a-7fb4-9b6a-55afe572a8cd",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:30.673296+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:57:33.891285+00:00",
      "id": "01a223f2-f1d2-74ca-b657-4c1dd86eec7f",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223f2-d92e-788b-9f1e-eabe5e06805d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223f2-d339-7e9a-868e-9c7599ed9ae2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223f2-cd65-75cd-9799-99ebdad07256",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223f2-c74d-705d-91e7-ea82ce31cd2d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223f2-c109-790d-9b53-364c15120af0",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223f2-baa7-771f-b88e-56d43575732d",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223f2-b490-7057-969a-30b859be6a12",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223f2-ae49-7319-84ba-4f24475f8aba",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223f2-a837-736e-a35c-d7c942fa2ab6",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223f2-a164-7374-bb9f-9472b20bc18d",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223f2-9b40-7c9a-b648-2995c68d2a3e",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223f2-959b-7237-89a9-21acb7712e7f",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223f2-9005-7c8d-9d30-b1469a438dcb",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223f2-8a43-7b7f-8941-07170f6055d2",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The seven gate properties a to g have no recorded run, so the built claim is unproven"
          },
          {
            "code": "U3-EXC-S09",
            "id": "01a1fbad-4daf-72dd-a94c-32adec780aee",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S09)"
          }
        ],
        "wbs": [
          {
            "business_value": 10,
            "id": "01a223f2-df56-7fb3-aea2-c12e7bb68835",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 10,
            "status": "open",
            "time_criticality": 8,
            "title": "The S09 boundary \u2014 documents, repositories, secrets, declared externals and read-only displays"
          }
        ]
      },
      "taken_at": "2026-11-28T20:57:33.891285+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
