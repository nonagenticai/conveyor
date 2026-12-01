# Project Baseline — Governance, modelling, render and export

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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:10.623094+00:00",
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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:10.623094+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:14.224543+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "id": "01a22836-fed9-71c3-ba02-35549959c97e",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:21.884741+00:00",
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
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:14.224543+00:00",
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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:10.623094+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:14.224543+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "id": "01a22836-fed9-71c3-ba02-35549959c97e",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:21.884741+00:00",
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
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "id": "01a22836-fed9-71c3-ba02-35549959c97e",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:21.884741+00:00",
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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:10.623094+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:14.224543+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "id": "01a22836-fed9-71c3-ba02-35549959c97e",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:21.884741+00:00",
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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22836-d443-7d4b-a606-e7798878ef96",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:51:33.626372+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22836-e1a6-7288-a085-c04d0a3ef598",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:50:17.668382+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22836-ffb0-72b3-b474-eec085798989",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22836-fed9-71c3-ba02-35549959c97e",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T16:50:25.347005+00:00",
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
      "created_at": "2026-11-29T16:50:10.623094+00:00",
      "id": "01a22836-d36f-7194-a561-1cc7b0e74d21",
      "kind": "scope",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:10.623094+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:14.224543+00:00",
      "id": "01a22836-e0d2-70eb-80f0-9fe07ad5e5ca",
      "kind": "schedule",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:14.224543+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T16:50:21.884741+00:00",
      "id": "01a22836-fed9-71c3-ba02-35549959c97e",
      "kind": "cost",
      "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2",
        "register": [
          {
            "code": "S08-B1",
            "id": "01a22836-c594-7d66-8158-9f8efa7242aa",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures"
          },
          {
            "code": "S08-D1",
            "id": "01a22836-b9d5-79ba-b29c-fc9a0f4db33f",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S08 depends on S03, S04 and S07"
          },
          {
            "code": "S08-A1",
            "id": "01a22836-adfc-73ef-ae4c-1bf88ce7ab71",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-27 rework snapshot is the authoritative record for S08"
          },
          {
            "code": "S08-I1",
            "id": "01a22836-a1ec-7d49-b74b-a2273bb7974d",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "closed",
            "title": "The record claimed built but carried no lifecycle set or Phase-G review"
          },
          {
            "code": "S08-R2",
            "id": "01a22836-95e3-7849-8ae4-06c35dc1dd13",
            "impact": 2,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live"
          },
          {
            "code": "S08-R1",
            "id": "01a22836-8a11-7a6b-8f31-2df3f14f2ae2",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven"
          },
          {
            "code": "U3-EXC-S08",
            "id": "01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S08)"
          }
        ],
        "wbs": [
          {
            "business_value": 6,
            "id": "01a22836-d22e-7ffb-b162-d0271366e5d9",
            "job_size": 7,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 8,
            "title": "S08 governance, modelling, render and export \u2014 the retrospective close"
          }
        ]
      },
      "taken_at": "2026-11-29T16:50:21.884741+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
