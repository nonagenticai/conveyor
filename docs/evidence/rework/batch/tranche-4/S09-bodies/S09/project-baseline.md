# Project Baseline — Documents, repositories, secrets, workers UI, reports/metrics, billing display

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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.028445+00:00",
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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.028445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.192874+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.513647+00:00",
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
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.192874+00:00",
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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.028445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.192874+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.513647+00:00",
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
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.513647+00:00",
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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.028445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.192874+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.513647+00:00",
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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d7-5bd9-76db-9e8c-8fa335d0af7f",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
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
      "updated_at": "2026-11-28T20:27:36.64181+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d7-5c7d-768e-ad05-fb28ad2035ae",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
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
      "updated_at": "2026-11-28T20:27:26.349296+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223d7-5dbe-71cd-87f0-b3e3f9fff711",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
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
      "updated_at": "2026-11-28T20:27:26.668557+00:00",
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
      "created_at": "2026-11-28T20:27:26.028445+00:00",
      "id": "01a223d7-5bd6-7c8b-a942-5a8cb2b80e0f",
      "kind": "scope",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.028445+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.192874+00:00",
      "id": "01a223d7-5c7a-7183-a8a2-99d37895f7c6",
      "kind": "schedule",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.192874+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:27:26.513647+00:00",
      "id": "01a223d7-5dbb-77c8-afc1-0a8bd13518a0",
      "kind": "cost",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
        "register": [
          {
            "code": "S09-B3",
            "id": "01a223d7-5b2d-7987-a8b1-d5aa9946198a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Adjacent services stay external: a call absent from action_registry does not exist"
          },
          {
            "code": "S09-B2",
            "id": "01a223d7-5a93-7f65-9a9a-9797d25d908a",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Secrets are write-only: no response returns a plaintext, value key or ciphertext"
          },
          {
            "code": "S09-B1",
            "id": "01a223d7-59fe-7211-afbe-6240e7e8c913",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Document bytes leave Postgres: content lives in MinIO behind one authorized stream"
          },
          {
            "code": "S09-D3",
            "id": "01a223d7-5967-78a1-9330-4b8cbc003e4c",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "documents.ingest depends on a live strata_ingest target and a sealed per-tenant token"
          },
          {
            "code": "S09-D2",
            "id": "01a223d7-58d0-7ba7-b2a7-dff042ce9613",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The deployed leg depends on the operators' MinIO endpoint, credentials and bucket policy"
          },
          {
            "code": "S09-D1",
            "id": "01a223d7-5838-77d7-b67a-e5c5d25a6054",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "satisfied",
            "title": "S09 is blocked by S03, S04 and S02"
          },
          {
            "code": "S09-A2",
            "id": "01a223d7-5790-7e21-a425-8f16c1d1787d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "S03 supplies tenant, trace_link and revision exactly as the project brief records"
          },
          {
            "code": "S09-A1",
            "id": "01a223d7-5683-7c57-8546-dca410c98d5b",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "held",
            "title": "The 2026-11-24 rework snapshot is the authoritative record for S09"
          },
          {
            "code": "S09-I3",
            "id": "01a223d7-55ef-7abb-9f5f-b151ce0f9d92",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The nine linked issues are recorded closed but their acceptance is not re-verified"
          },
          {
            "code": "S09-I2",
            "id": "01a223d7-555b-700f-9b5d-34d3f26756af",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "The plan frontmatter reads planned while the project meta says measured_status built"
          },
          {
            "code": "S09-I1",
            "id": "01a223d7-54c2-735c-aab6-871a8a77a1c7",
            "impact": null,
            "kind": "issue",
            "severity": "medium",
            "status": "open",
            "title": "documents.ingest is the one declared action of 27 not registered"
          },
          {
            "code": "S09-R3",
            "id": "01a223d7-5409-77e3-81b7-45c94dbd8fa2",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The strata_rag path contract is unresolved: /query versus /api/query"
          },
          {
            "code": "S09-R2",
            "id": "01a223d7-5370-744c-ac82-a79d4cfb1a4a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The deployed MinIO leg and the live strata_ingest path behind documents.ingest are unproven"
          },
          {
            "code": "S09-R1",
            "id": "01a223d7-52db-7cf9-8963-d38feda5eb67",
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
            "id": "01a223d7-5bd2-7de2-b3d9-0ba3c9a38c00",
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
      "taken_at": "2026-11-28T20:27:26.513647+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
