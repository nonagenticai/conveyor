---
document_id: "01a275ae-fbca-7129-ace2-dfd01636ca57"
version: 1
title: "Delivery Contract — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:delivery-contract:16b52bf12feb5dcf"
category: "delivery-contract"
published_at: "2026-12-14T17:57:55.343678+00:00"
---

# Delivery Contract — Inference ledger and prompt audit

## Commitments

The contract_field record for `commitments`, made against contract `01a22918-c94c-7482-8b30-7d76830d5037` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22918-c94c-7482-8b30-7d76830d5037` — titled "Delivery Contract — S16 Inference Ledger and Prompt Audit (Phase F, retrospective)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed.

Its manifest of record is `acceptance/programme/S16.toml` is the manifest of record. Its gate checks name the baseline, the charter, the contract, the review, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed.",
      "value": "The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22918-d054-728f-86fb-41cad4d96956",
      "approved_at": "2026-11-29T20:57:03.429921+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run \u2014 the live-router rehearsal without a router token \u2014 is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S16.toml` is the manifest of record. Its gate checks name the baseline, the charter, the contract, the review, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build."
      },
      "created_at": "2026-11-29T20:56:59.972897+00:00",
      "id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S16 Inference Ledger and Prompt Audit (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:57:03.429921+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22918-c94c-7482-8b30-7d76830d5037` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22918-c94c-7482-8b30-7d76830d5037` — titled "Delivery Contract — S16 Inference Ledger and Prompt Audit (Phase F, retrospective)", status `live`, version 2.

> Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run — the live-router rehearsal without a router token — is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view.

Its manifest of record is `acceptance/programme/S16.toml` is the manifest of record. Its gate checks name the baseline, the charter, the contract, the review, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run \u2014 the live-router rehearsal without a router token \u2014 is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view.",
      "value": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run \u2014 the live-router rehearsal without a router token \u2014 is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22918-d054-728f-86fb-41cad4d96956",
      "approved_at": "2026-11-29T20:57:03.429921+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run \u2014 the live-router rehearsal without a router token \u2014 is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S16.toml` is the manifest of record. Its gate checks name the baseline, the charter, the contract, the review, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build."
      },
      "created_at": "2026-11-29T20:56:59.972897+00:00",
      "id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S16 Inference Ledger and Prompt Audit (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:57:03.429921+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22918-d054-728f-86fb-41cad4d96956` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T20:57:03.429921+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22918-c94c-7482-8b30-7d76830d5037` — titled "Delivery Contract — S16 Inference Ledger and Prompt Audit (Phase F, retrospective)", status `live`, version 2, phase `f`, project `01a1d039-0d30-72a1-9bba-29fadf6170cf` — carrying approval `01a22918-d054-728f-86fb-41cad4d96956` at `2026-11-29T20:57:03.429921+00:00`.

Its body records the approval statement:

> The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-28. Its retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T20:57:03.429921+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22918-d054-728f-86fb-41cad4d96956",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22918-d054-728f-86fb-41cad4d96956 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22918-d054-728f-86fb-41cad4d96956",
      "approved_at": "2026-11-29T20:57:03.429921+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S16.toml`, and to the boundary the Statement of Architecture Work draws: no screen, no cache endpoint, no cost event and no second writer. The retrospective nature of the contract is declared, not concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt. A requirement whose check cannot run \u2014 the live-router rehearsal without a router token \u2014 is recorded as deferred rather than passed, and the Phase-G review's level is set with that distinction in view.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S16.toml` is the manifest of record. Its gate checks name the baseline, the charter, the contract, the review, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it explicitly does not claim that those terms were agreed before the build."
      },
      "created_at": "2026-11-29T20:56:59.972897+00:00",
      "id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S16 Inference Ledger and Prompt Audit (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:57:03.429921+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
