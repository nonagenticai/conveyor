---
document_id: "01a275ae-fbda-704f-8637-6289bf5ec9d4"
version: 1
title: "Project Baseline — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:project-baseline:74399c0ea678a9d3"
category: "project-baseline"
published_at: "2026-12-14T17:58:09.854082+00:00"
---

# Project Baseline — Inference ledger and prompt audit

## Scope

This document records the project baseline for the unit identified by the natural key artefact:S16:project-baseline:74399c0ea678a9d3, covering Inference ledger and prompt audit. The scope baseline is row 01a22919-688c-7e2d-a6b5-fc15e8078db3 (kind scope, version 1, project 01a1d039-0d30-72a1-9bba-29fadf6170cf), taken at 2026-11-29T20:57:40.693725+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The snapshot is frozen: true, with project_id 01a1d039-0d30-72a1-9bba-29fadf6170cf, 18 register entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues and 3 risks) and 1 WBS deliverable. The WBS entry is "A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit" (01a22919-6874-7475-a125-0459d491f6ea, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 7 and job_size 8. The register frozen in this scope baseline is grouped by kind as follows. Benefits (4): S16-B4 (open): One engine seam writes every call; S16-B3 (open): A high prompt-audit finding blocks the publish; S16-B2 (open): Cache behaviour is recorded in three states plus unknown; S16-B1 (open): Cost becomes a query rather than a guess. Dependencies (3): S16-D3 (open): S12 builds both screens and S17 carries the prune schedules; S16-D2 (open): S13 declares captures_usage when it lands; S16-D1 (open): S16 depends on S02, S03, S04, S10 and S11. Assumptions (4): S16-A4 (open): A high finding is the only severity that should block a publish; S16-A3 (open): Ninety days is the horizon the incident review needs; S16-A2 (open): The router's usage object is the single source of token truth; S16-A1 (open): The 2026-11-28 rework snapshot is the authoritative record for S16. Issues (4): S16-I3 (open, severity P2): A provider that omits the cache class records unknown rather than a guess; S16-I2 (open, severity P2): Retention is declared at ninety days but its prune schedules are S17's; S16-I1 (open, severity P1): The record claimed built while carrying no charter, baseline, contract or Phase-G review; U3-EXC-S16 (accepted, severity P0): Out-of-sequence closure accepted as a retrospective exception (S16). Risks (3): S16-R3 (open, severity low, impact 2): Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it; S16-R2 (open, severity medium, impact 3): Capture shares the call's transaction, so a database failure can roll back the ledger row; S16-R1 (open, severity medium, impact 3): The live-router rehearsal is pending, so the field-for-field claim is proved on a stub. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22919-688c-7e2d-a6b5-fc15e8078db3; schedule baseline 01a22919-701f-76f2-b4a7-999a91641f14; cost baseline 01a22919-7f3f-73ef-80cf-11faf8abccd7.

### Register

| Code | Kind | Status | Severity | Impact | Title |
| --- | --- | --- | --- | --- | --- |
| S16-B4 | benefit | open | null | null | One engine seam writes every call |
| S16-B3 | benefit | open | null | null | A high prompt-audit finding blocks the publish |
| S16-B2 | benefit | open | null | null | Cache behaviour is recorded in three states plus unknown |
| S16-B1 | benefit | open | null | null | Cost becomes a query rather than a guess |
| S16-D3 | dependency | open | null | null | S12 builds both screens and S17 carries the prune schedules |
| S16-D2 | dependency | open | null | null | S13 declares captures_usage when it lands |
| S16-D1 | dependency | open | null | null | S16 depends on S02, S03, S04, S10 and S11 |
| S16-A4 | assumption | open | null | null | A high finding is the only severity that should block a publish |
| S16-A3 | assumption | open | null | null | Ninety days is the horizon the incident review needs |
| S16-A2 | assumption | open | null | null | The router's usage object is the single source of token truth |
| S16-A1 | assumption | open | null | null | The 2026-11-28 rework snapshot is the authoritative record for S16 |
| S16-I3 | issue | open | P2 | null | A provider that omits the cache class records unknown rather than a guess |
| S16-I2 | issue | open | P2 | null | Retention is declared at ninety days but its prune schedules are S17's |
| S16-I1 | issue | open | P1 | null | The record claimed built while carrying no charter, baseline, contract or Phase-G review |
| S16-R3 | risk | open | low | 2 | Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it |
| S16-R2 | risk | open | medium | 3 | Capture shares the call's transaction, so a database failure can roll back the ledger row |
| S16-R1 | risk | open | medium | 3 | The live-router rehearsal is pending, so the field-for-field claim is proved on a stub |
| U3-EXC-S16 | issue | accepted | P0 | null | Out-of-sequence closure accepted as a retrospective exception (S16) |

### Work breakdown structure

| Id | Kind | Title | Status | Position | Job size | Business value | Risk reduction | Time criticality | Parent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22919-6874-7475-a125-0459d491f6ea | deliverable | A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit | open | 1.0 | 8 | 9 | 9 | 7 | null |

### Scope baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "kind": "scope",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:40.693725+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "kind": "scope",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:40.693725+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "id": "01a22919-701f-76f2-b4a7-999a91641f14",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:42.665407+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
      "kind": "cost",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:46.50729+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

This document records the schedule baseline for the unit identified by the natural key artefact:S16:project-baseline:74399c0ea678a9d3, covering Inference ledger and prompt audit. The schedule baseline for this project is row 01a22919-701f-76f2-b4a7-999a91641f14 (kind schedule, version 1, project 01a1d039-0d30-72a1-9bba-29fadf6170cf), taken at 2026-11-29T20:57:42.665407+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. The frozen snapshot (frozen: true) carries the same 18 register entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues and 3 risks) and the same 1 WBS deliverable: "A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit" (01a22919-6874-7475-a125-0459d491f6ea, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 7 and job_size 8. The schedule record therefore fixes that deliverable and the 18 register assessments as the scheduling baseline for the project, with every entry recorded against its code and identifier in the baseline records below. The register frozen at this schedule baseline is: Benefits (4): S16-B4 (open): One engine seam writes every call; S16-B3 (open): A high prompt-audit finding blocks the publish; S16-B2 (open): Cache behaviour is recorded in three states plus unknown; S16-B1 (open): Cost becomes a query rather than a guess. Dependencies (3): S16-D3 (open): S12 builds both screens and S17 carries the prune schedules; S16-D2 (open): S13 declares captures_usage when it lands; S16-D1 (open): S16 depends on S02, S03, S04, S10 and S11. Assumptions (4): S16-A4 (open): A high finding is the only severity that should block a publish; S16-A3 (open): Ninety days is the horizon the incident review needs; S16-A2 (open): The router's usage object is the single source of token truth; S16-A1 (open): The 2026-11-28 rework snapshot is the authoritative record for S16. Issues (4): S16-I3 (open, severity P2): A provider that omits the cache class records unknown rather than a guess; S16-I2 (open, severity P2): Retention is declared at ninety days but its prune schedules are S17's; S16-I1 (open, severity P1): The record claimed built while carrying no charter, baseline, contract or Phase-G review; U3-EXC-S16 (accepted, severity P0): Out-of-sequence closure accepted as a retrospective exception (S16). Risks (3): S16-R3 (open, severity low, impact 2): Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it; S16-R2 (open, severity medium, impact 3): Capture shares the call's transaction, so a database failure can roll back the ledger row; S16-R1 (open, severity medium, impact 3): The live-router rehearsal is pending, so the field-for-field claim is proved on a stub. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22919-688c-7e2d-a6b5-fc15e8078db3; schedule baseline 01a22919-701f-76f2-b4a7-999a91641f14; cost baseline 01a22919-7f3f-73ef-80cf-11faf8abccd7.

### Schedule baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "id": "01a22919-701f-76f2-b4a7-999a91641f14",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:42.665407+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "kind": "scope",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:40.693725+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "id": "01a22919-701f-76f2-b4a7-999a91641f14",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:42.665407+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
      "kind": "cost",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:46.50729+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

This document records the cost baseline for the unit identified by the natural key artefact:S16:project-baseline:74399c0ea678a9d3, covering Inference ledger and prompt audit. The cost baseline for this project is row 01a22919-7f3f-73ef-80cf-11faf8abccd7 (kind cost, version 1, project 01a1d039-0d30-72a1-9bba-29fadf6170cf), taken at 2026-11-29T20:57:46.50729+00:00 by georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545); its source is msp.json#/project_baselines. Its frozen snapshot (frozen: true) holds the same 18 register entries (4 benefits, 3 dependencies, 4 assumptions, 4 issues and 3 risks) and the same 1 WBS deliverable: "A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit" (01a22919-6874-7475-a125-0459d491f6ea, kind deliverable, parent_id null, position 1.0, status open), scored business_value 9, risk_reduction 9, time_criticality 7 and job_size 8. Those scoring fields and the 18 register entries are the values frozen in this cost baseline snapshot. The register frozen at this cost baseline is: Benefits (4): S16-B4 (open): One engine seam writes every call; S16-B3 (open): A high prompt-audit finding blocks the publish; S16-B2 (open): Cache behaviour is recorded in three states plus unknown; S16-B1 (open): Cost becomes a query rather than a guess. Dependencies (3): S16-D3 (open): S12 builds both screens and S17 carries the prune schedules; S16-D2 (open): S13 declares captures_usage when it lands; S16-D1 (open): S16 depends on S02, S03, S04, S10 and S11. Assumptions (4): S16-A4 (open): A high finding is the only severity that should block a publish; S16-A3 (open): Ninety days is the horizon the incident review needs; S16-A2 (open): The router's usage object is the single source of token truth; S16-A1 (open): The 2026-11-28 rework snapshot is the authoritative record for S16. Issues (4): S16-I3 (open, severity P2): A provider that omits the cache class records unknown rather than a guess; S16-I2 (open, severity P2): Retention is declared at ninety days but its prune schedules are S17's; S16-I1 (open, severity P1): The record claimed built while carrying no charter, baseline, contract or Phase-G review; U3-EXC-S16 (accepted, severity P0): Out-of-sequence closure accepted as a retrospective exception (S16). Risks (3): S16-R3 (open, severity low, impact 2): Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it; S16-R2 (open, severity medium, impact 3): Capture shares the call's transaction, so a database failure can roll back the ledger row; S16-R1 (open, severity medium, impact 3): The live-router rehearsal is pending, so the field-for-field claim is proved on a stub. The accompanying all-project-baseline block repeats the 3 frozen baseline rows this record covers: scope baseline 01a22919-688c-7e2d-a6b5-fc15e8078db3; schedule baseline 01a22919-701f-76f2-b4a7-999a91641f14; cost baseline 01a22919-7f3f-73ef-80cf-11faf8abccd7.

### Cost baseline record

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
      "kind": "cost",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:46.50729+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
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
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "kind": "scope",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:40.693725+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "id": "01a22919-701f-76f2-b4a7-999a91641f14",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:42.665407+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
      "kind": "cost",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:46.50729+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

This document records the project baseline for the unit identified by the natural key artefact:S16:project-baseline:74399c0ea678a9d3, covering Inference ledger and prompt audit. The approval section holds 3 gate approval records from work.json#/approvals: row 01a22919-689e-749e-a9a1-38bbc18f79a9 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the scope baseline" for baseline 01a22919-688c-7e2d-a6b5-fc15e8078db3, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T20:57:40.693725+00:00, updated 2026-11-29T20:58:45.213745+00:00; row 01a22919-7026-7a31-84d9-b89411ee09f3 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the schedule baseline" for baseline 01a22919-701f-76f2-b4a7-999a91641f14, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T20:57:42.665407+00:00, updated 2026-11-29T20:57:44.446149+00:00; row 01a22919-7f51-7a87-bf68-3cdf96826c58 (gate baseline, kind pm, status approved, version 2, required_decisions 1) requests "Approve the cost baseline" for baseline 01a22919-7f3f-73ef-80cf-11faf8abccd7, requested_by 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e, approver_kind human, gate_policy floor 1 source default, card_id null, expires_at null, run_id null, created 2026-11-29T20:57:46.50729+00:00, updated 2026-11-29T20:57:48.788267+00:00. All three gates are recorded with gate baseline, kind pm, status approved, required_decisions 1, approver_kind human and policy floor 1 from source default; each approval targets the matching baseline row recorded in this document (scope, schedule and cost baseline identifiers are preserved in the approval table and gate records below). The accompanying all-project-baseline block repeats the 3 frozen baseline rows these approvals cover: scope baseline 01a22919-688c-7e2d-a6b5-fc15e8078db3; schedule baseline 01a22919-701f-76f2-b4a7-999a91641f14; cost baseline 01a22919-7f3f-73ef-80cf-11faf8abccd7.

### Approval records

| Id | Gate | Kind | Description | Baseline id | Status | Required decisions | Version | Approver kind | Policy floor | Policy source | Requested by | Card id | Expires at | Run id | Created at | Updated at |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01a22919-689e-749e-a9a1-38bbc18f79a9 | baseline | pm | Approve the scope baseline | 01a22919-688c-7e2d-a6b5-fc15e8078db3 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T20:57:40.693725+00:00 | 2026-11-29T20:58:45.213745+00:00 |
| 01a22919-7026-7a31-84d9-b89411ee09f3 | baseline | pm | Approve the schedule baseline | 01a22919-701f-76f2-b4a7-999a91641f14 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T20:57:42.665407+00:00 | 2026-11-29T20:57:44.446149+00:00 |
| 01a22919-7f51-7a87-bf68-3cdf96826c58 | baseline | pm | Approve the cost baseline | 01a22919-7f3f-73ef-80cf-11faf8abccd7 | approved | 1 | 2 | human | 1 | default | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e | null | null | null | 2026-11-29T20:57:46.50729+00:00 | 2026-11-29T20:57:48.788267+00:00 |

### Approval gate records

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22919-689e-749e-a9a1-38bbc18f79a9",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
        "description": "Approve the scope baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:58:45.213745+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22919-7026-7a31-84d9-b89411ee09f3",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22919-701f-76f2-b4a7-999a91641f14",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:57:44.446149+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22919-7f51-7a87-bf68-3cdf96826c58",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-29T20:57:48.788267+00:00",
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
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "id": "01a22919-688c-7e2d-a6b5-fc15e8078db3",
      "kind": "scope",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:40.693725+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:42.665407+00:00",
      "id": "01a22919-701f-76f2-b4a7-999a91641f14",
      "kind": "schedule",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:42.665407+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-29T20:57:46.50729+00:00",
      "id": "01a22919-7f3f-73ef-80cf-11faf8abccd7",
      "kind": "cost",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
        "register": [
          {
            "code": "S16-B4",
            "id": "01a22919-60e1-77c8-b339-54752a84dc0d",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One engine seam writes every call"
          },
          {
            "code": "S16-B3",
            "id": "01a22919-59b5-72e9-8a6e-8fb40ee54655",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "A high prompt-audit finding blocks the publish"
          },
          {
            "code": "S16-B2",
            "id": "01a22919-51ec-7a72-8f40-e072e1845a57",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cache behaviour is recorded in three states plus unknown"
          },
          {
            "code": "S16-B1",
            "id": "01a22919-4a33-7ed8-9e7f-fbc7c449148c",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Cost becomes a query rather than a guess"
          },
          {
            "code": "S16-D3",
            "id": "01a22919-4271-735e-84ef-3c4a62379d40",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S12 builds both screens and S17 carries the prune schedules"
          },
          {
            "code": "S16-D2",
            "id": "01a22919-3a2c-7fba-8584-59d876e26752",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S13 declares captures_usage when it lands"
          },
          {
            "code": "S16-D1",
            "id": "01a22919-323d-7b00-a1f4-24c255ecfd16",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "S16 depends on S02, S03, S04, S10 and S11"
          },
          {
            "code": "S16-A4",
            "id": "01a22919-2aa4-7b1a-bcf6-1bbe50ce4029",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "A high finding is the only severity that should block a publish"
          },
          {
            "code": "S16-A3",
            "id": "01a22919-2308-773f-b44b-c5820d600794",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "Ninety days is the horizon the incident review needs"
          },
          {
            "code": "S16-A2",
            "id": "01a22919-1b64-78a0-8b76-513e75476cb6",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The router's usage object is the single source of token truth"
          },
          {
            "code": "S16-A1",
            "id": "01a22919-1373-7d22-bdf3-fca75e184112",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The 2026-11-28 rework snapshot is the authoritative record for S16"
          },
          {
            "code": "S16-I3",
            "id": "01a22919-09de-7c91-8b7e-3094dd3250ec",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "A provider that omits the cache class records unknown rather than a guess"
          },
          {
            "code": "S16-I2",
            "id": "01a22919-01bd-7944-b1d0-ae6175851e70",
            "impact": null,
            "kind": "issue",
            "severity": "P2",
            "status": "open",
            "title": "Retention is declared at ninety days but its prune schedules are S17's"
          },
          {
            "code": "S16-I1",
            "id": "01a22918-f97f-7f19-a327-22d07a618851",
            "impact": null,
            "kind": "issue",
            "severity": "P1",
            "status": "open",
            "title": "The record claimed built while carrying no charter, baseline, contract or Phase-G review"
          },
          {
            "code": "S16-R3",
            "id": "01a22918-f211-78f6-b69d-01363f1339cd",
            "impact": 2,
            "kind": "risk",
            "severity": "low",
            "status": "open",
            "title": "Join keys carry no foreign keys, so an orphaned row is possible and only the report catches it"
          },
          {
            "code": "S16-R2",
            "id": "01a22918-e9bc-7ce1-ba59-11586f6b041a",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "Capture shares the call's transaction, so a database failure can roll back the ledger row"
          },
          {
            "code": "S16-R1",
            "id": "01a22918-e230-7ca5-a325-53ed1604d3da",
            "impact": 3,
            "kind": "risk",
            "severity": "medium",
            "status": "open",
            "title": "The live-router rehearsal is pending, so the field-for-field claim is proved on a stub"
          },
          {
            "code": "U3-EXC-S16",
            "id": "01a1fbae-890b-76fc-b665-8ad8d56ced7b",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (S16)"
          }
        ],
        "wbs": [
          {
            "business_value": 9,
            "id": "01a22919-6874-7475-a125-0459d491f6ea",
            "job_size": 8,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 9,
            "status": "open",
            "time_criticality": 7,
            "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit"
          }
        ]
      },
      "taken_at": "2026-11-29T20:57:46.50729+00:00",
      "taken_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "taken_by_name": "georgiedekker",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Links

The record aggregates its three frozen baseline rows and three gate approval records under the natural key artefact:S16:project-baseline:74399c0ea678a9d3 in unit artefact:S16:project-baseline:74399c0ea678a9d3, category project-baseline. Its source records are msp.json#/project_baselines for the scope, schedule and cost baselines and work.json#/approvals for the baseline gate cards, where the scope, schedule and cost baseline rows carry kinds scope, schedule and cost respectively and each approval card carries gate baseline and kind pm with status approved. The content type is text/markdown with recorded size 107441 bytes and sha256 74399c0ea678a9d37cd67a3f0e2e0833ae508f2281416abf8b75a59f0fd787f1. The owning project identifier is 01a1d039-0d30-72a1-9bba-29fadf6170cf, and the baseline versions recorded in this document are version 1 for the scope, schedule and cost rows and version 2 for each of the three approval gate cards.
