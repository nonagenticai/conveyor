---
document_id: "01a275af-6292-717c-8f74-eadd5b53e55a"
version: 1
title: "Project Wbs — Kata continuous improvement"
project: "S18"
unit: "artefact:S18:project-wbs:48851d4d84d21d3a"
category: "project-wbs"
published_at: "2026-12-14T17:58:43.201029+00:00"
---

# Project Wbs — Kata continuous improvement

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:S18:project-wbs:48851d4d84d21d3a`. The node `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` is titled "The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d30-7f95-9d93-30eaabfec6da` and carries job size 13, business value 9, risk reduction 9 and time criticality 6. It was created at 2026-11-30T06:30:14.637845+00:00 and last updated at 2026-11-30T06:31:22.758037+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` | The kata improvement loop — a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface | `deliverable` | `accepted` | 1 | 13 | 9 | 9 | 6 | 2 |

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
      "created_at": "2026-11-30T06:30:14.637845+00:00",
      "evidence": [
        "acceptance/programme/S18.toml",
        "docs/evidence/rework/S18.json",
        "docs/evidence/rework/S18/acts.md"
      ],
      "id": "01a22b25-9cdd-76c8-897b-4c7ea4bb209e",
      "job_size": 13,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d30-7f95-9d93-30eaabfec6da",
      "risk_reduction": 9,
      "status": "accepted",
      "time_criticality": 6,
      "title": "The kata improvement loop \u2014 a conveyor-arm producer that measures one pinned subject version per suite run, an exact McNemar comparison against a promoted baseline, a trend query with regression flags, and a durable improvement job that records keep, revert or inconclusive through the public action surface",
      "updated_at": "2026-11-30T06:31:22.758037+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/S18.toml`, `docs/evidence/rework/S18.json`, `docs/evidence/rework/S18/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T06:30:14.637845+00:00 and updated 2026-11-30T06:31:22.758037+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` is recorded with status `accepted` and version 2. It was created at 2026-11-30T06:30:14.637845+00:00 and updated at 2026-11-30T06:31:22.758037+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d30-7f95-9d93-30eaabfec6da` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/S18.toml`, `docs/evidence/rework/S18.json`, `docs/evidence/rework/S18/acts.md`.
