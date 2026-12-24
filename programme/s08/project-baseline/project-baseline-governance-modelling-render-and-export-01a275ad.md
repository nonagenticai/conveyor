---
document_id: "01a275ad-be6d-73c6-ba9b-dd0a1f39d768"
version: 1
title: "Project Baseline — Governance, modelling, render and export"
project: "S08"
unit: "artefact:S08:project-baseline:dd838b260e0ff009"
category: "project-baseline"
published_at: "2026-12-14T17:55:12.041238+00:00"
---

# Project Baseline — Governance, modelling, render and export

## Scope

This scope baseline records the frozen project scope for Governance, modelling, render and export (project_id `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2`), taken at 2026-11-29T16:50:10.623094+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) and approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The snapshot is version 1 with `frozen` set to true. It binds one deliverable, "S08 governance, modelling, render and export — the retrospective close" (`01a22836-d22e-7ffb-b162-d0271366e5d9`), a deliverable at position 1.0 with status `open`, business value 6, job size 7, risk reduction 8 and time criticality 8. The scope register carries 7 entries (1 assumption, 1 benefit, 1 dependency, 2 issues, 2 risks), reproduced in the table below with their codes, statuses, severities, impacts and record identifiers; the complete scope baseline record follows in JSON.

| Code | Kind | Status | Severity | Impact | Title | Id |
|---|---|---|---|---|---|---|
| S08-B1 | benefit | open | — | — | One model shape and one deterministic renderer replace per-language tables and non-reproducible pictures | `01a22836-c594-7d66-8158-9f8efa7242aa` |
| S08-D1 | dependency | open | — | — | S08 depends on S03, S04 and S07 | `01a22836-b9d5-79ba-b29c-fc9a0f4db33f` |
| S08-A1 | assumption | open | — | — | The 2026-11-27 rework snapshot is the authoritative record for S08 | `01a22836-adfc-73ef-ae4c-1bf88ce7ab71` |
| S08-I1 | issue | closed | high | — | The record claimed built but carried no lifecycle set or Phase-G review | `01a22836-a1ec-7d49-b74b-a2273bb7974d` |
| S08-R2 | risk | open | medium | 2 | The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live | `01a22836-95e3-7849-8ae4-06c35dc1dd13` |
| S08-R1 | risk | open | medium | 3 | The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven | `01a22836-8a11-7a6b-8f31-2df3f14f2ae2` |
| U3-EXC-S08 | issue | accepted | P0 | — | Out-of-sequence closure accepted as a retrospective exception (S08) | `01a1fbad-ebfd-7f4d-9bc2-5e151d3dc040` |

| Deliverable | Kind | Position | Status | Business value | Job size | Risk reduction | Time criticality | Id |
|---|---|---|---|---|---|---|---|---|
| S08 governance, modelling, render and export — the retrospective close | deliverable | 1.0 | open | 6 | 7 | 8 | 8 | `01a22836-d22e-7ffb-b162-d0271366e5d9` |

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

This schedule baseline is the schedule record of the frozen snapshot for Governance, modelling, render and export (project_id `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2`). It was taken at 2026-11-29T16:50:14.224543+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), is version 1 and has `frozen` set to true. The snapshot schedules one deliverable, "S08 governance, modelling, render and export — the retrospective close" (`01a22836-d22e-7ffb-b162-d0271366e5d9`), at position 1.0 with status `open`, business value 6, job size 7, risk reduction 8 and time criticality 8. The register carried with the schedule has 7 entries: 1 accepted (U3-EXC-S08); 1 closed (S08-I1); 5 open (S08-B1, S08-D1, S08-A1, S08-R2, S08-R1). The schedule baseline record follows in JSON.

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

## Cost

This cost baseline is the cost record of the frozen snapshot for Governance, modelling, render and export (project_id `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2`), taken at 2026-11-29T16:50:21.884741+00:00 by conveyor-e2e (`01a1e607-17d9-77d3-98d3-a43a87c4633d`), approved by conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), version 1 with `frozen` set to true. The record carries no monetary amounts; its quantitative cost view is the single deliverable "S08 governance, modelling, render and export — the retrospective close" (`01a22836-d22e-7ffb-b162-d0271366e5d9`) at position 1.0 with status `open`, business value 6, job size 7, risk reduction 8 and time criticality 8. The register risk entries borne by the cost view are: S08-R2 (medium severity, impact 2): The profiles were derived from an empty RM dataset, so consumer fit is argued rather than measured live; S08-R1 (medium severity, impact 3): The Archi 5.10 XMI round-trip is manual, so interoperability is not continuously proven. The cost baseline record follows in JSON.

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

## Approval

The baseline gate for Governance, modelling, render and export (project_id `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2`) records 3 approval cards from `work.json#/approvals`, one each for the scope, schedule and cost baselines. Approve the scope baseline (card `01a22836-d443-7d4b-a606-e7798878ef96`, gate `baseline`, baseline `01a22836-d36f-7194-a561-1cc7b0e74d21`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T16:50:10.623094+00:00, last updated 2026-11-29T16:51:33.626372+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the schedule baseline (card `01a22836-e1a6-7288-a085-c04d0a3ef598`, gate `baseline`, baseline `01a22836-e0d2-70eb-80f0-9fe07ad5e5ca`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T16:50:14.224543+00:00, last updated 2026-11-29T16:50:17.668382+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`; Approve the cost baseline (card `01a22836-ffb0-72b3-b474-eec085798989`, gate `baseline`, baseline `01a22836-fed9-71c3-ba02-35549959c97e`): status `approved`, 1 required decision, requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` at 2026-11-29T16:50:21.884741+00:00, last updated 2026-11-29T16:50:25.347005+00:00 at version 2, approver kind `human`, gate policy floor 1 with source `default`. The three baseline records themselves each carry `approved_by` conveyor-approver (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), confirming the approved state of the frozen snapshot. The approval records follow in JSON.

| Description | Gate | Baseline id | Card id | Status | Approver kind | Requested by | Created | Updated | Version |
|---|---|---|---|---|---|---|---|---|---|
| Approve the scope baseline | baseline | `01a22836-d36f-7194-a561-1cc7b0e74d21` | `01a22836-d443-7d4b-a606-e7798878ef96` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T16:50:10.623094+00:00 | 2026-11-29T16:51:33.626372+00:00 | 2 |
| Approve the schedule baseline | baseline | `01a22836-e0d2-70eb-80f0-9fe07ad5e5ca` | `01a22836-e1a6-7288-a085-c04d0a3ef598` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T16:50:14.224543+00:00 | 2026-11-29T16:50:17.668382+00:00 | 2 |
| Approve the cost baseline | baseline | `01a22836-fed9-71c3-ba02-35549959c97e` | `01a22836-ffb0-72b3-b474-eec085798989` | approved | human | `01a1e607-17d9-77d3-98d3-a43a87c4633d` | 2026-11-29T16:50:21.884741+00:00 | 2026-11-29T16:50:25.347005+00:00 | 2 |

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

## Links

This record is grounded in two live sources recorded with the baseline: `msp.json#/project_baselines` for the frozen scope, schedule and cost snapshots and `work.json#/approvals` for the three baseline gate cards. The standard artefact key is `artefact:S08:project-baseline:dd838b260e0ff009` with unit `artefact:S08:project-baseline:dd838b260e0ff009`, and the project identifier linking the baseline rows and approval cards is `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2`. The three baseline record identifiers are scope `01a22836-d36f-7194-a561-1cc7b0e74d21`, schedule `01a22836-e0d2-70eb-80f0-9fe07ad5e5ca` and cost `01a22836-fed9-71c3-ba02-35549959c97e`.
