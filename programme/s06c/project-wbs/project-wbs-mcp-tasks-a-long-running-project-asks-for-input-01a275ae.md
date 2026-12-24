---
document_id: "01a275ae-f4c1-7573-a8e8-8e1d19f5b10d"
version: 1
title: "Project Wbs — MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "artefact:S06c:project-wbs:ede65fea5f71286f"
category: "project-wbs"
published_at: "2026-12-14T17:57:53.838372+00:00"
---

# Project Wbs — MCP tasks — a long-running project asks for input

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:S06c:project-wbs:ede65fea5f71286f`. The node `01a2290d-4578-7a89-8922-10c0a0cacdbd` is titled "A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d2b-7542-9574-e961ffd1b597` and carries job size 8, business value 8, risk reduction 6 and time criticality 6. It was created at 2026-11-29T20:44:25.312162+00:00 and last updated at 2026-11-29T20:45:24.047894+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a2290d-4578-7a89-8922-10c0a0cacdbd` | A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure | `deliverable` | `accepted` | 1 | 8 | 8 | 6 | 6 | 2 |

The live record fields are reproduced verbatim below:

```json
{
  "category": "project-wbs",
  "count": 1,
  "rows": [
    {
      "acceptance": [],
      "body": "",
      "business_value": 8,
      "card_id": null,
      "created_at": "2026-11-29T20:44:25.312162+00:00",
      "evidence": [
        "acceptance/programme/S06c.toml",
        "docs/evidence/rework/S06c.json",
        "docs/evidence/rework/S06c/acts.md"
      ],
      "id": "01a2290d-4578-7a89-8922-10c0a0cacdbd",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "risk_reduction": 6,
      "status": "accepted",
      "time_criticality": 6,
      "title": "A durable agent task \u2014 one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure",
      "updated_at": "2026-11-29T20:45:24.047894+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a2290d-4578-7a89-8922-10c0a0cacdbd` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/S06c.toml`, `docs/evidence/rework/S06c.json`, `docs/evidence/rework/S06c/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-29T20:44:25.312162+00:00 and updated 2026-11-29T20:45:24.047894+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a2290d-4578-7a89-8922-10c0a0cacdbd` is recorded with status `accepted` and version 2. It was created at 2026-11-29T20:44:25.312162+00:00 and updated at 2026-11-29T20:45:24.047894+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d2b-7542-9574-e961ffd1b597` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/S06c.toml`, `docs/evidence/rework/S06c.json`, `docs/evidence/rework/S06c/acts.md`.
