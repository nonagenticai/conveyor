---
document_id: "01a275ae-fd1e-70fb-a30e-060fafe4c9ac"
version: 1
title: "Project Wbs — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:project-wbs:35942b8f7d80890e"
category: "project-wbs"
published_at: "2026-12-14T17:58:07.745068+00:00"
---

# Project Wbs — Inference ledger and prompt audit

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:S16:project-wbs:35942b8f7d80890e`. The node `01a22919-6874-7475-a125-0459d491f6ea` is titled "A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d30-72a1-9bba-29fadf6170cf` and carries job size 8, business value 9, risk reduction 9 and time criticality 7. It was created at 2026-11-29T20:57:40.693725+00:00 and last updated at 2026-11-29T20:58:40.000179+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22919-6874-7475-a125-0459d491f6ea` | A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit | `deliverable` | `accepted` | 1 | 8 | 9 | 9 | 7 | 2 |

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
      "created_at": "2026-11-29T20:57:40.693725+00:00",
      "evidence": [
        "acceptance/programme/S16.toml",
        "docs/evidence/rework/S16.json",
        "docs/evidence/rework/S16/acts.md"
      ],
      "id": "01a22919-6874-7475-a125-0459d491f6ea",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "risk_reduction": 9,
      "status": "accepted",
      "time_criticality": 7,
      "title": "A queryable cost record \u2014 one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit",
      "updated_at": "2026-11-29T20:58:40.000179+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22919-6874-7475-a125-0459d491f6ea` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/S16.toml`, `docs/evidence/rework/S16.json`, `docs/evidence/rework/S16/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-29T20:57:40.693725+00:00 and updated 2026-11-29T20:58:40.000179+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22919-6874-7475-a125-0459d491f6ea` is recorded with status `accepted` and version 2. It was created at 2026-11-29T20:57:40.693725+00:00 and updated at 2026-11-29T20:58:40.000179+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d30-72a1-9bba-29fadf6170cf` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/S16.toml`, `docs/evidence/rework/S16.json`, `docs/evidence/rework/S16/acts.md`.
