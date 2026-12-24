---
document_id: "01a275ae-f2cb-75d3-b750-d342c134127a"
version: 1
title: "Delivery Contract — MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "artefact:S06c:delivery-contract:0a6423f66cda3d36"
category: "delivery-contract"
published_at: "2026-12-14T17:57:53.338197+00:00"
---

# Delivery Contract — MCP tasks — a long-running project asks for input

## Commitments

The contract_field record for `commitments`, made against contract `01a2290c-a76d-75e9-9c66-058739285e47` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a2290c-a76d-75e9-9c66-058739285e47` — titled "Delivery Contract — S06c MCP Tasks (Phase F, retrospective)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed.

Its manifest of record is `acceptance/programme/S06c.toml` is the manifest of record. Its gate checks name the baseline, the charter, the closure outputs, the contract, the review, the closure gate, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed.",
      "value": "The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed."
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
      "approval_id": "01a2290c-afba-7b69-8fae-b7c9420d19f4",
      "approved_at": "2026-11-29T20:43:49.212193+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S06c.toml` is the manifest of record. Its gate checks name the baseline, the charter, the closure outputs, the contract, the review, the closure gate, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began."
      },
      "created_at": "2026-11-29T20:43:44.869809+00:00",
      "id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06c MCP Tasks (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:43:49.212193+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a2290c-a76d-75e9-9c66-058739285e47` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a2290c-a76d-75e9-9c66-058739285e47` — titled "Delivery Contract — S06c MCP Tasks (Phase F, retrospective)", status `live`, version 2.

> Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0.

Its manifest of record is `acceptance/programme/S06c.toml` is the manifest of record. Its gate checks name the baseline, the charter, the closure outputs, the contract, the review, the closure gate, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0.",
      "value": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0."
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
      "approval_id": "01a2290c-afba-7b69-8fae-b7c9420d19f4",
      "approved_at": "2026-11-29T20:43:49.212193+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S06c.toml` is the manifest of record. Its gate checks name the baseline, the charter, the closure outputs, the contract, the review, the closure gate, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began."
      },
      "created_at": "2026-11-29T20:43:44.869809+00:00",
      "id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06c MCP Tasks (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:43:49.212193+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a2290c-afba-7b69-8fae-b7c9420d19f4` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T20:43:49.212193+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a2290c-a76d-75e9-9c66-058739285e47` — titled "Delivery Contract — S06c MCP Tasks (Phase F, retrospective)", status `live`, version 2, phase `f`, project `01a1d039-0d2b-7542-9574-e961ffd1b597` — carrying approval `01a2290c-afba-7b69-8fae-b7c9420d19f4` at `2026-11-29T20:43:49.212193+00:00`.

Its body records the approval statement:

> The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-28. Its retrospective note reads: This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T20:43:49.212193+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2290c-afba-7b69-8fae-b7c9420d19f4",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a2290c-afba-7b69-8fae-b7c9420d19f4 \u2014 approved"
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
      "approval_id": "01a2290c-afba-7b69-8fae-b7c9420d19f4",
      "approved_at": "2026-11-29T20:43:49.212193+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The approving role is the Architecture Board and the accepting role is the SRO; the session that authored this pack is neither, and the record carries the approver's own decision rather than an inference from its silence.",
        "commitments": "The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed.",
        "compliance": "Compliance is demonstrated by running the manifest at the pinned snapshot and reading the receipt, including the parity suite that proves the task surface and the HTTP action agree. A check that cannot run is recorded as deferred; a check whose filter selects zero tests is treated as red, because a zero-match libtest exits 0.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "`acceptance/programme/S06c.toml` is the manifest of record. Its gate checks name the baseline, the charter, the closure outputs, the contract, the review, the closure gate, the waivers, the PI artefacts, the WBS deliverable, the demo credits, the lessons row, the product check, the artefact standard and the rework package count.",
        "retrospective": "This contract is written after delivery. It records the terms the project was built to, reconstructed from the slice plan, the shipped tests and the snapshot, and it does not claim those terms were agreed before the build began."
      },
      "created_at": "2026-11-29T20:43:44.869809+00:00",
      "id": "01a2290c-a76d-75e9-9c66-058739285e47",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2b-7542-9574-e961ffd1b597",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06c MCP Tasks (Phase F, retrospective)",
      "updated_at": "2026-11-29T20:43:49.212193+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
