---
document_id: "01a275b4-3bda-77fe-9b93-e1a2678c49e0"
version: 1
title: "Statement Of Intent — Metrics, metering and maturity"
project: "T11"
unit: "artefact:T11:statement-of-intent:5ba9322d0cbe7b77"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:32.835650+00:00"
---

# Statement Of Intent — Metrics, metering and maturity

## Intended use

The statement of intent records the intended use of the work as follows: T11 builds metrics, metering and maturity: flow, quality, cost, governance and knowledge metrics computed from rows; C0–C5 thresholds calibrated from real run and approval data and stored as configuration; and metering roll-ups at tenant, department, programme, project and job with drill-down to run, step and call. It also reconciles with `billing_service` and flags never-refused gates. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-9aec-7b9f-a5a5-cbaec13073ac` (titled "Statement of Intent — T11", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d36-782b-8b18-ff07a64dedbe`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:03.213523+00:00`.

## Ownership

The statement records ownership as follows: T11 is the owning V2 delivery project; metrics are computed read models, never stored opinions (D37), `billing_service` remains the charging system, and a divergence opens an incident rather than a silent difference. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:44:58.708667+00:00` and updated at `2026-12-04T05:45:03.213523+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-ec86-71ab-a31c-5a2b78f62eb3`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:45:03.213523+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T11 builds metrics, metering and maturity: flow, quality, cost, governance and knowledge metrics computed from rows; C0\u2013C5 thresholds calibrated from real run and approval data and stored as configuration; and metering roll-ups at tenant, department, programme, project and job with drill-down to run, step and call. It also reconciles with `billing_service` and flags never-refused gates.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T11 gate: every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0\u2013C5 level changes only when the measured evidence crosses its recorded threshold; a gate that never refused is flagged.",
        "Ownership": "T11 is the owning V2 delivery project; metrics are computed read models, never stored opinions (D37), `billing_service` remains the charging system, and a divergence opens an incident rather than a silent difference."
      },
      "created_at": "2026-12-04T05:44:58.708667+00:00",
      "enacting_actions": [],
      "id": "01a23f95-9aec-7b9f-a5a5-cbaec13073ac",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d36-782b-8b18-ff07a64dedbe",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T11",
      "updated_at": "2026-12-04T05:45:03.213523+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T11 gate: every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when the measured evidence crosses its recorded threshold; a gate that never refused is flagged. The statement is the Phase `a` contract `01a23f95-9aec-7b9f-a5a5-cbaec13073ac` for project `01a1d039-0d36-782b-8b18-ff07a64dedbe`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:45:03.213523+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
