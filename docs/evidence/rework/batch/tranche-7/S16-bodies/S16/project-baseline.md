# Project Baseline — Inference ledger and prompt audit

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
