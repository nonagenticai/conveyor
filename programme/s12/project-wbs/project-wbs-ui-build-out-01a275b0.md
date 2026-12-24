---
document_id: "01a275b0-2592-71c9-b8fd-6c4b5758c56e"
version: 1
title: "Project Wbs — UI build-out"
project: "S12"
unit: "artefact:S12:project-wbs:648e5461cf91b0fc"
category: "project-wbs"
published_at: "2026-12-14T17:58:49.894983+00:00"
---

# Project Wbs — UI build-out

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:S12:project-wbs:648e5461cf91b0fc`. The node `01a22b5b-751a-7aac-93cb-3687396cbb08` is titled "The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` and carries job size 8, business value 8, risk reduction 6 and time criticality 7. It was created at 2026-11-30T07:29:03.256885+00:00 and last updated at 2026-11-30T07:30:26.001887+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22b5b-751a-7aac-93cb-3687396cbb08` | The web app — 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary | `deliverable` | `accepted` | 1 | 8 | 8 | 6 | 7 | 2 |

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
      "created_at": "2026-11-30T07:29:03.256885+00:00",
      "evidence": [
        "acceptance/programme/S12.toml",
        "docs/evidence/rework/S12.json",
        "docs/evidence/rework/S12/acts.md"
      ],
      "id": "01a22b5b-751a-7aac-93cb-3687396cbb08",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d2e-7585-8cb4-ab197d2e6dab",
      "risk_reduction": 6,
      "status": "accepted",
      "time_criticality": 7,
      "title": "The web app \u2014 22 declared screens over the served actions, one action client, SSE subscriptions and a Playwright suite on the real binary",
      "updated_at": "2026-11-30T07:30:26.001887+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22b5b-751a-7aac-93cb-3687396cbb08` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/S12.toml`, `docs/evidence/rework/S12.json`, `docs/evidence/rework/S12/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T07:29:03.256885+00:00 and updated 2026-11-30T07:30:26.001887+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22b5b-751a-7aac-93cb-3687396cbb08` is recorded with status `accepted` and version 2. It was created at 2026-11-30T07:29:03.256885+00:00 and updated at 2026-11-30T07:30:26.001887+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d2e-7585-8cb4-ab197d2e6dab` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/S12.toml`, `docs/evidence/rework/S12.json`, `docs/evidence/rework/S12/acts.md`.
