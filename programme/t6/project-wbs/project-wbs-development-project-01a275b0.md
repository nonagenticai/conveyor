---
document_id: "01a275b0-5ad3-7223-8744-22049bfbcd5b"
version: 1
title: "Project Wbs — Development project"
project: "T6"
unit: "artefact:T6:project-wbs:eb490e33b829baff"
category: "project-wbs"
published_at: "2026-12-14T17:59:05.211290+00:00"
---

# Project Wbs — Development project

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:T6:project-wbs:eb490e33b829baff`. The node `01a22ba6-172b-734b-847a-669bf28f86ba` is titled "The governed development chain is delivered and re-closed through its gate — one row records every step, the refusals are tests, and the rollback is exercised" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d34-7973-8989-0b83246fc888` and carries job size 8, business value 9, risk reduction 8 and time criticality 6. It was created at 2026-11-30T08:50:34.426426+00:00 and last updated at 2026-11-30T08:52:02.691609+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22ba6-172b-734b-847a-669bf28f86ba` | The governed development chain is delivered and re-closed through its gate — one row records every step, the refusals are tests, and the rollback is exercised | `deliverable` | `accepted` | 1 | 8 | 9 | 8 | 6 | 2 |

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
      "created_at": "2026-11-30T08:50:34.426426+00:00",
      "evidence": [
        "acceptance/programme/T6.toml",
        "docs/evidence/rework/T6.json",
        "docs/evidence/rework/T6/acts.md"
      ],
      "id": "01a22ba6-172b-734b-847a-669bf28f86ba",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "risk_reduction": 8,
      "status": "accepted",
      "time_criticality": 6,
      "title": "The governed development chain is delivered and re-closed through its gate \u2014 one row records every step, the refusals are tests, and the rollback is exercised",
      "updated_at": "2026-11-30T08:52:02.691609+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22ba6-172b-734b-847a-669bf28f86ba` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/T6.toml`, `docs/evidence/rework/T6.json`, `docs/evidence/rework/T6/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T08:50:34.426426+00:00 and updated 2026-11-30T08:52:02.691609+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22ba6-172b-734b-847a-669bf28f86ba` is recorded with status `accepted` and version 2. It was created at 2026-11-30T08:50:34.426426+00:00 and updated at 2026-11-30T08:52:02.691609+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d34-7973-8989-0b83246fc888` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/T6.toml`, `docs/evidence/rework/T6.json`, `docs/evidence/rework/T6/acts.md`.
