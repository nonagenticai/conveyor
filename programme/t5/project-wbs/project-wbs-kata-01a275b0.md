---
document_id: "01a275b0-26a7-7710-86d7-6fc39b5ce6c7"
version: 1
title: "Project Wbs — Kata"
project: "T5"
unit: "artefact:T5:project-wbs:cbe187d4c05c828b"
category: "project-wbs"
published_at: "2026-12-14T17:58:49.949273+00:00"
---

# Project Wbs — Kata

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:T5:project-wbs:cbe187d4c05c828b`. The node `01a22b68-0b5b-7d73-8183-71b72beb3161` is titled "The kata loop — a procedure change measured on a held-out instrument, adopted only on a win, reverted on a regression, with the adoption decided by a distinct human" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d34-73db-975e-5d178d729cef` and carries job size 13, business value 9, risk reduction 9 and time criticality 6. It was created at 2026-11-30T07:42:48.169708+00:00 and last updated at 2026-11-30T07:44:16.650243+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22b68-0b5b-7d73-8183-71b72beb3161` | The kata loop — a procedure change measured on a held-out instrument, adopted only on a win, reverted on a regression, with the adoption decided by a distinct human | `deliverable` | `accepted` | 1 | 13 | 9 | 9 | 6 | 2 |

The live record fields are reproduced verbatim below:

```json
{
  "category": "project-wbs",
  "count": 1,
  "rows": [
    {
      "acceptance": [],
      "body": "",
      "business_value": 9,
      "card_id": null,
      "created_at": "2026-11-30T07:42:48.169708+00:00",
      "evidence": [
        "acceptance/programme/T5.toml",
        "docs/evidence/rework/T5.json",
        "docs/evidence/rework/T5/acts.md"
      ],
      "id": "01a22b68-0b5b-7d73-8183-71b72beb3161",
      "job_size": 13,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d34-73db-975e-5d178d729cef",
      "risk_reduction": 9,
      "status": "accepted",
      "time_criticality": 6,
      "title": "The kata loop \u2014 a procedure change measured on a held-out instrument, adopted only on a win, reverted on a regression, with the adoption decided by a distinct human",
      "updated_at": "2026-11-30T07:44:16.650243+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22b68-0b5b-7d73-8183-71b72beb3161` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/T5.toml`, `docs/evidence/rework/T5.json`, `docs/evidence/rework/T5/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T07:42:48.169708+00:00 and updated 2026-11-30T07:44:16.650243+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22b68-0b5b-7d73-8183-71b72beb3161` is recorded with status `accepted` and version 2. It was created at 2026-11-30T07:42:48.169708+00:00 and updated at 2026-11-30T07:44:16.650243+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d34-73db-975e-5d178d729cef` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/T5.toml`, `docs/evidence/rework/T5.json`, `docs/evidence/rework/T5/acts.md`.
