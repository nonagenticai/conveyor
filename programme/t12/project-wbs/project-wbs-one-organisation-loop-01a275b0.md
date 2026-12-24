---
document_id: "01a275b0-9784-74f6-9fc3-0d234763df19"
version: 1
title: "Project Wbs — One organisation loop"
project: "T12"
unit: "artefact:T12:project-wbs:346eb637f635d62b"
category: "project-wbs"
published_at: "2026-12-14T17:59:20.738221+00:00"
---

# Project Wbs — One organisation loop

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:T12:project-wbs:346eb637f635d62b`. The node `01a22d2b-11b6-70d3-81ed-0582ec03a182` is titled "V2's acceptance — one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` and carries job size 8, business value 9, risk reduction 8 and time criticality 5. It was created at 2026-11-30T15:55:26.522859+00:00 and last updated at 2026-11-30T15:56:53.525852+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22d2b-11b6-70d3-81ed-0582ec03a182` | V2's acceptance — one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured | `deliverable` | `accepted` | 1 | 8 | 9 | 8 | 5 | 2 |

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
      "created_at": "2026-11-30T15:55:26.522859+00:00",
      "evidence": [
        "acceptance/programme/T12.toml",
        "docs/evidence/rework/T12.json",
        "docs/evidence/rework/T12/acts.md"
      ],
      "id": "01a22d2b-11b6-70d3-81ed-0582ec03a182",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
      "risk_reduction": 8,
      "status": "accepted",
      "time_criticality": 5,
      "title": "V2's acceptance \u2014 one tenant drives the whole organisation loop through the registered actions, audited and within budget, with one benefit baselined and measured",
      "updated_at": "2026-11-30T15:56:53.525852+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22d2b-11b6-70d3-81ed-0582ec03a182` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/T12.toml`, `docs/evidence/rework/T12.json`, `docs/evidence/rework/T12/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T15:55:26.522859+00:00 and updated 2026-11-30T15:56:53.525852+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22d2b-11b6-70d3-81ed-0582ec03a182` is recorded with status `accepted` and version 2. It was created at 2026-11-30T15:55:26.522859+00:00 and updated at 2026-11-30T15:56:53.525852+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d36-7de8-891c-4d3dcf110cf5` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/T12.toml`, `docs/evidence/rework/T12.json`, `docs/evidence/rework/T12/acts.md`.
