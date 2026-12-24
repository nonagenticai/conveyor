---
document_id: "01a26614-1675-706d-82c9-a302b4e12a17"
version: 1
title: "Compliance Review — PM job"
project: "T3"
unit: "artefact:T3:compliance-review:4cda2db8f9009342"
category: "compliance-review"
published_at: "2026-12-11T17:57:39.712860+00:00"
---

# Compliance Review — PM job

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2052f-29da-76c4-9bda-e45e0f408fe8",
      "created_at": "2026-11-22T21:35:48.289177+00:00",
      "evidence": {
        "delegation_ref": "01a2021d-cca2-757c-bfc2-21bd4e4b6d85"
      },
      "findings": null,
      "id": "01a2052f-cc4e-7b73-a427-9b26fcad1d68",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
      "reviewed_at": "2026-11-22T21:35:48.289177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T21:35:48.289177+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2052f-29da-76c4-9bda-e45e0f408fe8",
      "created_at": "2026-11-22T21:35:48.289177+00:00",
      "evidence": {
        "delegation_ref": "01a2021d-cca2-757c-bfc2-21bd4e4b6d85"
      },
      "findings": null,
      "id": "01a2052f-cc4e-7b73-a427-9b26fcad1d68",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
      "reviewed_at": "2026-11-22T21:35:48.289177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-22T21:35:48.289177+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": null,
      "findings": [],
      "id": "01a2052f-cc4e-7b73-a427-9b26fcad1d68",
      "kind": "governing_review",
      "level": "conformant",
      "outcome": null,
      "reviewed_at": "2026-11-22T21:35:48.289177+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a2052f-cc4e-7b73-a427-9b26fcad1d68: conformant / no outcome"
    }
  ],
  "source": "computed:governing_review"
}
```
