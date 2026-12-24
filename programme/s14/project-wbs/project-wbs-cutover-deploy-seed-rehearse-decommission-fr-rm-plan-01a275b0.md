---
document_id: "01a275b0-2b24-71cd-9f91-7ab341b4003f"
version: 1
title: "Project Wbs — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka"
project: "S14"
unit: "artefact:S14:project-wbs:142dd2e55170be58"
category: "project-wbs"
published_at: "2026-12-14T17:58:51.401299+00:00"
---

# Project Wbs — Cutover — deploy, seed, rehearse, decommission fr / RM / Planka

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 1 work-package node for this project wbs, recorded under the artefact unit `artefact:S14:project-wbs:142dd2e55170be58`. The node `01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a` is titled "The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed" and is a `deliverable` at position 1 with status `accepted` and version 2. It belongs to project `01a1d039-0d2f-75f2-a1fb-aa95893aa206` and carries job size 8, business value 8, risk reduction 9 and time criticality 7. It was created at 2026-11-30T08:40:14.828383+00:00 and last updated at 2026-11-30T08:41:31.239113+00:00; its parent is `null` and its card is `null`.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a` | The cutover record is accepted on its surviving instruments — the native harness, the parity map and the object-absence decommission — with the rollback runbook rehearsed | `deliverable` | `accepted` | 1 | 8 | 8 | 9 | 7 | 2 |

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
      "created_at": "2026-11-30T08:40:14.828383+00:00",
      "evidence": [
        "acceptance/programme/S14.toml",
        "docs/evidence/rework/S14.json",
        "docs/evidence/rework/S14/acts.md"
      ],
      "id": "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a",
      "job_size": 8,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d2f-75f2-a1fb-aa95893aa206",
      "risk_reduction": 9,
      "status": "accepted",
      "time_criticality": 7,
      "title": "The cutover record is accepted on its surviving instruments \u2014 the native harness, the parity map and the object-absence decommission \u2014 with the rollback runbook rehearsed",
      "updated_at": "2026-11-30T08:41:31.239113+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array recorded on the live work-package node `01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a` is empty, so no separate acceptance entries are stored on the node beyond its evidence. The node records 3 evidence entries, preserved verbatim here: `acceptance/programme/S14.toml`, `docs/evidence/rework/S14.json`, `docs/evidence/rework/S14/acts.md`. These evidence references accompany the node status `accepted` at version 2, created 2026-11-30T08:40:14.828383+00:00 and updated 2026-11-30T08:41:31.239113+00:00; the record source is `msp.json#/wbs_nodes`.

## Status

The work-package node `01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a` is recorded with status `accepted` and version 2. It was created at 2026-11-30T08:40:14.828383+00:00 and updated at 2026-11-30T08:41:31.239113+00:00. The node is a `deliverable` at position 1 of project `01a1d039-0d2f-75f2-a1fb-aa95893aa206` with no parent and no card, and its live record source is `msp.json#/wbs_nodes`. The evidence paths recorded with it are `acceptance/programme/S14.toml`, `docs/evidence/rework/S14.json`, `docs/evidence/rework/S14/acts.md`.
